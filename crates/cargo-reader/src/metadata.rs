//! Runs `cargo metadata --format-version 1` and reads its output, which
//! `grounding@cargo-reader@metadata-output` describes.
//!
//! The library code of our published crates gets facts about packages from Cargo only here, per
//! `design@knowledge-architect@tools-read-cargo-through-the-crate`.

use serde::Deserialize;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What `cargo metadata` reports, as far as we read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metadata {
    /// The packages of the workspace and all their resolved dependencies, in the order of the
    /// output. With `--no-deps`, only the members of the workspace.
    pub packages: Vec<MetadataPackage>,
}

/// One package `cargo metadata` lists.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MetadataPackage {
    /// `name`.
    pub name: String,
    /// `version`.
    pub version: String,
    /// The absolute path of its `Cargo.toml`. For a package from a registry or a git repository it
    /// lies in the unpacked source.
    pub manifest_path: PathBuf,
    /// `repository`, `None` where its manifest sets none.
    pub repository: Option<String>,
}

/// Why the run or the read failed.
#[derive(Debug)]
pub enum MetadataError {
    /// Cargo could not be started.
    Spawn {
        /// The command line as it was run. It starts with the program that `CARGO` names, or else
        /// with `cargo`.
        command: String,
        /// The error of the spawn.
        error: std::io::Error,
    },
    /// Cargo ran and failed.
    Failed {
        /// The command line, as in [`MetadataError::Spawn`].
        command: String,
        /// Its exit status.
        status: std::process::ExitStatus,
        /// Its standard error, which holds Cargo's reason.
        stderr: String,
    },
    /// The output is not the JSON of format version 1 that we read.
    Output(String),
}

impl fmt::Display for MetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MetadataError::Spawn { command, error } => {
                write!(f, "`{command}` did not start: {error}")
            }
            MetadataError::Failed {
                command,
                status,
                stderr,
            } => write!(f, "`{command}` failed ({status}): {}", stderr.trim_end()),
            MetadataError::Output(why) => {
                write!(f, "the output of `cargo metadata` could not be read: {why}")
            }
        }
    }
}

impl std::error::Error for MetadataError {}

