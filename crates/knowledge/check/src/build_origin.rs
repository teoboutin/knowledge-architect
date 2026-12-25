//! Whether the running binary was built from another checkout of the tree it judges. Commands whose
//! result depends on the build refuse then, per `design@check@a-foreign-build-is-refused`.
//!
//! All we know at run time is where each linked library was compiled and what its package is
//! called. If the tree holds a package of that name at the same relative place, in another
//! directory, the binary comes from another checkout. A tree without such a copy passes, such as a
//! project that uses our published crates.

use std::path::{Component, Path, PathBuf};

/// One library a binary links: where it was compiled, and its package name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    /// The library's own crate directory, its `CARGO_MANIFEST_DIR` at build time.
    pub crate_dir: PathBuf,
    /// Its package name, as its `Cargo.toml` declares it.
    pub package: &'static str,
}

/// The first library of which the tree holds a second copy, with the directory of that copy.
///
/// We cannot tell where the root of the compiled repository was. So we try every trailing part of
/// the compiled path under `root`, from the last component alone to the whole path. This also finds
/// the copy when the binary was built in a worktree inside the tree. Paths are canonicalised first.
/// Otherwise a tree reached through a symlink would count as its own copy.
///
/// A crate that moved within the repository, or that is the repository's root, is not found. An
/// unrelated package with the same name at the same place counts as a copy.
pub(crate) fn foreign_copy(root: &Path, libraries: &[Library]) -> Option<(Library, PathBuf)> {
    let root = canonical(root);
    for library in libraries {
        let compiled = canonical(&library.crate_dir);
        let parts: Vec<&std::ffi::OsStr> = compiled
            .components()
            .filter_map(|c| match c {
                Component::Normal(p) => Some(p),
                _ => None,
            })
            .collect();
        // Leave out the empty part. The root's own `Cargo.toml` would become a candidate, and every
        // project whose root package shares a name with a linked crate would be refused.
        for start in (0..parts.len()).rev() {
            let candidate: PathBuf = parts[start..]
                .iter()
                .fold(root.clone(), |dir, part| dir.join(part));
            if declares(&candidate.join("Cargo.toml"), library.package)
                && canonical(&candidate) != compiled
            {
                return Some((library.clone(), candidate));
            }
        }
    }
    None
}

/// The path with its links resolved, or as written if that fails.
pub(crate) fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Refuse to run when the tree holds another copy of a library the binary links.
///
/// List in `packages` the binary's own package and every linked library's. The message tells the
/// user to clean these, and one left out would not be rebuilt from this checkout.
///
/// # Errors
///
/// Returns the message for the user when the tree under `root` holds such a copy. It names the
/// first library of `libraries` that has one.
pub fn refuse_a_foreign_build(
    root: &Path,
    libraries: &[Library],
    packages: &[&str],
) -> Result<(), String> {
    let Some((library, copy)) = foreign_copy(root, libraries) else {
        return Ok(());
    };
    // `cargo clean -p` clears a single profile, so name the one this binary was built in.
    let profile = if cfg!(debug_assertions) {
        ""
    } else {
        " --release"
    };
    let clean: String = packages.iter().map(|p| format!(" -p {p}")).collect();
    Err(format!(
        "this binary was built from another checkout: its `{}` was compiled at {}, and the tree \
         being checked holds that package at {}\n       a target directory shared between two \
         checkouts does this; rebuild from this one with `cargo clean{profile}{clean}`\n       \
         to prevent it, tie each build to its checkout: a cargo `[env]` variable valued at the \
         checkout's root, read by every crate and named by every build script, as the \
         Rust scaffold does",
        library.package,
        library.crate_dir.display(),
        copy.display(),
    ))
}

