//! Reads the text of a `Cargo.lock`. The format is in `grounding@cargo-reader@locked-packages`.

use std::fmt;

/// A package of a `Cargo.lock`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedPackage {
    /// Its name.
    pub name: String,
    /// The version Cargo resolved.
    pub version: String,
}

/// Why the text of a `Cargo.lock` could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockError {
    message: String,
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LockError {}

/// The packages of a `Cargo.lock` in its order. A package can occur in several versions. A text
/// without any `[[package]]` gives an empty list.
///
/// # Errors
///
/// The text is no TOML, as during a merge conflict, or a package has no name or no version.
pub fn read_lock(text: &str) -> Result<Vec<LockedPackage>, LockError> {
    let table: toml::Table = text.parse().map_err(|error: toml::de::Error| LockError {
        message: error.message().to_string(),
    })?;
    let Some(packages) = table.get("package") else {
        return Ok(Vec::new());
    };
    packages
        .as_array()
        .and_then(|packages| {
            let field = |package: &toml::Value, key| Some(package.get(key)?.as_str()?.to_string());
            packages
                .iter()
                .map(|package| {
                    Some(LockedPackage {
                        name: field(package, "name")?,
                        version: field(package, "version")?,
                    })
                })
                .collect()
        })
        .ok_or_else(|| LockError {
            message: "a `[[package]]` has no name or no version".into(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_gives_each_version_of_a_package() {
        let text = "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\n\n\
                    [[package]]\nname = \"a\"\nversion = \"0.2.0\"\nsource = \"registry\"\n";
        let package = |version: &str| LockedPackage {
            name: "a".into(),
            version: version.into(),
        };
        assert_eq!(
            read_lock(text),
            Ok(vec![package("0.1.0"), package("0.2.0")])
        );
        assert_eq!(read_lock("version = 4\n"), Ok(Vec::new()));
        assert!(read_lock("<<<<<<< HEAD\n").is_err());
        assert!(read_lock("[[package]]\nname = \"a\"\n").is_err());
    }
}