/// Runs `cargo metadata --format-version 1` in `dir` with `flags` after it, and reads its output.
///
/// It runs the Cargo that the variable `CARGO` names, and otherwise the `cargo` on the path. The
/// caller's environment is inherited. Without flags such as `--locked` and `--offline` the run can
/// write `Cargo.lock` and use the network.
///
/// # Errors
///
/// Returns [`MetadataError::Spawn`] if Cargo cannot be started, [`MetadataError::Failed`] if it
/// exits with a failure, as outside a Cargo project, and [`MetadataError::Output`] if its output
/// cannot be read. A failure is never an empty list.
pub fn run_metadata(dir: &Path, flags: &[&str]) -> Result<Metadata, MetadataError> {
    // Cargo sets `CARGO` for what it runs, under `cargo run` and `cargo test` too. The answer then
    // comes from the same toolchain.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut words = vec!["metadata", "--format-version", "1"];
    words.extend_from_slice(flags);
    // Name the program that runs. A message that said `cargo` would send the reader to the wrong
    // one.
    let command = format!("{} {}", cargo.to_string_lossy(), words.join(" "));
    let output = Command::new(cargo)
        .args(&words)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| MetadataError::Spawn {
            command: command.clone(),
            error,
        })?;
    if !output.status.success() {
        return Err(MetadataError::Failed {
            command,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let json = std::str::from_utf8(&output.stdout)
        .map_err(|error| MetadataError::Output(error.to_string()))?;
    read_metadata(json)
}

/// The fields of the output that we read. Never refuse unknown ones, since Cargo adds fields
/// without a new format version. Give a field that can be missing an `Option`.
#[derive(Deserialize)]
struct Output {
    version: u64,
    packages: Vec<MetadataPackage>,
}

/// Reads the JSON that `cargo metadata --format-version 1` prints.
///
/// # Errors
///
/// Returns [`MetadataError::Output`] if the text is no JSON, if it states another format version,
/// and if a field read here is missing or has another type. Only a package's `repository` may be
/// missing or `null`.
pub fn read_metadata(json: &str) -> Result<Metadata, MetadataError> {
    let output: Output =
        serde_json::from_str(json).map_err(|error| MetadataError::Output(error.to_string()))?;
    if output.version != 1 {
        return Err(MetadataError::Output(format!(
            "format version {}, where 1 was asked for",
            output.version
        )));
    }
    Ok(Metadata {
        packages: output.packages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Cargo prints, cut to a member and one dependency from a registry. Keep the keys that
    /// nobody reads, since they show that an unknown key is accepted.
    const OUTPUT: &str = r#"{
        "packages": [
            {
                "name": "a-member",
                "version": "0.10.0",
                "id": "path+file:///work/crates/a-member#0.10.0",
                "license": "MIT",
                "source": null,
                "manifest_path": "/work/crates/a-member/Cargo.toml",
                "repository": "https://example.org/work",
                "publish": null
            },
            {
                "name": "a-dependency",
                "version": "1.2.3",
                "id": "registry+https://github.com/rust-lang/crates.io-index#a-dependency@1.2.3",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "manifest_path": "/home/u/.cargo/registry/src/index/a-dependency-1.2.3/Cargo.toml",
                "repository": null
            }
        ],
        "workspace_members": ["path+file:///work/crates/a-member#0.10.0"],
        "resolve": null,
        "target_directory": "/work/target",
        "version": 1,
        "workspace_root": "/work",
        "metadata": null
    }"#;

    #[test]
    fn each_package_is_read_with_its_manifest_path_and_repository() {
        let metadata = read_metadata(OUTPUT).expect("the fixture is read");
        let package =
            |name: &str, version: &str, path: &str, repository: Option<&str>| MetadataPackage {
                name: name.to_string(),
                version: version.to_string(),
                manifest_path: PathBuf::from(path),
                repository: repository.map(str::to_string),
            };
        assert_eq!(
            metadata.packages,
            [
                package(
                    "a-member",
                    "0.10.0",
                    "/work/crates/a-member/Cargo.toml",
                    Some("https://example.org/work")
                ),
                package(
                    "a-dependency",
                    "1.2.3",
                    "/home/u/.cargo/registry/src/index/a-dependency-1.2.3/Cargo.toml",
                    None
                ),
            ]
        );
    }

    /// Cargo lists the dependency unless it gets `--no-deps`.
    #[test]
    fn the_caller_s_flags_reach_cargo() {
        let dir = tempfile::TempDir::with_prefix("klarch-cargo-reader-flags-")
            .expect("a scratch directory");
        for (path, name, dependencies) in [
            ("a", "a-crate", "a-dependency = { path = \"../b\" }\n"),
            ("b", "a-dependency", ""),
        ] {
            let package = dir.path().join(path);
            std::fs::create_dir_all(package.join("src")).expect("a source directory");
            std::fs::write(package.join("src/lib.rs"), "").expect("a library");
            std::fs::write(
                package.join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                     [workspace]\n\n[dependencies]\n{dependencies}"
                ),
            )
            .expect("a manifest");
        }
        let names = |flags: &[&str]| -> Vec<String> {
            let metadata = run_metadata(&dir.path().join("a"), flags).expect("cargo runs");
            let mut names: Vec<String> = metadata.packages.into_iter().map(|p| p.name).collect();
            names.sort();
            names
        };
        assert_eq!(names(&["--offline", "--no-deps"]), ["a-crate"]);
        assert_eq!(names(&["--offline"]), ["a-crate", "a-dependency"]);
    }

    #[test]
    fn an_output_of_another_shape_is_an_error() {
        for json in [
            "not json",
            r#"{"resolve": null, "version": 1}"#,
            r#"{"packages": [{"name": "a"}], "resolve": null, "version": 1}"#,
            r#"{"packages": [], "resolve": null, "version": 2}"#,
            r#"{"packages": [], "resolve": null, "version": 0}"#,
        ] {
            assert!(read_metadata(json).is_err(), "{json} was read");
        }
    }

    /// An empty list would make `klarch changelog` report that nothing changed.
    #[test]
    fn a_run_outside_a_cargo_project_is_cargo_s_error() {
        let dir = tempfile::TempDir::with_prefix("klarch-cargo-reader-no-project-")
            .expect("a scratch directory");
        let why = run_metadata(dir.path(), &["--offline"]).expect_err("no Cargo project");
        assert!(
            matches!(why, MetadataError::Failed { .. }),
            "not cargo's failure: {why}"
        );
        assert!(
            why.to_string().contains("could not find `Cargo.toml`"),
            "{why}"
        );
    }
}
