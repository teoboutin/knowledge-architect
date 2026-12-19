//! Locate a project across checkouts and preserve immutable operation bytes.
//! The caller owns registration, transactions and database formats.

#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

use std::path::{Path, PathBuf};

mod artifact;
pub use artifact::Artifact;

const RULE: &str = "/.knowledge-architect/state/";
const DATABASE: &str = "execution.sqlite";

/// A project prefix within the principal checkout's operation store.
#[derive(Debug)]
pub struct Location {
    root: PathBuf,
    prefix: String,
}

impl Location {
    /// Prepare the storage directory without creating the database.
    ///
    /// # Errors
    /// Git cannot identify the project or the directory is unprotected,
    /// redirected or inaccessible.
    pub fn open(project: &Path) -> Result<Self, String> {
        Self::locate(project, true, Some("operations"))?
            .ok_or_else(|| "missing operation directory".into())
    }

    /// Locate an existing directory without registering a project or creating files.
    ///
    /// # Errors
    /// The project is unknown or its existing storage is unsafe or inaccessible.
    pub fn existing(project: &Path) -> Result<Option<Self>, String> {
        Self::locate(project, false, Some("operations"))
    }

    /// Locate the pre-operations store without creating or migrating anything.
    /// The caller checks the historical schema on a read-only connection.
    ///
    /// # Errors
    /// The location is unsafe or earlier state is incomplete.
    pub fn legacy_work(project: &Path) -> Result<Option<(PathBuf, String)>, String> {
        let Some(location) = Self::locate(project, false, None)? else {
            return Ok(None);
        };
        let name = "work.sqlite";
        if location.checked_database(name, false)? {
            return Ok(Some((location.root.join(name), location.prefix)));
        }
        if plain(&location.root.join("artifacts"))?.is_some()
            || plain(&location.root.join("retained"))?.is_some()
        {
            return Err(format!(
                "missing Work database with recovery files in {}",
                location.root.display()
            ));
        }
        Ok(None)
    }

    fn locate(project: &Path, create: bool, subdir: Option<&str>) -> Result<Option<Self>, String> {
        let principal = knowledge_architect_git::registered_worktrees(project)
            .map_err(message)?
            .principal;
        let prefix = knowledge_architect_git::worktree_prefix(project).map_err(message)?;
        if create {
            Self::check_location(&principal)?;
        }
        let mut root = principal.clone();
        for part in RULE.trim_matches('/').split('/').chain(subdir) {
            root.push(part);
            if create {
                match std::fs::create_dir(&root) {
                    Ok(()) => (),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                    Err(e) => return Err(message(e)),
                }
            }
            let Some(meta) = plain(&root)? else {
                return Ok(None);
            };
            if !meta.is_dir() {
                return Err(format!("expected a plain directory at {}", root.display()));
            }
        }
        if !create {
            Self::check_location(&principal)?;
        }
        Ok(Some(Self { root, prefix }))
    }

    /// Directory shared by projects in this clone.
    pub fn directory(&self) -> &Path {
        &self.root
    }

    /// Stable across linked worktrees, distinct for nested projects.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Path to open after checking the database and its sidecars.
    pub fn database(&self) -> PathBuf {
        self.root.join(DATABASE)
    }

    /// Publish bytes after database initialization and before committing
    /// a reference to them. The caller verifies the database format.
    ///
    /// # Errors
    /// The database is absent, storage failed or existing content is damaged.
    pub fn put(&self, bytes: &[u8]) -> Result<Artifact, String> {
        if !self.database_present()? {
            return Err("initialize the execution database before publishing bytes".into());
        }
        let id = Artifact::of(bytes);
        artifact::publish(&self.root, bytes, &id)?;
        Ok(id)
    }

    /// Verify length and digest and return the published bytes.
    ///
    /// # Errors
    /// The bytes are unavailable, redirected or corrupt.
    pub fn read(&self, id: &Artifact) -> Result<Vec<u8>, String> {
        artifact::read(&self.root, id)
    }
    fn check_location(principal: &Path) -> Result<(), String> {
        use knowledge_architect_git::{anchored_ignore_rule, indexed_under};
        if !anchored_ignore_rule(principal, RULE).map_err(message)?
            || indexed_under(principal, Path::new(RULE.trim_matches('/')))
                .map_err(message)?
                .is_some()
        {
            return Err(format!(
                "require {RULE} in {} and no tracked state",
                principal.join(".gitignore").display()
            ));
        }
        Ok(())
    }

    /// Check database files before opening even a read-only connection.
    ///
    /// # Errors
    /// Files are unsafe or a missing database needs recovery.
    pub fn database_present(&self) -> Result<bool, String> {
        self.checked_database(DATABASE, true)
    }

    /// Check the journal database and its sidecars independently of execution.
    /// The Boolean says whether a nonempty file exists.
    ///
    /// # Errors
    /// Unsafe database files or orphaned sidecars.
    pub fn journal_database(&self) -> Result<(PathBuf, bool), String> {
        let name = "journal.sqlite";
        Ok((self.root.join(name), self.checked_database(name, false)?))
    }

    fn checked_database(&self, name: &str, execution: bool) -> Result<bool, String> {
        let root = &self.root;
        let path = root.join(name);
        let initialized = plain(&path)?.is_some_and(|m| m.len() > 0);
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let file = root.join(format!("{name}{suffix}"));
            if let Some(meta) = plain(&file)? {
                if !initialized && !suffix.is_empty() {
                    if execution {
                        return Err(recover(root));
                    }
                    return Err(format!(
                        "missing {name} database with recovery files in {}",
                        root.display()
                    ));
                }
                check_database_file(&file, &meta)?;
            }
        }
        if execution
            && !initialized
            && (plain(&root.join("artifacts"))?.is_some()
                || plain(&root.join("captures"))?.is_some())
        {
            return Err(recover(root));
        }
        Ok(initialized)
    }
}

fn message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn recover(root: &Path) -> String {
    format!("missing execution database with recovery files in {}. Preserve the directory and reconcile before creating new state.",root.display())
}

fn check_database_file(file: &Path, meta: &std::fs::Metadata) -> Result<(), String> {
    if !meta.is_file() {
        return Err(format!("expected a plain file at {}", file.display()));
    }
    #[cfg(unix)]
    let links = std::os::unix::fs::MetadataExt::nlink(meta);
    #[cfg(windows)]
    let links = winapi_util::file::information(std::fs::File::open(file).map_err(message)?)
        .map_err(message)?
        .number_of_links();
    #[cfg(any(unix, windows))]
    if links != 1 {
        return Err(format!("hard-linked database file at {}", file.display()));
    }
    Ok(())
}

fn plain(path: &Path) -> Result<Option<std::fs::Metadata>, String> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(message(e)),
    };
    #[cfg(windows)]
    let redirected = {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let redirected = meta.is_symlink();
    if redirected {
        return Err(format!("redirected state path {}", path.display()));
    }
    Ok(Some(meta))
}

#[cfg(test)]
mod tests;

/// Source directory and package for the standalone dispatch inventory.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
/// Published package used to refuse a build from a different checkout.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
/// Directory whose source literals the checker treats as data.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}
