//! Exercise project adoption through the pinned binary.
mod links;

use std::{fs, path::Path, process::Command};

fn project() -> tempfile::TempDir {
    let dir = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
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
    cmd.current_dir(root)
        .args(["setup", "--migrate", "--handbook"]);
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

// A released 0.12.0 workflow template, retained only as test data.
const SEARCH: &str = ".claude/workflows/knowledge-architect-record-search.js";
const TEMPLATE: &str = include_str!("legacy-search.txt");

/// The real installation is recoverable and repeat migration changes nothing.
/// Mutation checked by dropping the move into the recovery directory.
#[test]
fn preview_then_migrate() {
    let dir = project();
    let root = dir.path();
    fs::create_dir_all(root.join(SEARCH).parent().unwrap()).unwrap();
    let old = TEMPLATE.replace("{{command}}", "klarch").into_bytes();
    fs::write(root.join(SEARCH), &old).unwrap();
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
    assert_eq!(fs::read(root.join(SEARCH)).unwrap(), old);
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
    assert_eq!(fs::read(root.join(backup).join(SEARCH)).unwrap(), old);
    assert!(!root.join(SEARCH).exists());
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
    assert!(!entry.contains("`klarch orient`") && entry.contains("project prose"));
    assert!(setup(root, true, 0).contains("Already current"));
    assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), entry);
}

/// Workflow substitution escaped quotes, backslashes and JS line separators.
/// Mutation checked by treating a workflow like a plain Markdown template.
#[test]
fn legacy_escaping() {
    let dir = project();
    let root = dir.path();
    let manifest = root.join("knowledge-architect.toml");
    let text = fs::read_to_string(&manifest).unwrap();
    fs::write(
        manifest,
        text.replace(
            "[project]",
            "[project]\ncommand = \"a'b\\\\c\\u2028\\u2029\"",
        ),
    )
    .unwrap();
    let path = root.join(SEARCH);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bytes = TEMPLATE.replace("{{command}}", r"a\'b\\c\u2028\u2029");
    fs::write(&path, bytes).unwrap();
    setup(root, true, 0);
    assert!(!path.exists());
}

/// Each uncertainty stops before the first write. Mutations checked by
/// bypassing the digest, command bytes and redirected path guard separately.
#[test]
fn refuse_before_writing() {
    let dir = project();
    let root = dir.path();
    let outside = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    let path = root.join(SEARCH);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let installed = TEMPLATE.replace("{{command}}", "klarch");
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
    let mut base = fs::read_to_string(&manifest).unwrap();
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
        if names.is_empty() {
            base = fs::read_to_string(&manifest).unwrap();
        }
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

fn run(root: &Path, args: &[&str], expected: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    let result = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(expected), "{args:?} {result}");
    result
}
fn git(root: &Path, args: &[&str]) {
    let result = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

/// A staged entry and tracked additions use index bytes. Historical citations
/// resolve against old installed definitions and stale current ones receive
/// no automatic fix. Mutations checked by selecting only installed trees
/// and by skipping entry and project source checks. Treating unrelated
/// AGENTS.md prose as evidence of adoption breaks the historical commit.
#[test]
fn old_and_new() {
    let dir = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    run(dir.path(), &["init", "--docs-only", "example"], 0);
    let root = &dir.path().join("example");
    // Reconstruct a checkout that predates handbook ownership.
    let manifest = root.join("knowledge-architect.toml");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)
            .unwrap()
            .replace("handbook = \"v1\"\n", ""),
    )
    .unwrap();
    for dir in ["handbook", "handbook-src"] {
        fs::remove_dir_all(root.join(".knowledge-architect").join(dir)).unwrap();
    }
    fs::remove_dir_all(root.join(".claude/agents")).unwrap();
    fs::write(root.join("AGENTS.md"), "# Existing project instructions\n").unwrap();
    fs::write(root.join("CLAUDE.md"), format!("@{PRIMER}\n")).unwrap();
    fs::write(
        root.join(".gitignore"),
        "CLAUDE.local.md\n/.knowledge-architect/worktrees/\n",
    )
    .unwrap();
    fs::create_dir_all(root.join(PRIMER).parent().unwrap()).unwrap();
    fs::write(root.join(PRIMER), "# Old primer\n").unwrap();
    let skill = ".claude/skills/knowledge-architect-example/SKILL.md";
    fs::create_dir_all(root.join(skill).parent().unwrap()).unwrap();
    fs::write(root.join(skill), "# Example\n\n## Old `##same-name`\n").unwrap();
    let old = "`skill@knowledge-architect-example@same-name`";
    fs::write(root.join("README.md"), format!("# Example\n\n{old}\n")).unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "Record old instructions"]);
    fs::remove_file(root.join(skill)).unwrap();
    fs::remove_file(root.join(PRIMER)).unwrap();
    setup(root, true, 0);
    let design = "# Choices\n\n## Decision `subject:same-name`\n\n### Why\n";
    fs::write(root.join("docs/design/choices.md"), design).unwrap();
    fs::write(
        root.join("docs/design/README.md"),
        "# Design\n\n- `design-area@example@choices`\n",
    )
    .unwrap();
    git(root, &["add", "."]);
    let stale = run(root, &["check", "--fix"], 1);
    assert!(
        stale.contains("no longer a documentation entity"),
        "{stale}"
    );
    assert!(fs::read_to_string(root.join("README.md"))
        .unwrap()
        .contains(old));
    assert!(!root.join(PRIMER).exists());
    fs::write(
        root.join("README.md"),
        "# Example\n\n`design@example@same-name`\n",
    )
    .unwrap();
    run(root, &["check", "--fix"], 0);
    git(root, &["add", "."]);
    let entry = root.join("AGENTS.md");
    let original = fs::read_to_string(&entry).unwrap();
    fs::write(&entry, "different").unwrap();
    let errors = run(root, &["check"], 1);
    assert!(errors.contains("AGENTS.md"), "{errors}");
    run(root, &["check", "--staged"], 0);
    git(root, &["commit", "-qm", "Use shared instructions"]);
    run(root, &["commits", "HEAD"], 0);
    fs::write(&entry, original).unwrap();
    let ignore = root.join(".gitignore");
    let rules = fs::read_to_string(&ignore).unwrap();
    fs::write(&ignore, rules.replace("/.knowledge-architect/local.md", "")).unwrap();
    git(root, &["add", ".gitignore"]);
    fs::write(&ignore, rules).unwrap();
    assert!(run(root, &["check", "--staged"], 1).contains("overly broad"));
    run(root, &["check"], 0);
}

