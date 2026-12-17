//! Exercise project adoption through the pinned binary.
mod links;

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap()
        .success());
    fs::write(root.join("knowledge-architect.toml"),format!("[project]\nname = \"example\"\nchecker-version = \"{}\"\ncomponents = []\n[walk]\nskip-dirs = []\nskip-files = []\n",knowledge_architect::CHECKER_VERSION)).unwrap();
    fs::write(root.join(".gitignore"), "/CLAUDE.local.md\n").unwrap();
    dir
}

fn setup(root: &Path, apply: bool, code: i32) -> String {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_klarch"));
    cmd.current_dir(root).args(["setup", "--migrate"]);
    if apply {
        cmd.arg("--apply");
    }
    let out = cmd.output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(code), "{text}");
    text
}

const PRIMER: &str = ".claude/knowledge-architect/PRIMER.md";

/// The real installation is recoverable and repeat migration changes nothing.
/// Mutation checked by dropping the move into the recovery directory.
#[test]
fn preview_then_migrate() {
    let dir = project();
    let root = dir.path();
    for &(path, template) in knowledge_architect_agent_skills::FILES {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(
            root.join(path),
            knowledge_architect_agent_skills::render(path, template, "klarch"),
        )
        .unwrap();
    }
    let old = fs::read(root.join(PRIMER)).unwrap();
    fs::write(root.join("AGENTS.md"), "project prose").unwrap();
    fs::write(
        root.join("CLAUDE.md"),
        format!("@{PRIMER}\r\nproject instructions"),
    )
    .unwrap();
    fs::write(root.join("CLAUDE.local.md"), "private-marker").unwrap();
    fs::create_dir_all(root.join(".claude/skills/mine")).unwrap();
    let mine = root.join(".claude/skills/mine/SKILL.md");
    fs::write(&mine, "keep").unwrap();
    let preview = setup(root, false, 0);
    assert!(preview.contains("Preview only"));
    assert_eq!(fs::read(root.join(PRIMER)).unwrap(), old);
    assert_eq!(
        fs::read_to_string(root.join("AGENTS.md")).unwrap(),
        "project prose"
    );
    assert!(!root.join(".knowledge-architect").exists());
    let result = setup(root, true, 0);
    assert!(!preview.contains("private-marker") && !result.contains("private-marker"));
    let backup = result
        .lines()
        .find_map(|line| line.strip_prefix("Recovery directory "))
        .unwrap();
    assert_eq!(fs::read(root.join(backup).join(PRIMER)).unwrap(), old);
    assert!(!root.join(PRIMER).exists());
    assert_eq!(fs::read_to_string(mine).unwrap(), "keep");
    assert_eq!(
        fs::read_to_string(root.join("CLAUDE.md")).unwrap(),
        "@AGENTS.md\r\nproject instructions"
    );
    assert_eq!(
        fs::read_to_string(root.join(".knowledge-architect/local.md")).unwrap(),
        "private-marker"
    );
    assert!(!root.join("CLAUDE.local.md").exists());
    let entry = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(entry.contains("`klarch orient`") && entry.ends_with("project prose"));
    assert!(setup(root, true, 0).contains("Already current"));
    assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), entry);
}

/// Each uncertainty stops before the first write. Mutations checked by
/// bypassing the digest, command bytes and redirected path guard separately.
#[test]
fn refuse_before_writing() {
    let dir = project();
    let root = dir.path();
    let outside = tempfile::tempdir().unwrap();
    let path = root.join(PRIMER);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let (_, template) = knowledge_architect_agent_skills::FILES
        .iter()
        .find(|(path, _)| *path == PRIMER)
        .unwrap();
    let installed = knowledge_architect_agent_skills::render(PRIMER, template, "klarch");
    for edited in [
        "local edits".to_owned(),
        format!("{installed}local edits"),
        installed.replacen("klarch", "dlarch", 1),
    ] {
        fs::write(&path, &edited).unwrap();
        assert!(setup(root, true, 2).contains("changed legacy"));
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
    }
    fs::remove_file(&path).unwrap();
    fs::write(root.join("AGENTS.md"), "<!-- knowledge-architect:end -->").unwrap();
    assert!(setup(root, true, 2).contains("AGENTS.md"));
    assert_eq!(
        fs::read_to_string(root.join("AGENTS.md")).unwrap(),
        "<!-- knowledge-architect:end -->"
    );
    fs::remove_file(root.join("AGENTS.md")).unwrap();
    links::link_dir(outside.path(), root.join(".knowledge-architect"));
    assert!(setup(root, true, 2).contains("redirected"));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert_eq!(
        fs::read_to_string(root.join(".gitignore")).unwrap(),
        "/CLAUDE.local.md\n"
    );
    assert!(!root.join("AGENTS.md").exists());
}

/// Local storage cannot cross another repository or defeat a nested ignore negation.
/// Mutations checked by bypassing each refusal in setup.
#[test]
fn private_boundaries() {
    let dir = project();
    let root = dir.path();
    let private = root.join(".knowledge-architect");
    fs::create_dir(&private).unwrap();
    fs::write(root.join("CLAUDE.local.md"), "private").unwrap();
    fs::write(private.join(".gitignore"), "!local.md\n").unwrap();
    assert!(setup(root, true, 2).contains("nested ignore"));
    fs::remove_file(private.join(".gitignore")).unwrap();
    fs::create_dir(private.join(".git")).unwrap();
    assert!(setup(root, true, 2).contains("nested repository"));
    fs::remove_dir(private.join(".git")).unwrap();
    links::link_file(root.join("CLAUDE.local.md"), private.join("local.md"));
    assert!(setup(root, true, 2).contains("redirected"));
    assert_eq!(
        fs::read_to_string(root.join("CLAUDE.local.md")).unwrap(),
        "private"
    );
    assert_eq!(
        fs::read_to_string(root.join(".gitignore")).unwrap(),
        "/CLAUDE.local.md\n"
    );
    assert!(!root.join("AGENTS.md").exists());
}

/// Changing the worker set never changes the entry contract. An unknown
/// harness refuses before writing. Mutation checked by ignoring manifest complaints.
#[test]
fn declaration_matrix() {
    let dir = project();
    let root = dir.path();
    let manifest = root.join("knowledge-architect.toml");
    let base = fs::read_to_string(&manifest).unwrap();
    let mut entry = None;
    for names in [
        "",
        r#"["claude"]"#,
        r#"["codex"]"#,
        r#"["codex","claude"]"#,
        "[]",
    ] {
        let table = if names.is_empty() {
            String::new()
        } else {
            format!("[agents]\nharness = {names}\n")
        };
        fs::write(&manifest, format!("{base}{table}")).unwrap();
        setup(root, true, 0);
        let current = fs::read(root.join("AGENTS.md")).unwrap();
        assert_eq!(&current, entry.get_or_insert(current.clone()));
        assert!(setup(root, true, 0).contains("Already current"));
    }
    fs::remove_file(root.join("AGENTS.md")).unwrap();
    fs::write(
        &manifest,
        format!("{base}[agents]\nharness = [\"unknown\"]\n"),
    )
    .unwrap();
    assert!(setup(root, true, 2).contains("unknown"));
    assert!(!root.join("AGENTS.md").exists());
}
