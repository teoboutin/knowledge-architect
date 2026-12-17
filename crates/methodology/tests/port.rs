//! Temporary comparison during the executable methodology migration.
//! Keep the installed suite and inventory in sync until cutover.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

fn inventory(root: &Path, source: &Path, files: &mut BTreeMap<String, String>) {
    let path = root.join(source);
    if path.is_dir() {
        for item in path.read_dir().unwrap() {
            inventory(root, &source.join(item.unwrap().file_name()), files);
        }
    } else {
        let name = source.to_str().unwrap().replace('\\', "/");
        use std::fmt::Write;
        let mut hash = String::new();
        for b in Sha256::digest(std::fs::read(path).unwrap()) {
            write!(hash, "{b:02x}").unwrap();
        }
        assert!(files.insert(name, hash).is_none());
    }
}

/// A missing role, a changed trigger and a new source all require
/// comparison. Mutation ignores the shared fragments.
#[test]
fn baseline() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let mut files = BTreeMap::new();
    for dir in ["content", "fragments", "snippets", "docs/design"] {
        inventory(
            root,
            &Path::new("crates/agent-skills").join(dir),
            &mut files,
        );
    }
    for dir in [".claude/skills", ".claude/agents", ".claude/workflows"] {
        for entry in root.join(dir).read_dir().unwrap() {
            let name = entry.unwrap().file_name();
            if name.to_str().unwrap().starts_with("klarch-") {
                inventory(root, &Path::new(dir).join(name), &mut files);
            }
        }
    }
    let baseline = root.join("crates/methodology/tests/baseline");
    let mut mapped = String::new();
    for group in ["session", "setup", "recording", "review", "audit", "plan"] {
        mapped.push_str(&std::fs::read_to_string(baseline.join(format!("{group}.txt"))).unwrap());
    }
    for line in std::fs::read_to_string(baseline.join("sources.txt"))
        .unwrap()
        .lines()
    {
        let (hash, path) = line.split_once("  ").unwrap();
        assert_eq!(
            files.remove(path).as_deref(),
            Some(hash),
            "reconcile {path}"
        );
        if path.contains("/docs/design/") {
            let text = std::fs::read_to_string(root.join(path)).unwrap();
            for head in text.lines().filter(|l| l.starts_with("### ")) {
                let id = head.rsplit_once("`##").unwrap().1.trim_end_matches('`');
                assert!(
                    mapped
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                        .any(|word| word == id),
                    "unmapped decision {id}"
                );
            }
        }
    }
    assert!(files.is_empty(), "unmapped sources {files:?}");
}
