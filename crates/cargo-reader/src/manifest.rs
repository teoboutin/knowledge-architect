//! Reads the text of a `Cargo.toml` and says what it holds, and not what Cargo makes of it. See
//! `design@cargo-reader@a-manifest-is-read-as-written`.
//!
//! The format is in `grounding@cargo-reader@package-fields`. The library code of our published
//! crates reads manifests only here, per
//! `design@knowledge-architect@tools-read-cargo-through-the-crate`.

use std::fmt;

/// What a manifest declares, as far as we read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The `[package]` table, or `[project]` if there is no `[package]`, as Cargo reads it. A
    /// virtual workspace has neither.
    pub package: Option<Package>,
    /// The `[workspace]` table.
    pub workspace: Option<Workspace>,
}

/// What a `[workspace]` table declares, as far as we read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    /// `members`, the paths and glob patterns as written.
    pub members: Option<Vec<String>>,
    /// `exclude`, the paths as written.
    pub exclude: Option<Vec<String>>,
    /// The keys of `[workspace.package]`, all `None` if there is no such table.
    pub package: WorkspacePackage,
}

/// The fields of a `[package]` table as written.
///
/// No default is filled in. For example Cargo reads an absent `version` as `0.0.0` and does not
/// publish the package. A field with `workspace = true` stays [`Field::Workspace`] until
/// [`Package::inherit`] replaces it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// `name`, the one field that Cargo requires.
    pub name: String,
    /// `version`.
    pub version: Field<String>,
    /// `publish`.
    pub publish: Field<Publish>,
    /// `repository`.
    pub repository: Field<String>,
    /// `include`, its patterns as written.
    pub include: Field<Vec<String>>,
    /// `exclude`, its patterns as written.
    pub exclude: Field<Vec<String>>,
    /// `readme`.
    pub readme: Field<Readme>,
    /// `license-file`, the path as written.
    pub license_file: Field<String>,
    /// `workspace`, the path from the package to the root of its workspace, as written. No package
    /// can inherit it.
    pub workspace: Option<String>,
}

/// The value of `readme` as written.
///
/// A path starts at the package's root, or at the workspace's root if it is inherited. `true` means
/// `README.md`. If `readme` is absent, Cargo takes the `README.md`, `README.txt` or `README` that
/// it finds. `false` means no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readme {
    /// `readme = true` or `readme = false`.
    Flag(bool),
    /// `readme = "<path>"`.
    Path(String),
}

/// The keys of `[workspace.package]` that a [`Package`] can inherit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspacePackage {
    /// `version`.
    pub version: Option<String>,
    /// `publish`.
    pub publish: Option<Publish>,
    /// `repository`.
    pub repository: Option<String>,
    /// `include`.
    pub include: Option<Vec<String>>,
    /// `exclude`.
    pub exclude: Option<Vec<String>>,
    /// `readme`, a path relative to the workspace's root.
    pub readme: Option<Readme>,
    /// `license-file`, a path relative to the workspace's root.
    pub license_file: Option<String>,
}

/// A field of `[package]` that `[workspace.package]` can supply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field<T> {
    /// The manifest does not set it.
    Absent,
    /// The manifest sets it to this value.
    Set(T),
    /// The manifest sets `workspace = true` for it, so the value is the workspace's.
    Workspace,
}

/// The value of `publish` as written.
///
/// For Cargo `false` and an empty list both mean a package that is never published. `true`
/// restricts nothing, and Cargo refuses it without a `version`. An absent `publish` restricts
/// nothing if there is a `version`. Without a `version` the package is never published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Publish {
    /// `publish = true` or `publish = false`.
    Flag(bool),
    /// `publish = [...]`: the registries the package may be published to, by name.
    Registries(Vec<String>),
}

/// Why a manifest's text could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestError {
    message: String,
}