/// Whether a `Cargo.toml` declares this package name. One that cannot be read or parsed declares
/// none.
fn declares(manifest: &Path, package: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(manifest) else {
        return false;
    };
    knowledge_architect_cargo_reader::read_manifest(&text)
        .is_ok_and(|read| read.package.is_some_and(|p| p.name == package))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::link_dir;

    struct Scratch(tempfile::TempDir);

    impl Scratch {
        fn new(tag: &str) -> Self {
            Scratch(
                tempfile::TempDir::with_prefix(format!("klarch-build-origin-{tag}-"))
                    .expect("a scratch directory"),
            )
        }

        fn path(&self, rel: &str) -> PathBuf {
            self.0.path().join(rel)
        }

        fn crate_at(&self, rel: &str, package: &str) -> PathBuf {
            let dir = self.path(rel);
            std::fs::create_dir_all(&dir).expect("a crate directory");
            std::fs::write(
                dir.join("Cargo.toml"),
                format!("[package]\nname = \"{package}\"\n"),
            )
            .expect("a crate manifest");
            dir
        }
    }

    fn library(crate_dir: PathBuf) -> Library {
        Library {
            crate_dir,
            package: "a-tool",
        }
    }

    #[test]
    fn a_second_checkout_holding_the_same_package_is_a_foreign_copy() {
        let scratch = Scratch::new("second-checkout");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        let copy = scratch.crate_at("two/tools/tool/lib", "a-tool");
        let found = foreign_copy(&scratch.path("two"), &[library(built)]);
        assert_eq!(
            found.map(|(_, dir)| dir.canonicalize().expect("the copy")),
            Some(copy.canonicalize().expect("the copy"))
        );
    }

    #[test]
    fn a_library_inside_the_tree_a_tree_inside_it_and_an_unrelated_tree_are_left_alone() {
        let scratch = Scratch::new("left-alone");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        assert_eq!(
            foreign_copy(&scratch.path("one"), &[library(built.clone())]),
            None
        );
        // A test project under the tool's own directory holds no copy.
        let mock = scratch.path("one/tools/tool/lib/tests/projects/mock");
        std::fs::create_dir_all(&mock).expect("a mock");
        assert_eq!(foreign_copy(&mock, &[library(built.clone())]), None);
        // Neither does a project that uses the library from elsewhere.
        let other = scratch.path("elsewhere");
        std::fs::create_dir_all(&other).expect("a project");
        assert_eq!(foreign_copy(&other, &[library(built.clone())]), None);
        // Another package at the same place is someone else's.
        scratch.crate_at("three/tools/tool/lib", "another-tool");
        assert_eq!(
            foreign_copy(&scratch.path("three"), &[library(built)]),
            None
        );
    }

    #[test]
    fn a_checkout_nested_in_the_tree_a_deep_crate_and_a_crate_at_the_root_are_found() {
        let scratch = Scratch::new("nested");
        let tree = scratch.path("tree");
        let nested = scratch.crate_at("tree/.worktrees/inner/tools/tool/lib", "a-tool");
        let copy = scratch.crate_at("tree/tools/tool/lib", "a-tool");
        let found = foreign_copy(&tree, &[library(nested)]);
        assert_eq!(
            found.map(|(_, dir)| dir.canonicalize().expect("the copy")),
            Some(copy.canonicalize().expect("the copy"))
        );
        let deep = scratch.crate_at("one/a/b/c/d/lib", "a-tool");
        scratch.crate_at("two/a/b/c/d/lib", "a-tool");
        assert!(foreign_copy(&scratch.path("two"), &[library(deep)]).is_some());
        // A project whose root package happens to have the same name must not be refused.
        let elsewhere = scratch.crate_at("built/a-tool", "a-tool");
        scratch.crate_at("unrelated", "a-tool");
        assert_eq!(
            foreign_copy(&scratch.path("unrelated"), &[library(elsewhere)]),
            None
        );
    }

    /// The longest part to try is the whole compiled path, so the search must not stop one
    /// component short.
    #[test]
    fn a_copy_at_the_compiled_directory_s_whole_path_under_the_root_is_found() {
        let scratch = Scratch::new("whole-path");
        let built = scratch.crate_at("one/lib", "a-tool");
        let whole: PathBuf = built
            .canonicalize()
            .expect("the compiled directory")
            .components()
            .filter(|c| matches!(c, Component::Normal(_)))
            .collect();
        let copy = scratch.crate_at(&format!("mirror/{}", whole.display()), "a-tool");
        let found = foreign_copy(&scratch.path("mirror"), &[library(built)]);
        assert_eq!(
            found.map(|(_, dir)| dir.canonicalize().expect("the copy")),
            Some(copy.canonicalize().expect("the copy"))
        );
    }

    /// A manifest that we fail to read must not count as a match, or an unrelated project would be
    /// refused.
    #[test]
    fn a_candidate_whose_manifest_cannot_be_read_or_names_no_package_is_no_copy() {
        let scratch = Scratch::new("unreadable");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        // A directory in the manifest's place makes the read fail.
        std::fs::create_dir_all(scratch.path("dir/tools/tool/lib/Cargo.toml"))
            .expect("a directory");
        for (tree, text) in [
            ("broken", "[package\nname = \"a-tool\"\n"),
            ("nameless", "[package]\ndescription = \"a-tool\"\n"),
            ("packageless", "[workspace]\nmembers = [\"a-tool\"]\n"),
        ] {
            let dir = scratch.path(&format!("{tree}/tools/tool/lib"));
            std::fs::create_dir_all(&dir).expect("a crate directory");
            std::fs::write(dir.join("Cargo.toml"), text).expect("a crate manifest");
        }
        for tree in ["dir", "broken", "nameless", "packageless"] {
            assert_eq!(
                foreign_copy(&scratch.path(tree), &[library(built.clone())]),
                None,
                "{tree}"
            );
        }
    }

    /// Cargo accepts a `version` table with `workspace = true` and another key. If our reader
    /// refused it, the copy would go unnoticed. The longer name guards against comparing by prefix.
    #[test]
    fn a_candidate_is_a_copy_when_its_manifest_declares_the_exact_name() {
        let scratch = Scratch::new("exact-name");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        for (tree, text) in [
            (
                "inheriting",
                "[package]\nname = \"a-tool\"\nversion = { workspace = true, other = 1 }\n",
            ),
            ("longer", "[package]\nname = \"a-tool-fork\"\n"),
        ] {
            let dir = scratch.path(&format!("{tree}/tools/tool/lib"));
            std::fs::create_dir_all(&dir).expect("a crate directory");
            std::fs::write(dir.join("Cargo.toml"), text).expect("a crate manifest");
        }
        assert!(
            foreign_copy(&scratch.path("inheriting"), &[library(built.clone())]).is_some(),
            "a manifest Cargo accepts declares its name"
        );
        assert_eq!(
            foreign_copy(&scratch.path("longer"), &[library(built)]),
            None,
            "a longer name is another package"
        );
    }

    #[test]
    fn a_crate_compiled_through_a_symlink_is_not_a_copy_of_itself() {
        // Cargo compiles in the path as given to `--manifest-path`, symlinks included.
        let scratch = Scratch::new("compiled-symlink");
        scratch.crate_at("one/tools/tool/lib", "a-tool");
        let link = scratch.path("link");
        link_dir(scratch.path("one"), &link);
        let through = library(link.join("tools/tool/lib"));
        assert_eq!(foreign_copy(&scratch.path("one"), &[through]), None);
    }

    #[test]
    fn a_tree_reached_through_a_symlink_is_not_its_own_copy() {
        let scratch = Scratch::new("symlink");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        let link = scratch.path("link");
        link_dir(scratch.path("one"), &link);
        assert_eq!(foreign_copy(&link, &[library(built)]), None);
        // Inside the tree, a symlink to the compiled directory is no copy either.
        let real = scratch.crate_at("tree/real/tool/lib", "a-tool");
        link_dir(scratch.path("tree/real/tool"), scratch.path("tree/tool"));
        assert_eq!(foreign_copy(&scratch.path("tree"), &[library(real)]), None);
    }

    #[test]
    fn the_refusal_names_both_directories_every_package_to_clean_and_the_prevention() {
        let scratch = Scratch::new("refusal");
        let built = scratch.crate_at("one/tools/tool/lib", "a-tool");
        scratch.crate_at("two/tools/tool/lib", "a-tool");
        let why = refuse_a_foreign_build(
            &scratch.path("two"),
            &[library(built.clone())],
            &["a-binary", "a-tool"],
        )
        .expect_err("a refusal");
        assert!(why.contains(&built.display().to_string()), "{why}");
        assert!(why.contains("two"), "{why}");
        let profile = if cfg!(debug_assertions) {
            ""
        } else {
            " --release"
        };
        assert!(
            why.contains(&format!("cargo clean{profile} -p a-binary -p a-tool")),
            "{why}"
        );
        assert!(why.contains("tie each build to its checkout"), "{why}");
        assert_eq!(
            refuse_a_foreign_build(&scratch.path("one"), &[library(built)], &["a-tool"]),
            Ok(())
        );
    }
}