/// Check every worker selection after adoption and refuse broad ignores.
/// Mutation checked by omitting the methodology visibility query.
#[test]
fn shared_checks() {
    let dir = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    run(dir.path(), &["init", "example"], 0);
    let root = &dir.path().join("example");
    setup(root, true, 0);
    let path = root.join("knowledge-architect.toml");
    let base = fs::read_to_string(&path).unwrap();
    run(root, &["check"], 0);
    // The selection decides which definitions exist. Dropping a harness
    // removes ours and leaves the project's own agents alone.
    let ours = [
        root.join(".claude/agents/knowledge-architect"),
        root.join(".codex/agents/knowledge-architect"),
    ];
    // The next generation would delete the documents of a component there.
    let taken = ".claude/agents/knowledge-architect/x";
    run(
        root,
        &["new-component", taken, "--description", "Service"],
        2,
    );
    assert!(!root.join(taken).exists());
    let own = root.join(".claude/agents/knowledge-architect-mine.md");
    fs::write(&own, "Preserve my work.\n").unwrap();
    for (workers, expected) in [
        (r#"["codex"]"#, [false, true]),
        (r#"["claude","codex"]"#, [true, true]),
        ("[]", [false, false]),
        (r#"["claude"]"#, [true, false]),
    ] {
        fs::write(&path, format!("{base}\n[agents]\nharness = {workers}\n")).unwrap();
        run(root, &["check"], 1);
        run(root, &["generate"], 0);
        run(root, &["check"], 0);
        let present = ours
            .each_ref()
            .map(|dir| fs::read_dir(dir).is_ok_and(|mut files| files.next().is_some()));
        assert_eq!(present, expected, "{workers}");
        assert_eq!(fs::read_to_string(&own).unwrap(), "Preserve my work.\n");
    }
    fs::write(
        &path,
        format!("{base}\n[agents]\nharness = [\"unknown\"]\n"),
    )
    .unwrap();
    assert!(run(root, &["check"], 1).contains("no harness this tool knows"));
    fs::write(&path, base).unwrap();
    let ignore = root.join(".gitignore");
    let mut rules = fs::read_to_string(&ignore).unwrap();
    // The check cannot see ignored pages. Generation has to name the rule's
    // effect, since the files it wrote earlier still look current on disk.
    fs::write(&ignore, format!("{rules}.claude/\n")).unwrap();
    assert!(run(root, &["check"], 1).contains("missing"));
    let refusal = run(root, &["generate"], 2);
    assert!(refusal.contains("Git ignores"), "{refusal}");
    git(root, &["add", "."]);
    git(
        root,
        &["rm", "-rq", "--cached", "--ignore-unmatch", ".claude"],
    );
    let refusal = run(root, &["generate", "--staged"], 2);
    assert!(refusal.contains("Git ignores"), "{refusal}");
    git(root, &["reset", "-q"]);
    // The advice in the refusal has to work as written.
    assert!(refusal.contains("`.claude/*` followed by `!.claude/agents/`"));
    fs::write(&ignore, format!("{rules}.claude/*\n!.claude/agents/\n")).unwrap();
    run(root, &["generate"], 0);
    run(root, &["check"], 0);
    rules.push_str("/.knowledge-architect/\n");
    fs::write(ignore, rules).unwrap();
    assert!(run(root, &["check"], 1).contains("overly broad"));
}

/// Removing the root entry cannot confer ownership of legacy files.
/// Mutation checked by selecting the historical layout on disk and in
/// the index independently when AGENTS.md is absent.
#[test]
fn missing_entry_never_reactivates_installation() {
    let dir = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    run(dir.path(), &["init", "example"], 0);
    let root = &dir.path().join("example");
    fs::remove_file(root.join("AGENTS.md")).unwrap();
    fs::write(root.join("CLAUDE.md"), "# Local directions\n").unwrap();
    let local = root.join(".claude/agents/knowledge-architect-mine.md");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    fs::write(&local, "Preserve my work.\n").unwrap();
    git(root, &["add", "."]);
    let report = run(root, &["check", "--staged"], 1);
    assert!(report.contains("AGENTS.md"), "{report}");
    run(root, &["check", "--fix"], 0);
    assert!(root.join("AGENTS.md").exists());
    assert_eq!(fs::read_to_string(&local).unwrap(), "Preserve my work.\n");
    assert!(!root.join(PRIMER).exists());
    run(root, &["install-agent-skills"], 2);
    assert_eq!(fs::read_to_string(&local).unwrap(), "Preserve my work.\n");
}

fn handbook(root: &Path, apply: bool, code: i32) -> String {
    let mut args = vec!["setup", "--handbook"];
    if apply {
        args.push("--apply");
    }
    run(root, &args, code)
}

const INTRO: &str = ".knowledge-architect/handbook-src/introduction.md";

fn marker_free(text: &str) -> bool {
    !text
        .to_ascii_lowercase()
        .contains("<!-- knowledge-architect:")
}

/// Preview writes nothing; apply moves project prose byte for byte into the
/// handbook introduction and the generated entry, and repeats are current.
#[test]
fn handbook_adoption() {
    for prose in ["# Local\n\nΔ prose\n", "# Local\r\n\r\nΔ prose\r\n"] {
        let dir = project();
        let root = dir.path();
        fs::write(root.join("AGENTS.md"), prose).unwrap();
        let preview = handbook(root, false, 0);
        assert!(preview.contains(INTRO), "{preview}");
        assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), prose);
        assert_eq!(
            fs::read_to_string(root.join(".gitignore")).unwrap(),
            "/CLAUDE.local.md\n"
        );
        assert!(!root.join(".knowledge-architect").exists());
        handbook(root, true, 0);
        let intro = fs::read_to_string(root.join(INTRO)).unwrap();
        assert!(
            intro.ends_with(prose) && intro.len() > prose.len(),
            "{intro:?}"
        );
        let entry = fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert!(
            entry.contains(prose.replace("\r\n", "\n").trim()),
            "{entry}"
        );
        let role = fs::read_to_string(root.join(".knowledge-architect/handbook/roles/searcher.md"))
            .unwrap();
        assert!(!role.contains("Δ prose"));
        assert!(handbook(root, true, 0).contains("Already current."));
        assert_eq!(fs::read_to_string(root.join(INTRO)).unwrap(), intro);
        assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), entry);
    }
}

