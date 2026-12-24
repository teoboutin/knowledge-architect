//! The run of `cargo metadata --format-version 1`, and the read of its output: each package of the
//! workspace and of its resolved dependencies, with its name, version, manifest path and
//! `repository`.
//!
//! The output is read as `grounding@cargo-reader@metadata-output` records it. This
//! module is the one place of the library code of the published crates that runs
//! `cargo metadata` or reads its output, per
//! `design@knowledge-architect@tools-read-cargo-through-the-crate`, which leaves out of that rule
//! the runs of Cargo by `gates` and `mutate`.

use serde::Deserialize;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What `cargo metadata` reports, of what the reader reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metadata {
    /// The packages of the workspace and all its resolved dependencies, in the order of the output.
    /// Under `--no-deps`, the workspace's members alone.
    pub packages: Vec<MetadataPackage>,
}

/// One package `cargo metadata` lists.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MetadataPackage {
    /// `name`.
    pub name: String,
    /// `version`.
    pub version: String,
    /// The absolute path of its `Cargo.toml`: in the workspace, at a path dependency, or in the
    /// unpacked source of a package from a registry or a git repository.
    pub manifest_path: PathBuf,
    /// `repository`, `None` where its manifest sets none.
    pub repository: Option<String>,
}

/// Why the run or the read failed.
#[derive(Debug)]
pub enum MetadataError {
    /// Cargo could not be started.
    Spawn {
        /// The command line, as it was run: the program, the path `CARGO` names or else `cargo`,
        /// and its arguments.
        command: String,
        /// The error of the spawn.
        error: std::io::Error,
    },
    /// Cargo ran and failed.
    Failed {
        /// The command line, as it was run, named as in [`MetadataError::Spawn`].
        command: String,
        /// Its exit status.
        status: std::process::ExitStatus,
        /// What it wrote on its standard error, which holds Cargo's reason.
        stderr: String,
    },
    /// The output is not the JSON of format version 1 this reader reads.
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

/// Run `cargo metadata --format-version 1` in `dir`, with `flags` after it, and read its output.
///
/// The Cargo that runs is the one named by the variable `CARGO`, which Cargo sets for the programs
/// it runs, or else `cargo` on the path. The run inherits the caller's environment, so Cargo's own
/// configuration and variables apply; whether it writes `Cargo.lock` or reaches the network is
/// what the caller's `flags`, such as `--locked` and `--offline`, say.
///
/// # Errors
///
/// Returns [`MetadataError::Spawn`] when Cargo cannot be started, [`MetadataError::Failed`] with
/// Cargo's standard error when it exits with a failure, as in a directory that holds no Cargo
/// project, and [`MetadataError::Output`] when what it prints cannot be read, per
/// [`read_metadata`]. A failure is never an empty list.
pub fn run_metadata(dir: &Path, flags: &[&str]) -> Result<Metadata, MetadataError> {
    // `CARGO` names the Cargo that runs the caller, under `cargo run` and `cargo test`, so the
    // metadata is that toolchain's; outside Cargo, the one on the path.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut words = vec!["metadata", "--format-version", "1"];
    words.extend_from_slice(flags);
    // The program as it is run, `$CARGO` where it is set, so a failure names the Cargo that failed.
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

/// The fields of the output this reader reads; serde ignores the others, as the format adds
/// fields within a version.
#[derive(Deserialize)]
struct Output {
    version: u64,
    packages: Vec<MetadataPackage>,
}

/// Read the JSON that `cargo metadata --format-version 1` prints.
///
/// # Errors
///
/// Returns [`MetadataError::Output`] when the text is no JSON, lacks a field read here other than
/// a package's `repository`, holds one of another type, or states a format version other than 1. A
/// missing `repository` reads as `None`, as a `null` does.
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

    /// An output of the shape Cargo prints, trimmed to a workspace member and one dependency from a
    /// registry, whose package sets no `repository`. The keys that nobody reads stay in, since Cargo
    /// adds keys within a format version.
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

    /// The caller's flags reach Cargo, which lists a dependency unless `--no-deps` is among them.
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

    /// An output this reader cannot read is an error: no JSON, a missing field, another format
    /// version, above or below 1.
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

    /// A run where Cargo fails is an error carrying Cargo's message, never an empty list.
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
