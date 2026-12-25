//! `klarch setup --handbook`: adopting the handbook in a project that exists.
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
    cmd.current_dir(root).args(["setup", "--handbook"]);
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

/// What 0.12.0 installed can hold the project's own edits, and shares its names with files that a
/// project may add, per `design@cli@setup-ownership`.
#[test]
fn an_older_installation_stays_in_place() {
    let dir = project();
    let root = dir.path();
    let old = [
        (PRIMER, "# Old primer\n"),
        (
            ".claude/agents/knowledge-architect-spec-first-reviewer.md",
            "adapted",
        ),
        (".claude/skills/knowledge-architect-review/SKILL.md", "old"),
        (
            "CLAUDE.md",
            "@.claude/knowledge-architect/PRIMER.md\r\nmine",
        ),
        ("CLAUDE.local.md", "private-marker"),
    ];
    for (path, text) in old {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), text).unwrap();
    }
    let report = setup(root, true, 0);
    assert!(!report.contains("private-marker"));
    for (path, text) in old {
        assert_eq!(fs::read_to_string(root.join(path)).unwrap(), text, "{path}");
    }
    assert!(root.join(".claude/agents/knowledge-architect").is_dir());
}

/// An AGENTS.md that our sources could not hold, and a link that leads out of the project.
#[test]
fn refuse_before_writing() {
    let dir = project();
    let root = dir.path();
    let outside = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    fs::write(root.join("AGENTS.md"), "%% project notes").unwrap();
    assert!(setup(root, true, 2).contains("AGENTS.md"));
    assert_eq!(
        fs::read_to_string(root.join("AGENTS.md")).unwrap(),
        "%% project notes"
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

/// The private paths have to stay ignored and inside the project's own repository.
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

/// `check` sends a project to `setup` when a later rule exposes a private file. `setup` has to repair
/// it, although the rule that hides the file is already there.
#[test]
fn a_private_rule_undone_by_a_later_one_is_repeated() {
    let dir = project();
    let root = dir.path();
    setup(root, true, 0);
    let ignore = root.join(".gitignore");
    let rule = "/.knowledge-architect/local.md\n";
    let undone = format!("{}!{rule}", fs::read_to_string(&ignore).unwrap());
    fs::write(&ignore, &undone).unwrap();
    setup(root, true, 0);
    assert_eq!(
        fs::read_to_string(&ignore).unwrap(),
        format!("{undone}{rule}")
    );
}

/// The choice of harnesses changes the agent definitions and never AGENTS.md.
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

/// Each tree is judged by its own files. A commit from before the handbook passes `commits` with the
/// instructions it had, and `check --staged` ignores what only the working tree changed. A citation of
/// an old skill is reported and never rewritten.
#[test]
fn old_and_new() {
    let dir = tempfile::TempDir::with_prefix("klarch-setup-").unwrap();
    run(dir.path(), &["init", "--docs-only", "example"], 0);
    let root = &dir.path().join("example");
    // Rebuild a checkout from before the handbook.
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
    fs::remove_file(root.join("CLAUDE.md")).unwrap();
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
        stale.contains("no longer an entry of the record"),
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

/// The handbook after adoption, for each choice of harnesses and under ignore rules that hide it.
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

/// Without AGENTS.md, files that look like an older installation still belong to the project.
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
}

/// `setup` replaces a file by renaming a new one over it. It must not open to everybody a file that its
/// owner had restricted. Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_replaced_file_keeps_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project();
    let entry = dir.path().join("AGENTS.md");
    fs::write(&entry, "project prose\n").unwrap();
    fs::set_permissions(&entry, fs::Permissions::from_mode(0o600)).unwrap();
    handbook(dir.path(), true, 0);
    assert_ne!(fs::read_to_string(&entry).unwrap(), "project prose\n");
    assert_eq!(
        fs::metadata(&entry).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

fn handbook(root: &Path, apply: bool, code: i32) -> String {
    let mut args = vec!["setup", "--handbook"];
    if apply {
        args.push("--apply");
    }
    run(root, &args, code)
}

const INTRO: &str = ".knowledge-architect/handbook-src/introduction.md";

/// A preview writes nothing. An apply moves the project's text whole, and a second one has nothing to
/// do.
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
        assert_eq!(
            fs::read_to_string(root.join(".gitignore")).unwrap(),
            "/CLAUDE.local.md\n/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\n"
        );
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

/// A page we did not write and an ignored source each stop the run before its first write.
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

/// AGENTS.md lists the goals. Adoption once left out a goal without an identifier, and said that a
/// project had none where the file could not be read or still had the goals of 0.12 at level two.
/// An upgrade converts those after adoption, so it goes on and says that the list is missing.
#[test]
fn adoption_writes_no_partial_list_of_goals() {
    let good = "# Goals\n\n### Good `##good`\n";
    let adopted = |goals: &[u8]| {
        let dir = project();
        let root = dir.path();
        fs::create_dir(root.join("docs")).unwrap();
        fs::write(root.join("docs/goals.md"), goals).unwrap();
        let report = handbook(root, true, 0);
        (report, fs::read_to_string(root.join("AGENTS.md")).unwrap())
    };
    for (goals, reason) in [
        (b"# Goals\n\n## Good `##good`\n".to_vec(), "level three"),
        (format!("{good}\n### Lost\n").into_bytes(), "no identifier"),
        (
            format!("{good}\n### Two `##good`\n").into_bytes(),
            "another goal",
        ),
        (
            b"# Goals\n\n### Caf\xe9 `##good`\n".to_vec(),
            "cannot be read",
        ),
    ] {
        let (report, entry) = adopted(&goals);
        for text in [&report, &entry] {
            assert!(
                text.contains(reason) && text.contains("docs/goals.md"),
                "{text}"
            );
        }
        assert!(
            entry.contains("The titles are missing")
                && !entry.contains("goal@good")
                && !entry.contains("no goals yet"),
            "{entry}"
        );
    }
    let (report, entry) = adopted(good.as_bytes());
    assert!(entry.contains("- Good · `goal@good`"), "{entry}");
    assert!(!report.contains("does not list the goals"), "{report}");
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
