//! Our `.gitattributes` has to give LF in every checkout and every commit, whatever the machine's
//! Git says. Most files here are compared, embedded or parsed byte for byte, and Git for Windows
//! checks out CRLF by default. See `design@knowledge-architect@line-endings-of-this-repository`.

use std::path::Path;
use std::process::Command;

// Ties this test to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
// This package has no library that would.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// What a Git command in `repo` prints with this value of `core.autocrlf`.
fn git(repo: &Path, autocrlf: &str, args: &[&str]) -> Vec<u8> {
    let out = Command::new("git")
        .args(["-c", &format!("core.autocrlf={autocrlf}")])
        // The machine's own settings must not decide. With `core.safecrlf=true` Git refuses to add
        // the files with CRLF.
        .args(["-c", "core.safecrlf=false", "-c", "core.eol=native"])
        .args(["-c", "core.excludesFile=/dev/null"])
        .args(args)
        // In a hook they name the caller's repository, whose index `add -A` would replace. Cargo's
        // runner removes them on Linux and macOS alone.
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(repo)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

/// Each file exposes another mistake in `.gitattributes`. A pattern such as `*.md` misses the names
/// without a known extension. `* -text` leaves the CRLF files as they are. Without `eol=lf` the
/// checkout follows the machine, and without `auto` the binary file is converted.
#[test]
fn every_text_file_is_checked_out_with_lf_and_committed_with_lf() {
    for autocrlf in ["true", "false"] {
        let scratch = tempfile::TempDir::with_prefix("klarch-line-endings-").expect("a directory");
        let repo = scratch.path();
        git(repo, autocrlf, &["init", "-q"]);
        let attributes = include_str!("../../../.gitattributes");
        std::fs::write(repo.join(".gitattributes"), attributes).expect("the attributes");
        // Git's own attributes know nothing of `.unnamed`, and `Lf` has no extension.
        for file in ["lf.md", "lf.unnamed", "Lf"] {
            std::fs::write(repo.join(file), "one\ntwo\n").expect("a file with LF");
        }
        for file in ["crlf.rs", "crlf.unnamed", "Crlf"] {
            std::fs::write(repo.join(file), "one\r\ntwo\r\n").expect("a file with CRLF");
        }
        let binary = b"one\0\r\ntwo\n";
        std::fs::write(repo.join("binary"), binary).expect("a file that is no text");
        git(repo, autocrlf, &["add", "-A"]);
        assert_eq!(
            git(repo, autocrlf, &["cat-file", "blob", ":binary"]),
            binary
        );
        for file in [
            "lf.md",
            "lf.unnamed",
            "Lf",
            "crlf.rs",
            "crlf.unnamed",
            "Crlf",
        ] {
            let staged = git(repo, autocrlf, &["cat-file", "blob", &format!(":{file}")]);
            assert_eq!(staged, b"one\ntwo\n", "{file} staged, autocrlf={autocrlf}");
            std::fs::remove_file(repo.join(file)).expect("the file");
            git(repo, autocrlf, &["checkout-index", "--", file]);
            let checked_out = std::fs::read(repo.join(file)).expect("the file checked out");
            assert_eq!(
                checked_out, b"one\ntwo\n",
                "{file} checked out, autocrlf={autocrlf}"
            );
        }
    }
}

/// The test above tries a few names. This one finds a later line in `.gitattributes` that makes an
/// exception for some of our files.
#[test]
fn every_tracked_file_takes_the_attributes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = git(&root, "false", &["ls-files", "-z"]);
    let list = String::from_utf8(files).expect("UTF-8 names");
    let names: Vec<&str> = list.split_terminator('\0').collect();
    assert!(names.len() > 1, "{names:?}");
    // Without the machine's own attributes file. It gives way to ours, but it could hide that a
    // line is missing there.
    let mut args = vec!["-c", "core.attributesFile=/dev/null", "check-attr", "-z"];
    args.extend(["text", "eol", "--"]);
    for chunk in names.chunks(200) {
        let args: Vec<&str> = args.iter().chain(chunk).copied().collect();
        let out = String::from_utf8(git(&root, "false", &args)).expect("UTF-8");
        let fields: Vec<&str> = out.split_terminator('\0').collect();
        for field in fields.chunks(3) {
            let expected = if field[1] == "text" { "auto" } else { "lf" };
            assert_eq!(field[2], expected, "{field:?}");
        }
    }
}
