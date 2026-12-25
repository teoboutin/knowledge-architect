//! Reports a crate of ours that the project builds in another version than its manifest pins, per
//! `design@check@library-versions-compared`.
//!
//! The lock file and the pin both come from the tree being judged, so an earlier commit is compared
//! with its own pin.

use knowledge_architect_cargo_reader::read_lock;

use crate::check::Inputs;
use crate::model::declared::Pin;
use crate::model::{Found, Manifest, RenderContext};
use crate::Finding;

/// The crates of ours that a project names in a Cargo.toml of its own. Add a new crate here if
/// projects will depend on it directly, since nothing reports one that is missing.
const PACKAGES: [&str; 4] = [
    "knowledge-architect",
    "knowledge-architect-gates",
    "knowledge-architect-mutate",
    "knowledge-architect-testing",
];

/// What can be wrong with the versions a project builds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum VersionsFinding {
    /// A lock file holds one of our crates in another version than the manifest pins.
    Differs {
        /// The crate.
        package: String,
        /// The version the lock file holds.
        locked: String,
        /// The version `checker-version` pins.
        pinned: String,
        /// The lock file is below the project's root, so Cargo may not use it.
        nested: bool,
    },
}

impl VersionsFinding {
    /// What is wrong, and what to do about it. No context changes them.
    pub fn texts(&self, _context: &RenderContext) -> (String, String) {
        let VersionsFinding::Differs {
            package,
            locked,
            pinned,
            nested,
        } = self;
        let leftover = if *nested {
            ". If this crate now belongs to a workspace above it, Cargo does not use this lock \
             file: delete it"
        } else {
            ""
        };
        (
            format!(
                "`{package}` is {locked}, and checker-version in knowledge-architect.toml is \
                 {pinned}"
            ),
            format!(
                "require version `={pinned}` in the Cargo.toml that `cargo tree -i \
                 {package}@{locked}` names, run `cargo fetch`, and commit both files{leftover}"
            ),
        )
    }
}

/// The findings, or `None` where there was nothing to compare: the manifest pins no version, or no
/// lock file that could be read holds one of the crates. The run then leaves `versions` out of the
/// checks it lists.
pub(crate) fn check(manifest: &Manifest, inputs: &Inputs) -> Option<Vec<Finding>> {
    let Some(Pin::Version(pinned)) = manifest.pin() else {
        return None;
    };
    let mut compared = false;
    let mut out = Vec::new();
    for (lock, read) in inputs.outside {
        if !lock.ends_with("Cargo.lock") {
            continue;
        }
        // Cargo refuses a lock file that does not parse, so it needs no finding here.
        let locked = read.text().and_then(|text| read_lock(text).ok());
        for package in locked.unwrap_or_default() {
            if !PACKAGES.contains(&package.name.as_str()) {
                continue;
            }
            compared = true;
            if package.version != *pinned {
                let kind = VersionsFinding::Differs {
                    package: package.name,
                    locked: package.version,
                    pinned: pinned.clone(),
                    nested: lock.components().count() > 1,
                };
                out.push(Found::in_file(kind, lock).into());
            }
        }
    }
    compared.then_some(out)
}