/// An existing managed entry upgrades without carrying the old block along.
#[test]
fn handbook_upgrade() {
    let dir = project();
    let root = dir.path();
    let prose = "# Existing project instructions\n";
    let prefix = include_str!("../../knowledge/methodology/src/introduction.txt")
        .replace("{command}", "klarch");
    fs::write(root.join("AGENTS.md"), format!("{prefix}{prose}")).unwrap();
    assert!(!marker_free(
        &fs::read_to_string(root.join("AGENTS.md")).unwrap()
    ));
    handbook(root, true, 0);
    let intro = fs::read_to_string(root.join(INTRO)).unwrap();
    let entry = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(intro.ends_with(prose) && marker_free(&intro), "{intro}");
    assert!(
        entry.contains(prose.trim()) && marker_free(&entry),
        "{entry}"
    );
    assert!(handbook(root, true, 0).contains("Already current."));
}

/// Unowned generated output and ignored sources refuse before any write.
#[test]
fn handbook_refusals() {
    let dir = project();
    let root = dir.path();
    let prose = "project prose\n";
    fs::write(root.join("AGENTS.md"), prose).unwrap();
    let untouched = |ignore: &str| {
        assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), prose);
        assert_eq!(fs::read_to_string(root.join(".gitignore")).unwrap(), ignore);
        assert!(!root.join(".knowledge-architect/handbook-src").exists());
    };
    let stray = root.join(".knowledge-architect/handbook/mine.md");
    fs::create_dir_all(stray.parent().unwrap()).unwrap();
    fs::write(&stray, "mine").unwrap();
    handbook(root, true, 2);
    untouched("/CLAUDE.local.md\n");
    assert_eq!(fs::read_to_string(&stray).unwrap(), "mine");
    fs::remove_dir_all(root.join(".knowledge-architect")).unwrap();
    let ignored = "/CLAUDE.local.md\n/.knowledge-architect/handbook-src/\n";
    fs::write(root.join(".gitignore"), ignored).unwrap();
    handbook(root, true, 2);
    untouched(ignored);
}