impl ManifestError {
    fn new(message: impl Into<String>) -> Self {
        ManifestError {
            message: message.into(),
        }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ManifestError {}

/// Reads the text of a `Cargo.toml`. A key that [`Manifest`] does not hold is ignored.
///
/// An `Ok` does not mean that Cargo accepts the manifest. We check the type of each field and
/// nothing else. For example Cargo refuses `publish = true` without a `version`, and a `[project]`
/// table under the 2024 edition. Both are read here without error.
///
/// What a package inherits stays [`Field::Workspace`]. The caller finds the workspace's manifest
/// and passes it to [`Package::inherit`].
///
/// # Errors
///
/// Returns a [`ManifestError`] if the text is no TOML, if `[package]`, `[workspace]` or
/// `[workspace.package]` is not a table, if the package has no `name`, and if a field read here
/// holds a value of a type Cargo refuses. A table is such a value, except one with
/// `workspace = true` for a field that can be inherited.
pub fn read_manifest(text: &str) -> Result<Manifest, ManifestError> {
    let table: toml::Table = text
        .parse()
        .map_err(|error: toml::de::Error| ManifestError::new(error.message().to_string()))?;
    // `[project]` is the older name of the table, and Cargo still reads it.
    let package = match table.get("package").or_else(|| table.get("project")) {
        None => None,
        Some(value) => Some(package(value)?),
    };
    let workspace = match table.get("workspace") {
        None => None,
        Some(value) => Some(workspace(value)?),
    };
    Ok(Manifest { package, workspace })
}

fn package(value: &toml::Value) -> Result<Package, ManifestError> {
    let table = value
        .as_table()
        .ok_or_else(|| ManifestError::new("`package` is not a table"))?;
    let name = match table.get("name") {
        Some(toml::Value::String(name)) => name.clone(),
        Some(_) => return Err(ManifestError::new("`package.name` is not a string")),
        None => return Err(ManifestError::new("missing field `package.name`")),
    };
    Ok(Package {
        name,
        version: field(table, "version", string)?,
        publish: field(table, "publish", publish)?,
        repository: field(table, "repository", string)?,
        include: field(table, "include", strings)?,
        exclude: field(table, "exclude", strings)?,
        readme: field(table, "readme", readme)?,
        license_file: field(table, "license-file", string)?,
        workspace: plain(table, "package", "workspace", string)?,
    })
}

fn workspace(value: &toml::Value) -> Result<Workspace, ManifestError> {
    let workspace = value
        .as_table()
        .ok_or_else(|| ManifestError::new("`workspace` is not a table"))?;
    Ok(Workspace {
        members: plain(workspace, "workspace", "members", strings)?,
        exclude: plain(workspace, "workspace", "exclude", strings)?,
        package: workspace_package(workspace)?,
    })
}

/// A key that cannot be inherited where it stands.
fn plain<T>(
    table: &toml::Table,
    name: &str,
    key: &str,
    read: fn(&toml::Value) -> Option<T>,
) -> Result<Option<T>, ManifestError> {
    table
        .get(key)
        .map(|value| read(value).ok_or_else(|| wrong_type(name, key)))
        .transpose()
}

fn workspace_package(workspace: &toml::Table) -> Result<WorkspacePackage, ManifestError> {
    let Some(value) = workspace.get("package") else {
        return Ok(WorkspacePackage::default());
    };
    let table = value
        .as_table()
        .ok_or_else(|| ManifestError::new("`workspace.package` is not a table"))?;
    // Use the reader that `package` uses for the same field, so that both refuse the same values.
    Ok(WorkspacePackage {
        version: plain(table, "workspace.package", "version", string)?,
        publish: plain(table, "workspace.package", "publish", publish)?,
        repository: plain(table, "workspace.package", "repository", string)?,
        include: plain(table, "workspace.package", "include", strings)?,
        exclude: plain(table, "workspace.package", "exclude", strings)?,
        readme: plain(table, "workspace.package", "readme", readme)?,
        license_file: plain(table, "workspace.package", "license-file", string)?,
    })
}

/// A field that a package can inherit. Read one that it cannot with [`plain`].
fn field<T>(
    table: &toml::Table,
    key: &str,
    read: fn(&toml::Value) -> Option<T>,
) -> Result<Field<T>, ManifestError> {
    let Some(value) = table.get(key) else {
        return Ok(Field::Absent);
    };
    if let Some(inline) = value.as_table() {
        // Cargo ignores other keys beside `workspace`, with a warning. Refusing them would refuse a
        // manifest that Cargo accepts.
        return match inline.get("workspace") {
            Some(toml::Value::Boolean(true)) => Ok(Field::Workspace),
            Some(toml::Value::Boolean(false)) => Err(ManifestError::new(format!(
                "`package.{key}`: `workspace` cannot be false"
            ))),
            _ => Err(wrong_type("package", key)),
        };
    }
    read(value)
        .map(Field::Set)
        .ok_or_else(|| wrong_type("package", key))
}

fn wrong_type(table: &str, key: &str) -> ManifestError {
    ManifestError::new(format!(
        "`{table}.{key}` holds a value of a type Cargo refuses"
    ))
}

fn string(value: &toml::Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

fn strings(value: &toml::Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn readme(value: &toml::Value) -> Option<Readme> {
    match value {
        toml::Value::Boolean(flag) => Some(Readme::Flag(*flag)),
        _ => string(value).map(Readme::Path),
    }
}

fn publish(value: &toml::Value) -> Option<Publish> {
    match value {
        toml::Value::Boolean(flag) => Some(Publish::Flag(*flag)),
        _ => strings(value).map(Publish::Registries),
    }
}

impl Package {
    /// This package with each [`Field::Workspace`] replaced by the workspace's value.
    ///
    /// The caller finds the workspace's manifest. It is the one that `package.workspace` names, or
    /// else the nearest above that has a `[workspace]` table and does not exclude the package. An
    /// inherited `readme` or `license-file` stays relative to the workspace's root, so rebase it if
    /// you need the path from the package.
    ///
    /// # Errors
    ///
    /// Returns a [`ManifestError`] that names the key if the package inherits one that the
    /// workspace does not set. Cargo refuses such a manifest too.
    pub fn inherit(&self, workspace: &WorkspacePackage) -> Result<Package, ManifestError> {
        Ok(Package {
            name: self.name.clone(),
            version: inherited(&self.version, &workspace.version, "version")?,
            publish: inherited(&self.publish, &workspace.publish, "publish")?,
            repository: inherited(&self.repository, &workspace.repository, "repository")?,
            include: inherited(&self.include, &workspace.include, "include")?,
            exclude: inherited(&self.exclude, &workspace.exclude, "exclude")?,
            readme: inherited(&self.readme, &workspace.readme, "readme")?,
            license_file: inherited(&self.license_file, &workspace.license_file, "license-file")?,
            workspace: self.workspace.clone(),
        })
    }
}

fn inherited<T: Clone>(
    field: &Field<T>,
    workspace: &Option<T>,
    key: &str,
) -> Result<Field<T>, ManifestError> {
    match field {
        Field::Workspace => workspace.clone().map(Field::Set).ok_or_else(|| {
            ManifestError::new(format!(
                "`package.{key}` inherits `workspace.package.{key}`, which the workspace does not set"
            ))
        }),
        other => Ok(other.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package_of(text: &str) -> Package {
        read_manifest(text)
            .expect("the fixture is read")
            .package
            .expect("the fixture has a package")
    }

    const NAMED: &str = "[package]\nname = \"a-crate\"\n";

    #[test]
    fn a_package_s_facts_are_read_as_the_manifest_states_them() {
        let package = package_of(
            "[package]\nname = \"a-crate\"\nversion = \"1.2.3\"\n\
             repository = \"https://example.org/a\"\ninclude = [\"/src/**\", \"/README.md\"]\n",
        );
        assert_eq!(package.name, "a-crate");
        assert_eq!(package.version, Field::Set("1.2.3".to_string()));
        assert_eq!(
            package.repository,
            Field::Set("https://example.org/a".to_string())
        );
        assert_eq!(
            package.include,
            Field::Set(vec!["/src/**".to_string(), "/README.md".to_string()])
        );
        assert_eq!(package.publish, Field::Absent);
    }

    /// The default that Cargo applies is not filled in, since callers have to tell the two apart.
    #[test]
    fn an_absent_field_is_absent() {
        let package = package_of(NAMED);
        assert_eq!(package.version, Field::Absent);
        assert_eq!(package.repository, Field::Absent);
        assert_eq!(package.include, Field::Absent);
        assert_eq!(package.publish, Field::Absent);
    }

    #[test]
    fn each_shape_of_publish_is_read() {
        let publish = |value: &str| package_of(&format!("{NAMED}publish = {value}\n")).publish;
        assert_eq!(publish("false"), Field::Set(Publish::Flag(false)));
        assert_eq!(publish("true"), Field::Set(Publish::Flag(true)));
        assert_eq!(publish("[]"), Field::Set(Publish::Registries(vec![])));
        assert_eq!(
            publish("[\"a-registry\"]"),
            Field::Set(Publish::Registries(vec!["a-registry".to_string()]))
        );
        assert_eq!(publish("{ workspace = true }"), Field::Workspace);
    }

    #[test]
    fn a_manifest_without_a_package_has_none() {
        let manifest =
            read_manifest("[workspace]\nmembers = [\"a\"]\n").expect("the fixture is read");
        assert_eq!(manifest.package, None);
        assert_eq!(
            manifest.workspace,
            Some(Workspace {
                members: Some(vec!["a".to_string()]),
                ..Workspace::default()
            })
        );
        let manifest = read_manifest("[dependencies]\n").expect("the fixture is read");
        assert_eq!(
            manifest,
            Manifest {
                package: None,
                workspace: None
            }
        );
    }

    /// A field that the member sets itself keeps its value, even if the workspace sets it too.
    #[test]
    fn a_field_inherited_from_the_workspace_takes_its_value() {
        let workspace = read_manifest(
            "[workspace]\nmembers = [\"a\"]\n\n[workspace.package]\nversion = \"0.10.0\"\n\
             repository = \"https://example.org/w\"\ninclude = [\"/src/**\"]\n",
        )
        .expect("the workspace manifest is read")
        .workspace
        .expect("it has a workspace")
        .package;
        let member = package_of(
            "[package]\nname = \"a\"\nversion.workspace = true\n\
             repository = { workspace = true }\ninclude = [\"/lib/**\"]\n",
        );
        assert_eq!(member.version, Field::Workspace);
        assert_eq!(member.repository, Field::Workspace);
        let resolved = member.inherit(&workspace).expect("every key is set");
        assert_eq!(resolved.version, Field::Set("0.10.0".to_string()));
        assert_eq!(
            resolved.repository,
            Field::Set("https://example.org/w".to_string())
        );
        assert_eq!(resolved.include, Field::Set(vec!["/lib/**".to_string()]));
        assert_eq!(resolved.publish, Field::Absent);
    }

    /// Read as absent, such a `publish` would make the crate look published.
    #[test]
    fn a_field_inheriting_a_key_the_workspace_lacks_is_an_error() {
        let member = package_of(&format!("{NAMED}publish.workspace = true\n"));
        let why = member
            .inherit(&WorkspacePackage::default())
            .expect_err("the workspace sets no publish");
        assert!(
            why.to_string().contains("workspace.package.publish"),
            "{why}"
        );
    }

    /// None of these may be read as an unset field. The last keys are those of the workspace, which
    /// are read by another function.
    #[test]
    fn a_shape_cargo_refuses_is_an_error() {
        for text in [
            "[package\n",
            "[package]\nversion = \"1.0.0\"\n",
            "[package]\nname = 3\n",
            "package = 3\n",
            "[package]\nname = \"a\"\npublish = \"yes\"\n",
            "[package]\nname = \"a\"\npublish = [3]\n",
            "[package]\nname = \"a\"\nversion = 1\n",
            "[package]\nname = \"a\"\nversion.workspace = false\n",
            "[package]\nname = \"a\"\nversion = { workspace = false, other = 1 }\n",
            "[package]\nname = \"a\"\nversion = { other = 1 }\n",
            "workspace = 3\n",
            "[workspace]\npackage = 3\n",
            "[workspace.package]\nversion = 1\n",
            "[workspace.package]\npublish = \"yes\"\n",
        ] {
            assert!(read_manifest(text).is_err(), "{text:?} was read");
        }
    }

    /// Cargo 1.98 accepts such a table with a warning. We once refused it, and a manifest that
    /// Cargo builds could then not be read.
    #[test]
    fn a_table_whose_workspace_is_true_inherits_whatever_else_it_holds() {
        let package = package_of(&format!(
            "{NAMED}version = {{ workspace = true, other = 1 }}\n\
             publish.workspace = true\n\
             publish.x = \"y\"\n"
        ));
        assert_eq!(package.version, Field::Workspace);
        assert_eq!(package.publish, Field::Workspace);
    }

    #[test]
    fn publish_and_include_are_inherited_as_the_workspace_writes_them() {
        let workspace = read_manifest(
            "[workspace]\n\n[workspace.package]\npublish = [\"a-registry\"]\n\
             include = [\"/src/**\", \"/README.md\"]\n",
        )
        .expect("the workspace manifest is read")
        .workspace
        .expect("it has a workspace")
        .package;
        let registries = Publish::Registries(vec!["a-registry".to_string()]);
        let patterns = vec!["/src/**".to_string(), "/README.md".to_string()];
        assert_eq!(workspace.publish, Some(registries.clone()));
        assert_eq!(workspace.include, Some(patterns.clone()));
        let member = package_of(&format!(
            "{NAMED}publish.workspace = true\ninclude.workspace = true\n"
        ));
        let resolved = member.inherit(&workspace).expect("every key is set");
        assert_eq!(resolved.publish, Field::Set(registries));
        assert_eq!(resolved.include, Field::Set(patterns));
    }

    /// A `[package]` beside `[project]` is the one that counts, as with Cargo 1.98.
    #[test]
    fn a_project_table_is_the_package_where_no_package_table_is() {
        let package = package_of("[project]\nname = \"a-crate\"\nversion = \"1.0.0\"\n");
        assert_eq!(package.name, "a-crate");
        assert_eq!(package.version, Field::Set("1.0.0".to_string()));
        let package = package_of("[package]\nname = \"a\"\n\n[project]\nname = \"b\"\n");
        assert_eq!(package.name, "a");
    }

    #[test]
    fn exclude_readme_license_file_and_the_workspace_are_read_as_written() {
        let package = package_of(&format!(
            "{NAMED}exclude = [\"/docs\"]\nreadme = \"CHANGELOG.md\"\nlicense-file = \"LICENSE\"\n\
             workspace = \"../..\"\n"
        ));
        assert_eq!(package.exclude, Field::Set(vec!["/docs".to_string()]));
        assert_eq!(
            package.readme,
            Field::Set(Readme::Path("CHANGELOG.md".to_string()))
        );
        assert_eq!(package.license_file, Field::Set("LICENSE".to_string()));
        assert_eq!(package.workspace, Some("../..".to_string()));
        let flag = package_of(&format!("{NAMED}readme = false\n"));
        assert_eq!(flag.readme, Field::Set(Readme::Flag(false)));
        assert_eq!(flag.workspace, None);
        let workspace = read_manifest(
            "[workspace]\nmembers = [\"a\", \"b/*\"]\nexclude = [\"c\"]\n\n[workspace.package]\n\
             exclude = [\"/x\"]\nreadme = \"README.md\"\nlicense-file = \"LICENSE\"\n",
        )
        .expect("the workspace manifest is read")
        .workspace
        .expect("it has a workspace");
        assert_eq!(
            workspace.members,
            Some(vec!["a".to_string(), "b/*".to_string()])
        );
        assert_eq!(workspace.exclude, Some(vec!["c".to_string()]));
        let member = package_of(&format!(
            "{NAMED}exclude.workspace = true\nreadme.workspace = true\nlicense-file.workspace = true\n"
        ));
        let resolved = member
            .inherit(&workspace.package)
            .expect("every key is set");
        assert_eq!(resolved.exclude, Field::Set(vec!["/x".to_string()]));
        assert_eq!(
            resolved.readme,
            Field::Set(Readme::Path("README.md".to_string()))
        );
        assert_eq!(resolved.license_file, Field::Set("LICENSE".to_string()));
    }

    #[test]
    fn a_new_key_of_a_type_cargo_refuses_is_an_error() {
        for text in [
            "[package]\nname = \"a\"\nexclude = \"x\"\n",
            "[package]\nname = \"a\"\nreadme = 3\n",
            "[package]\nname = \"a\"\nlicense-file = true\n",
            "[package]\nname = \"a\"\nworkspace = true\n",
            "[workspace]\nmembers = \"a\"\n",
            "[workspace]\nexclude = [3]\n",
            "[workspace.package]\nreadme = [\"a\"]\n",
        ] {
            assert!(read_manifest(text).is_err(), "{text:?} was read");
        }
    }
}