/// Checked conversion preserves the editable fragment, including author
/// comments, and presents the old condition to readers of the addition.
#[test]
fn handbook_additions() {
    let dir = project();
    let root = dir.path();
    let base = root.join(".knowledge-architect");
    fs::create_dir(&base).unwrap();
    let old = base.join("methodology.toml");
    fs::write(
        &old,
        r#"version = 1
[fragments]
detail = "%% background\nLook at the report."
[[addition]]
id = "startup"
activity = "session"
role = "main"
text = "Project overview"
[[addition]]
id = "extra"
activity = "configuration"
role = "main"
when = ["report-rejected", "input-changed"]
text = "{{fragment:detail}}"
"#,
    )
    .unwrap();
    handbook(root, false, 0);
    assert!(old.exists());
    handbook(root, true, 0);
    assert!(!old.exists());
    assert!(fs::read_to_string(root.join("AGENTS.md"))
        .unwrap()
        .contains("Project overview"));
    let source = fs::read_to_string(base.join("handbook-src/fragments/detail.md")).unwrap();
    assert!(source.contains("%% background"));
    let reference = fs::read_to_string(base.join("handbook/references/handbook.md")).unwrap();
    assert!(reference.contains("a report failed validation or an input has changed"));
    assert!(reference.contains("Look at the report.") && !reference.contains("%% background"));
}

/// Old fenced fragment calls expanded and old command tokens were literal.
#[test]
fn handbook_refuses_changed_expansion() {
    let dir = project();
    let root = dir.path();
    let base = root.join(".knowledge-architect");
    fs::create_dir(&base).unwrap();
    let old = base.join("methodology.toml");
    for text in ["{{command}}", "~~~\n{{fragment:detail}}\n~~~"] {
        let config = format!(
            r#"version = 1
[fragments]
detail = "Read the report"
[[addition]]
id = "extra"
activity = "session"
role = "main"
text = """{text}"""
"#
        );
        fs::write(&old, &config).unwrap();
        assert!(handbook(root, true, 2).contains("change meaning"));
        assert_eq!(fs::read_to_string(&old).unwrap(), config);
        assert!(!base.join("handbook-src").exists());
    }
}

#[test]
fn adoption_needs_the_purposes_before_writing_the_map() {
    let dir = project();
    let root = dir.path();
    let manifest = root.join("knowledge-architect.toml");
    let text = fs::read_to_string(&manifest)
        .unwrap()
        .replace("components = []", "components = ['svc']");
    fs::write(&manifest, &text).unwrap();
    for apply in [false, true] {
        let report = setup(root, apply, 2);
        assert!(
            report.contains("description") && report.contains("svc"),
            "{report}"
        );
        assert_eq!(fs::read_to_string(&manifest).unwrap(), text);
        assert!(!root.join("AGENTS.md").exists());
    }
}
