//! `klarch init` and `klarch new-component`, run as a caller runs them, in scratch directories
//! outside this repository, per `design@cli@init-command` and `design@cli@component-command`.

mod links;

use links::{link_dir, link_file};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A scratch directory under the system's temporary directory, removed when dropped. It is outside
/// every git worktree as long as the temporary directory is.
struct Scratch(tempfile::TempDir);

impl Scratch {
    fn new(tag: &str) -> Self {
        Scratch(
            tempfile::TempDir::with_prefix(format!("klarch-init-{tag}-"))
                .expect("a scratch directory"),
        )
    }

    fn dir(&self) -> &Path {
        self.0.path()
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir().join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a parent directory");
        std::fs::write(path, text).expect("a written file");
    }
}

/// Stdout, stderr and the exit code of one run in `dir`, stdin closed.
fn klarch(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("the binary runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Every path under `dir`, relative to it, `.git` left out.
fn listing(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("an entry").path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            out.push(path.strip_prefix(dir).expect("under dir").to_path_buf());
            if path.is_dir() {
                stack.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The claim: the manifest `init` writes pins the version of the binary that wrote it, and
/// names the project after PATH's basename. Shown to discriminate by a mutation that writes
/// another version.
#[test]
fn the_manifest_is_named_after_path_and_pinned_to_this_version() {
    let scratch = Scratch::new("pin");
    let (out, err, code) = klarch(scratch.dir(), &["init", "--docs-only", "probe"]);
    assert_eq!(code, 0, "{out}{err}");
    let manifest =
        std::fs::read_to_string(scratch.path("probe/knowledge-architect.toml")).expect("written");
    let value: toml::Table = toml::from_str(&manifest).expect("the manifest parses");
    let project = value["project"].as_table().expect("[project]");
    assert_eq!(project["name"].as_str(), Some("probe"));
    assert_eq!(
        project["checker-version"].as_str(),
        Some(knowledge_architect::CHECKER_VERSION)
    );
    assert!(project.get("command").is_none(), "{manifest}");
}

/// `--name` overrides the basename and keeps its case.
#[test]
fn a_name_is_written_as_given() {
    let scratch = Scratch::new("named");
    let (out, err, code) = klarch(scratch.dir(), &["init", "dir", "--name", "Other-Name"]);
    assert_eq!(code, 0, "{out}{err}");
    let manifest =
        std::fs::read_to_string(scratch.path("dir/knowledge-architect.toml")).expect("written");
    let value: toml::Table = toml::from_str(&manifest).expect("the manifest parses");
    assert_eq!(value["project"]["name"].as_str(), Some("Other-Name"));
}

/// The claim: `init` refuses a PATH that holds a manifest, exit 2, writing nothing; a manifest
/// above PATH does not refuse it, since a project nested in another is legal.
#[test]
fn a_manifest_at_path_refuses_and_one_above_does_not() {
    let scratch = Scratch::new("existing");
    let (_, _, code) = klarch(scratch.dir(), &["init", "--docs-only", "outer"]);
    assert_eq!(code, 0);
    let before = listing(scratch.dir());
    let (out, err, code) = klarch(scratch.dir(), &["init", "--docs-only", "outer"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("already holds knowledge-architect.toml"),
        "{err}"
    );
    assert_eq!(
        listing(scratch.dir()),
        before,
        "a refused run writes nothing"
    );

    let (out, err, code) = klarch(&scratch.path("outer"), &["init", "--docs-only", "inner"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(scratch
        .path("outer/inner/knowledge-architect.toml")
        .is_file());
}

/// Refused names leave PATH untouched whether parsed from an option or inferred.
/// Project names may begin with the workflow's prefix.
/// Mutation caught by restoring the former prefix refusal.
#[test]
fn a_refused_name_writes_nothing() {
    let scratch = Scratch::new("names");
    for name in ["design", "work", "elsewhere"] {
        let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--name", name]);
        assert_eq!(code, 2, "{name}: {out}{err}");
        assert!(!scratch.path("p").exists(), "{name}: PATH was created");
    }
    assert_eq!(
        klarch(scratch.dir(), &["init", "knowledge-architect-x"]).2,
        0
    );
    // A name taken from PATH reaches no declaration, so `init` refuses it itself.
    for path in ["elsewhere", "work"] {
        let (out, err, code) = klarch(scratch.dir(), &["init", path]);
        assert_eq!(code, 2, "{path}: {out}{err}");
        assert!(!scratch.path(path).exists(), "{path}: PATH was created");
    }
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "p", "--name", "knowledge-architect"],
    );
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a `--name` refused by its form, unspellable in a
/// reference or a reserved word, is refused while parsing, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`:
/// exit 2 with clap's refusal of the value, where a check after parsing would first refuse the
/// manifest PATH already holds, and nothing is written.
/// Mutation checked: the `value_parser` of `--name` removed from `InitArgs` in `path@cli@src/cli/mod.rs`; caught.
#[test]
fn a_name_refused_by_its_form_is_refused_while_parsing() {
    let scratch = Scratch::new("name-parse");
    scratch.write("knowledge-architect.toml", "held\n");
    let before = listing(scratch.dir());
    for name in ["*", "elsewhere"] {
        let (out, err, code) = klarch(scratch.dir(), &["init", ".", "--name", name]);
        assert_eq!(code, 2, "{name}: {out}{err}");
        assert!(err.starts_with("error: invalid value"), "{name}: {err}");
    }
    assert_eq!(listing(scratch.dir()), before);
    assert_eq!(
        std::fs::read_to_string(scratch.path("knowledge-architect.toml")).expect("kept"),
        "held\n"
    );
}

/// The claim: each row of the table of `design@cli@init-follows-cargo-init`, outside a worktree and
/// inside one.
#[test]
fn the_git_rule_holds_in_every_case() {
    let scratch = Scratch::new("git");
    let repo = |rel: &str| scratch.path(rel).join(".git").exists();

    // Outside every worktree.
    assert_eq!(klarch(scratch.dir(), &["init", "new"]).2, 0);
    assert!(repo("new"), "a new directory gets a repository");
    std::fs::create_dir_all(scratch.path("empty")).unwrap();
    assert_eq!(klarch(scratch.dir(), &["init", "empty"]).2, 0);
    assert!(repo("empty"), "an empty directory gets a repository");
    scratch.write("full/notes.txt", "mine");
    let (out, err, code) = klarch(scratch.dir(), &["init", "full"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("--vcs git"), "{err}");
    assert!(!scratch.path("full/knowledge-architect.toml").exists());
    assert!(!repo("full"));
    assert_eq!(
        klarch(scratch.dir(), &["init", "full", "--vcs", "git"]).2,
        0
    );
    assert!(repo("full"));
    scratch.write("bare/notes.txt", "mine");
    assert_eq!(
        klarch(scratch.dir(), &["init", "bare", "--vcs", "none"]).2,
        0
    );
    assert!(!repo("bare") && scratch.path("bare/knowledge-architect.toml").is_file());

    // Inside a worktree.
    std::fs::create_dir_all(scratch.path("host")).unwrap();
    git(&scratch.path("host"), &["init", "-q"]);
    scratch.write("host/sub/notes.txt", "mine");
    assert_eq!(klarch(&scratch.path("host"), &["init", "sub"]).2, 0);
    assert!(
        !repo("host/sub"),
        "inside a worktree no repository is created"
    );
    assert_eq!(
        klarch(&scratch.path("host"), &["init", "nested", "--vcs", "git"]).2,
        0
    );
    assert!(repo("host/nested"), "--vcs git creates one anyway");
}

/// `init` then `check` passes, at the root: a document the check comes to require that `init` does
/// not write fails it, per `design@cli@init-command`.
#[test]
fn init_then_check_passes_at_the_root() {
    let scratch = Scratch::new("ac3-root");
    let (out, err, code) = klarch(scratch.dir(), &["init", "probe"]);
    assert_eq!(code, 0, "{out}{err}");
    let (report, next) = out.split_once("PASSED: no findings").expect("it passes");
    assert!(!report.contains("Next:"), "{report}");
    for step in [
        "project.md",
        "cargo klarch generate",
        "cargo x gates",
        "Cargo.lock",
    ] {
        assert!(next.contains(step), "{step}: {next}");
    }
    let (out, err, code) = klarch(&scratch.path("probe"), &["check"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED: no findings"), "{out}");
    let goals = std::fs::read_to_string(scratch.path("probe/docs/goals.md")).expect("written");
    assert!(!goals.contains("\n### "), "no goal is written: {goals}");
    for kind in ["principles", "assumptions"] {
        let copy = std::fs::read_to_string(scratch.path(&format!("probe/docs/{kind}.md"))).unwrap();
        assert!(
            copy.starts_with("> Generated by knowledge-architect."),
            "{copy}"
        );
        assert!(copy.contains(&format!("No {kind} declared.")), "{copy}");
    }
}

/// Every file under `dir` with its bytes, `.git` left out.
fn snapshot(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    listing(dir)
        .into_iter()
        .map(|rel| {
            let bytes = std::fs::read(dir.join(&rel)).ok();
            (rel, bytes)
        })
        .collect()
}

#[test]
fn init_refuses_an_occupied_reading_copy_before_writing() {
    let scratch = Scratch::new("occupied-copy");
    for kind in ["principles", "assumptions"] {
        scratch.write(&format!("{kind}/docs/{kind}.md"), "# Our notes");
        let before = snapshot(&scratch.path(kind));
        let (out, err, code) = klarch(scratch.dir(), &["init", kind, "--vcs", "git"]);
        assert_eq!(code, 2, "{out}{err}");
        assert!(err.contains("generated reading copy"), "{err}");
        assert_eq!(snapshot(&scratch.path(kind)), before);
    }
}

/// The claims: `assumption` is a kind, so it is refused as a project name, given or taken from
/// PATH, and as a Component's name, with nothing written; and a project declaring a register of
/// that name is refused, so `new-component` over it writes nothing.
#[test]
fn the_assumption_kind_is_no_name_and_no_custom_register() {
    let scratch = Scratch::new("assumption-word");
    for args in [
        &["init", "p", "--name", "assumption"][..],
        &["init", "assumption"],
        &["init", "q", "--component", "assumption", "Service"],
    ] {
        let (out, err, code) = klarch(scratch.dir(), args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert_eq!(listing(scratch.dir()), Vec::<PathBuf>::new(), "{args:?}");
    }

    assert_eq!(klarch(scratch.dir(), &["init", "own"]).2, 0);
    let manifest = scratch.path("own/knowledge-architect.toml");
    let declared = format!(
        "{}\n[registers.assumption]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\
         dir = \"assumptions\"\n",
        std::fs::read_to_string(&manifest).unwrap()
    );
    std::fs::write(&manifest, &declared).unwrap();
    let before = snapshot(&scratch.path("own"));
    let (out, err, code) = klarch(
        &scratch.path("own"),
        &["new-component", "svc", "--description", "Service"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(snapshot(&scratch.path("own")), before);
}

/// A fresh project ignores local information, Work and the pool. Existing
/// rules and unrelated text survive. A linked ignore file blocks every write.
/// Mutation caught by omitting the state rule.
#[test]
fn init_makes_gitignore_ignore_the_local_instruction_file() {
    let scratch = Scratch::new("local-file");
    let gitignore = |rel: &str| std::fs::read_to_string(scratch.path(rel).join(".gitignore"));
    let (out, err, code) = klarch(scratch.dir(), &["init", "--docs-only", "fresh"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED: no findings"), "{out}");
    assert_eq!(
        gitignore("fresh").unwrap(),
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );

    scratch.write("mine/.gitignore", "build/\n!keep\nno-newline");
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "--docs-only", "mine", "--vcs", "git"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED: no findings"), "{out}");
    assert_eq!(
        gitignore("mine").unwrap(),
        "build/\n!keep\nno-newline\n\n# Added by klarch\n/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );

    scratch.write(
        "covered/.gitignore",
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n",
    );
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "--docs-only", "covered", "--vcs", "git"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == "kept     .gitignore"), "{out}");
    assert_eq!(
        gitignore("covered").unwrap(),
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
    assert_eq!(klarch(&scratch.path("covered"), &["check"]).2, 0);

    scratch.write("elsewhere.txt", "not this project's");
    std::fs::create_dir_all(scratch.path("linked")).unwrap();
    link_file(
        scratch.path("elsewhere.txt"),
        scratch.path("linked/.gitignore"),
    );
    let before = listing(scratch.dir());
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "--docs-only", "linked", "--vcs", "git"],
    );
    assert_eq!(
        code, 2,
        "a symbolic link at .gitignore refuses the run: {out}{err}"
    );
    assert_eq!(listing(scratch.dir()), before);
}

/// The claim: `init` writes nothing in the homes of the registers of files, directories and
/// working documents, whose directories stay absent until their first entry, and the check passes over
/// them; the first document creates docs/work/ beside an authored introduction, which survives
/// `generate`, and no listing is generated. Mutation checked: in `owed_documents` of
/// `path@cli@src/create/command.rs`, the File, Directory and Plan shapes owing their README again;
/// caught.
#[test]
fn init_supplies_no_empty_register_home_and_accepts_a_short_plan() {
    let scratch = Scratch::new("plans-layout");
    let (out, err, code) = klarch(scratch.dir(), &["init", "probe"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED: no findings"), "{out}");
    let root = scratch.path("probe");
    for dir in ["docs/work", "docs/open-issues"] {
        assert!(!root.join(dir).exists(), "{dir}: {out}");
    }
    let introduction = "# Plans\n\nOur own words on what a plan is here.\n";
    let readme = "# A first spec\n";
    let spec = root.join("docs/work/a-first-spec");
    std::fs::create_dir_all(&spec).expect("the spec's directory");
    std::fs::write(root.join("docs/work/README.md"), introduction).expect("the introduction");
    std::fs::write(spec.join("README.md"), readme).expect("the spec");
    std::fs::write(
        spec.join("deliberation.md"),
        "# Its deliberation\n\n## Threads\n\n### One thread `##one-thread`\n\nArgued.\n\n\
         ## Arguments\n\nNone.\n",
    )
    .expect("the deliberation");
    let (out, err, code) = klarch(&root, &["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = klarch(&root, &["check"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!root.join("docs/work/index.md").exists());
    assert_eq!(
        std::fs::read_to_string(root.join("docs/work/README.md")).unwrap(),
        introduction
    );
}

/// The managed entry precedes the project's own instructions. README.md
/// and harness-specific files keep every byte.
/// Mutation caught by planning the introduction from empty text.
#[test]
fn existing_documents_are_kept() {
    let scratch = Scratch::new("kept");
    git(scratch.dir(), &["init", "-q"]);
    scratch.write("README.md", "# Mine\n\nMy own words.\n");
    scratch.write("CLAUDE.md", "# Mine\n\nMy own instructions.\n");
    let prose = "# Mine\r\n\r\nInstructions for this project.";
    scratch.write("AGENTS.md", prose);
    let (out, err, code) = klarch(scratch.dir(), &["init", "--name", "mine"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("kept     README.md"), "{out}");
    let entry = std::fs::read_to_string(scratch.path("AGENTS.md")).unwrap();
    assert!(entry.contains(&prose.replace("\r\n", "\n")));
    assert!(std::fs::read_to_string(
        scratch.path(".knowledge-architect/handbook-src/introduction.md")
    )
    .unwrap()
    .ends_with(prose));
    assert_eq!(
        std::fs::read_to_string(scratch.path("README.md")).unwrap(),
        "# Mine\n\nMy own words.\n"
    );
    assert_eq!(
        std::fs::read_to_string(scratch.path("CLAUDE.md")).unwrap(),
        "# Mine\n\nMy own instructions.\n"
    );
    assert!(
        scratch.path("docs/goals.md").is_file(),
        "the missing documents are written"
    );
}

/// The claim: a directory where a file is due, or a symlink at a destination, refuses the run
/// with exit 2 and nothing written, the manifest included.
#[test]
fn an_unwritable_destination_refuses_before_any_write() {
    let scratch = Scratch::new("unwritable");
    git(scratch.dir(), &["init", "-q"]);
    std::fs::create_dir_all(scratch.path("a/README.md")).unwrap();
    let before = listing(&scratch.path("a"));
    let (out, err, code) = klarch(scratch.dir(), &["init", "a"]);
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(listing(&scratch.path("a")), before);

    scratch.write("elsewhere.md", "not this project's");
    std::fs::create_dir_all(scratch.path("b/docs")).unwrap();
    link_file(
        scratch.path("elsewhere.md"),
        scratch.path("b/docs/goals.md"),
    );
    let (out, err, code) = klarch(scratch.dir(), &["init", "b"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("b/knowledge-architect.toml").exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("elsewhere.md")).unwrap(),
        "not this project's"
    );
}

/// The claim: under `--vcs none` outside every worktree, the documents and the root introduction are
/// written, no generated file is written and no check runs, and the run exits 0 saying what comes
/// next.
#[test]
fn outside_a_worktree_the_run_stops_before_the_check() {
    let scratch = Scratch::new("no-vcs");
    let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--vcs", "none"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("git init"), "{out}");
    assert!(scratch.path("p/docs/goals.md").is_file());
    let entry = std::fs::read_to_string(scratch.path("p/AGENTS.md")).unwrap();
    assert!(entry.contains(".knowledge-architect/handbook/methods/design.md"));
    assert!(scratch
        .path("p/.knowledge-architect/handbook/references/setup.md")
        .is_file());
    assert!(!scratch.path("p/CLAUDE.md").exists());
    // Definitions are part of the handbook. Nothing else goes there.
    assert_eq!(
        listing(&scratch.path("p/.claude/agents")).len(),
        listing(&scratch.path("p/.claude")).len() - 1
    );
    assert!(out.contains("check --fix"), "{out}");
    assert!(!out.contains("checked:"), "{out}");
    assert!(!scratch.path("p/docs/open-issues").exists());
}

/// Without Git there is no recovery through history. Even a name that
/// matches a shipped agent belongs to the project.
/// Mutation caught by refusing an existing harness directory.
#[test]
fn outside_a_worktree_harness_files_are_preserved() {
    let scratch = Scratch::new("no-vcs-owned");
    let file = ".claude/agents/knowledge-architect-goal-reviewer.md";
    scratch.write(file, "mine\n");
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", ".", "--name", "p", "--vcs", "none"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(scratch.path(file)).unwrap(),
        "mine\n"
    );
    assert!(!out.contains("(installed)"), "{out}");
}

/// An unrelated harness link is left alone, including its target.
/// Mutation caught by refusing an existing harness directory.
#[test]
fn outside_a_worktree_harness_links_are_preserved() {
    let scratch = Scratch::new("no-vcs-link");
    scratch.write("target.md", "elsewhere\n");
    std::fs::create_dir_all(scratch.path(".claude/agents")).unwrap();
    link_file(
        scratch.path("target.md"),
        scratch.path(".claude/agents/knowledge-architect-mine.md"),
    );
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", ".", "--name", "p", "--vcs", "none"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(scratch
        .path(".claude/agents/knowledge-architect-mine.md")
        .is_symlink());
    assert!(!out.contains("fixed:"), "{out}");
    assert!(!scratch
        .path(".claude/knowledge-architect/PRIMER.md")
        .exists());
    assert_eq!(
        std::fs::read_to_string(scratch.path("target.md")).unwrap(),
        "elsewhere\n"
    );
}

/// The claim: over a clean index, `new-component` says nothing of staged changes, as the predicate that
/// answers it asks the index first. Mutation checked: its first conjunct made true over a clean index.
#[test]
fn new_component_over_a_clean_index_says_nothing_of_staged_changes() {
    let scratch = Scratch::new("clean-component");
    assert_eq!(klarch(scratch.dir(), &["init", "p"]).2, 0);
    let p = scratch.path("p");
    git(&p, &["add", "-A"]);
    git(
        &p,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "p",
        ],
    );
    let (out, err, _) = klarch(&p, &["new-component", "c", "--description", "Service"]);
    assert!(
        !format!("{out}{err}").contains("staged changes"),
        "{out}{err}"
    );
}

/// The claim: `init` over a repository whose index holds staged changes, and no manifest,
/// passes the check: a commit of that index is no project, so `--fix` has no staged tree to
/// compare with.
#[test]
fn init_over_staged_changes_passes() {
    let scratch = Scratch::new("staged");
    let dir = scratch.path("p");
    std::fs::create_dir(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join("notes.txt"), "kept\n").unwrap();
    git(&dir, &["add", "notes.txt"]);
    let (out, err, code) = klarch(&dir, &["init"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("PASSED: no findings"), "{out}");
    assert!(
        !format!("{out}{err}").contains("staged changes"),
        "{out}{err}"
    );
}

/// The comment lines of a manifest, in order.
fn comment_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.find('#').map(|at| l[at..].to_string()))
        .collect()
}

/// Adding a component now changes the generated project map. Even an
/// unrelated staged README leaves two different editions of AGENTS.md,
/// per `design@check@fix-refusal-mixed-state`.
#[test]
fn new_component_over_staged_changes_says_why_it_stops_and_how_to_finish() {
    let scratch = Scratch::new("staged-component");
    assert_eq!(klarch(scratch.dir(), &["init", "--docs-only", "p"]).2, 0);
    let p = scratch.path("p");
    git(&p, &["add", "-A"]);
    git(
        &p,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "p",
        ],
    );
    let readme = std::fs::read_to_string(p.join("README.md")).unwrap();
    std::fs::write(p.join("README.md"), format!("{readme}\nMore.\n")).unwrap();
    git(&p, &["add", "README.md"]);
    let (out, err, code) = klarch(&p, &["new-component", "b", "--description", "Service"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(p.join("b/README.md").exists());
    assert!(format!("{out}{err}").contains("AGENTS.md"));
    assert_eq!(klarch(&p, &["generate"]).2, 0);
    assert!(std::fs::read_to_string(p.join("AGENTS.md"))
        .unwrap()
        .contains("b  b  — Service"));
    assert_eq!(klarch(&p, &["check", "--staged"]).2, 0);

    let introduction = p.join(".knowledge-architect/handbook-src/introduction.md");
    let text = std::fs::read_to_string(&introduction).unwrap();
    std::fs::write(&introduction, format!("{text}\nStaged words.\n")).unwrap();
    git(
        &p,
        &["add", ".knowledge-architect/handbook-src/introduction.md"],
    );
    std::fs::write(
        &introduction,
        format!("{text}\nStaged words.\n\nWorking words.\n"),
    )
    .unwrap();
    let (out, err, code) = klarch(&p, &["new-component", "c", "--description", "Service"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(p.join("c/README.md").exists(), "the Component is written");
    let said = format!("{out}{err}");
    assert!(said.contains("staged changes"), "{said}");
    assert!(
        said.contains("klarch generate --staged") && said.contains("as a whole: klarch generate"),
        "{said}"
    );
    assert_eq!(klarch(&p, &["generate"]).2, 0);
    let (out, err, code) = klarch(&p, &["check"]);
    assert_eq!(code, 0, "{out}{err}");

    // Where no staged tree is there to commit, here one that stops at phase 2 for a required
    // document it lacks, the fix runs, and no note says otherwise.
    git(&p, &["add", "-A"]);
    git(
        &p,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "c",
        ],
    );
    git(&p, &["rm", "-q", "--cached", "README.md"]);
    let (out, err, code) = klarch(&p, &["new-component", "d", "--description", "Service"]);
    assert!(
        !format!("{out}{err}").contains("staged changes"),
        "{out}{err}"
    );
    assert!(p.join("d/docs/design/README.md").exists(), "{out}{err}");
    assert_eq!(
        code, 0,
        "the working tree still holds the README: {out}{err}"
    );
}

/// A manifest's comments survive `new-component` byte for byte, in their order, per
/// `design@cli@component-command`.
#[test]
fn new_component_keeps_every_comment_of_the_manifest() {
    let scratch = Scratch::new("ac1");
    assert_eq!(klarch(scratch.dir(), &["init", "--docs-only", "p"]).2, 0);
    let path = scratch.path("p/knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let text = format!("# above the project table\n{text}")
        .replace(
            "components = []",
            "components = [\n    # inside the array\n]  # after the array",
        )
        .replace("skip-dirs = []", "skip-dirs = []  # in the walk table");
    std::fs::write(&path, &text).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "svc", "--description", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    let after = std::fs::read_to_string(&path).unwrap();
    assert_eq!(comment_lines(&after), comment_lines(&text), "{after}");
    let value: toml::Table = toml::from_str(&after).unwrap();
    assert_eq!(
        value["project"]["components"].as_array().unwrap().len(),
        1,
        "{after}"
    );

    // A reason beside an element stays on that element's line, with or without its comma, and
    // the new element takes a line of its own.
    for (case, comma) in [",", ""].into_iter().enumerate() {
        let project = format!("q{case}");
        let args = [
            "init",
            "--docs-only",
            &project,
            "--component",
            "a",
            "Service",
            "--component",
            "b",
            "Service",
        ];
        assert_eq!(klarch(scratch.dir(), &args).2, 0);
        let path = scratch.path(&format!("{project}/knowledge-architect.toml"));
        let written = std::fs::read_to_string(&path).unwrap();
        let commented = written
            .replace("},\n    {", "}, # reason for a\n    {")
            .replace("},\n]", &format!("}}{comma} # reason for b\n]"));
        std::fs::write(&path, commented).unwrap();
        let (out, err, code) = klarch(
            &scratch.path(&project),
            &["new-component", "svc", "--description", "Service"],
        );
        assert_eq!(code, 0, "{out}{err}");
        let after = std::fs::read_to_string(&path).unwrap();
        for element in ["a", "b"] {
            let line = format!(
                "    {{ path = \"{element}\", description = \"Service\" }}, # reason for {element}"
            );
            assert!(
                after.lines().any(|l| l == line),
                "{line:?} not in:\n{after}"
            );
        }
        assert!(
            after
                .lines()
                .any(|l| l.trim_end_matches(',')
                    == "    { path = \"svc\", description = \"Service\" }"),
            "{after}"
        );
    }
}

/// `new-component` then `check` passes, writing no goals home for the Component, and
/// `init --component` lists the Component once and passes too. Mutation checked: in
/// `carried_by_component` of `path@model@src/manifest/registers.rs`, `Scope::Root => is_root,` made
/// `Scope::Root => true,`, which writes a goals home in the new Component; caught.
/// Retain existing prose and local harness files. Mutation replaces the
/// kept-file report with a write of the scaffold over the original.
#[test]
fn a_component_added_either_way_passes_the_check() {
    let scratch = Scratch::new("ac3-component");
    assert_eq!(klarch(scratch.dir(), &["init", "p"]).2, 0);
    let readme = scratch.path("p/crates/check/README.md");
    let local = scratch.path("p/.claude/agents/knowledge-architect-mine.md");
    for path in [&readme, &local] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "Keep this prose.\n").unwrap();
    }
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "crates/check", "--description", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    for path in [&readme, &local] {
        assert_eq!(std::fs::read_to_string(path).unwrap(), "Keep this prose.\n");
    }
    // The root alone carries the goals home, so `new-component` writes the Component's other
    // homes and none of the register `goal`, and the tree it leaves passes.
    assert!(scratch
        .path("p/crates/check/docs/design/README.md")
        .is_file());
    assert!(!scratch.path("p/crates/check/docs/goals.md").exists());
    // Nor any assumptions home: the root's is the only one.
    assert!(!scratch.path("p/crates/check/docs/assumptions.md").exists());
    assert!(!scratch.path("p/crates/check/docs/assumptions").exists());
    assert!(scratch.path("p/docs/assumptions.md").is_file());
    assert!(!scratch.path("p/docs/assumptions").exists());
    assert_eq!(klarch(&scratch.path("p"), &["check"]).2, 0);

    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "q", "--component", "svc", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    let manifest = std::fs::read_to_string(scratch.path("q/knowledge-architect.toml")).unwrap();
    assert_eq!(manifest.matches("\"svc\"").count(), 1, "{manifest}");
    assert!(scratch.path("q/svc/README.md").is_file());
    for project in ["p", "q"] {
        let root = scratch.path(project);
        assert!(root.join("AGENTS.md").is_file());
        assert!(!root.join(".claude/knowledge-architect").exists());
        assert!(!root.join("CLAUDE.md").exists());
    }
    for component in ["p/crates/check", "q/svc"] {
        assert!(!scratch.path(component).join("CLAUDE.md").exists());
        assert!(!scratch.path(component).join("AGENTS.md").exists());
    }
}

/// The claims: over a tree phases 1 to 3 find incomplete, `new-component` refuses, exit 2,
/// writing nothing; a DIR named like the project refuses with the manifest's complaint, writing
/// nothing. An `index.md` already in the new Component refuses nothing, since no listing is
/// generated there: it is kept byte for byte, and the check names the migration that retires it.
#[test]
fn new_component_refuses_before_any_write() {
    let scratch = Scratch::new("nc-refuse");
    assert_eq!(klarch(scratch.dir(), &["init", "p"]).2, 0);
    let manifest = scratch.path("p/knowledge-architect.toml");
    let before = std::fs::read_to_string(&manifest).unwrap();

    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "p", "--description", "Service"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("names 2 anchors"), "{err}");
    assert_eq!(std::fs::read_to_string(&manifest).unwrap(), before);
    assert!(!scratch.path("p/p").exists());

    std::fs::remove_file(scratch.path("p/docs/design/README.md")).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "svc", "--description", "Service"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("incomplete"), "{err}");
    assert_eq!(std::fs::read_to_string(&manifest).unwrap(), before);
    assert!(!scratch.path("p/svc").exists());

    scratch.write("p/docs/design/README.md", "# Design\n\nHow p is built.\n");
    scratch.write("p/own/docs/open-issues/index.md", "# Our own table\n");
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "own", "--description", "Service"],
    );
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("migration registers"), "{out}{err}");
    assert_ne!(std::fs::read_to_string(&manifest).unwrap(), before);
    assert_eq!(
        std::fs::read_to_string(scratch.path("p/own/docs/open-issues/index.md")).unwrap(),
        "# Our own table\n"
    );
}

/// `init` then `check` passes, the manifest declares the command and
/// the maintenance crate, and the files carry this version and the project's checkout variable.
#[test]
fn init_rust_then_check_passes() {
    let scratch = Scratch::new("ac3-rust");
    let (out, err, code) = klarch_env(
        scratch.dir(),
        &["init", "my-proj"],
        &[
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", "init.defaultBranch"),
            ("GIT_CONFIG_VALUE_0", "trunk"),
        ],
    );
    assert_eq!(code, 0, "{out}{err}");
    let repo = scratch.path("my-proj");
    let head = Command::new("git")
        .args(["symbolic-ref", "HEAD"])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&head.stdout).trim(),
        "refs/heads/main"
    );
    git(&repo, &["diff", "--cached", "--exit-code"]);
    let commits = Command::new("git")
        .args(["rev-list", "--all"])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert!(commits.status.success() && commits.stdout.is_empty());
    assert_eq!(klarch(&repo, &["check"]).2, 0);
    let read = |rel: &str| std::fs::read_to_string(scratch.path("my-proj").join(rel)).unwrap();
    let manifest: toml::Table = toml::from_str(&read("knowledge-architect.toml")).unwrap();
    assert_eq!(
        manifest["project"]["command"].as_str(),
        Some("cargo klarch")
    );
    assert_eq!(
        manifest["project"]["components"].as_array().unwrap().len(),
        1
    );
    assert!(read("xtask/Cargo.toml").contains(&format!(
        "knowledge-architect = \"={}\"",
        knowledge_architect::CHECKER_VERSION
    )));
    assert!(read(".cargo/config.toml").contains("\nMY_PROJ_CHECKOUT = {"));
    assert!(read("xtask/src/main.rs").contains("option_env!(\"MY_PROJ_CHECKOUT\")"));
    // The maintenance crate is a Component, and the root alone carries the assumptions home.
    assert!(read("docs/assumptions.md").contains("No assumptions declared."));
    assert!(!scratch.path("my-proj/xtask/docs/assumptions.md").exists());
    assert_eq!(
        read(".gitignore"),
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
}

/// An existing `.gitignore` keeps every line and gains just the missing rules for the
/// worktrees, `/target` and the local instruction file. A PATH holding a `Cargo.toml`
/// refuses the Rust scaffold with exit 2, writing nothing.
#[test]
fn rust_keeps_the_gitignore_and_refuses_an_existing_cargo_toml() {
    let scratch = Scratch::new("rust-ignore");
    scratch.write("a/.gitignore", "mine");
    let (out, err, code) = klarch(scratch.dir(), &["init", "a", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("a/.gitignore")).unwrap(),
        "mine\n\n# Added by klarch\n/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
    // Not `wrote`, which names files that a failed run asks to remove.
    assert!(out.lines().any(|l| l == "extended .gitignore"), "{out}");

    scratch.write(
        "b/.gitignore",
        "target/\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n",
    );
    let (out, err, code) = klarch(scratch.dir(), &["init", "b", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("b/.gitignore")).unwrap(),
        "target/\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );

    scratch.write("d/.gitignore", "target/\n");
    let (out, err, code) = klarch(scratch.dir(), &["init", "d", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("d/.gitignore")).unwrap(),
        "target/\n\n# Added by klarch\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );

    scratch.write("c/Cargo.toml", "[package]\nname = \"c\"\n");
    let before = listing(&scratch.path("c"));
    let (out, err, code) = klarch(scratch.dir(), &["init", "c", "--vcs", "git"]);
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(listing(&scratch.path("c")), before);
    assert!(err.contains("--docs-only"), "{err}");
    let root = scratch.path("c");
    git(&root, &["init", "-q", "-b", "trunk"]);
    let (out, err, code) = klarch(&root, &["init", "--docs-only"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(root.join("AGENTS.md").exists());
    assert!(!root.join("xtask").exists() && !root.join(".cargo").exists());
    assert_eq!(
        std::fs::read_to_string(root.join("Cargo.toml")).unwrap(),
        "[package]\nname = \"c\"\n"
    );
    let branch = Command::new("git")
        .args(["symbolic-ref", "--short", "HEAD"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&branch.stdout).trim(), "trunk");
}

/// The rule `/target` that every new project gets would hide a Component there from the check.
/// A name that only begins with `target` is accepted.
#[test]
fn init_refuses_a_component_its_ignore_rule_would_ignore() {
    let scratch = Scratch::new("init-target");
    for scaffold in [&["init", "p"][..], &["init", "p", "--docs-only"]] {
        for dir in ["target", "target/sub"] {
            let args = [scaffold, &["--component", dir, "Service"]].concat();
            let (out, err, code) = klarch(scratch.dir(), &args);
            assert_eq!(code, 2, "{out}{err}");
            assert!(err.contains("lies at or under `target`"), "{err}");
            assert!(!scratch.path("p").exists(), "nothing is written for {dir}");
        }
    }
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "p", "--component", "targets", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
}

/// Git's listing is what the check reads and what a commit holds. An ignored manifest once passed
/// here and was missing from every clone. Each case stops before the first write, except where
/// `init` creates the repository, which then holds nothing yet.
#[test]
fn nothing_is_written_where_git_ignores_it() {
    let scratch = Scratch::new("ignored");
    for (rule, dir) in [
        ("knowledge-architect.toml", "manifest"),
        ("docs/", "docs"),
        (".cargo/", "cargo"),
        ("principles.md", "copy"),
        ("Cargo.lock", "lock"),
    ] {
        scratch.write(&format!("{dir}/.gitignore"), &format!("{rule}\n"));
        let root = scratch.path(dir);
        git(&root, &["init", "-q"]);
        let before = listing(&root);
        let (out, err, code) = klarch(&root, &["init"]);
        assert_eq!(code, 2, "{rule}: {out}{err}");
        assert!(err.contains(rule.trim_end_matches('/')), "{rule}: {err}");
        assert_eq!(listing(&root), before, "{rule}");
    }

    scratch.write("own/.gitignore", "svc/\n");
    let args = [
        "init",
        "own",
        "--vcs",
        "git",
        "--component",
        "svc",
        "Service",
    ];
    let (out, err, code) = klarch(scratch.dir(), &args);
    assert_eq!(code, 1, "{out}{err}");
    assert!(err.contains("git ignores svc/"), "{err}");
    assert_eq!(listing(&scratch.path("own")), [PathBuf::from(".gitignore")]);
    // The repository it leaves is no obstacle to the next run.
    scratch.write("own/.gitignore", "");
    assert_eq!(klarch(scratch.dir(), &args).2, 0);

    let own = scratch.path("own");
    scratch.write("own/.gitignore", "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\nbuild/\nlib/docs/\n");
    let before = snapshot(&own);
    for dir in ["build", "lib"] {
        let (out, err, code) = klarch(&own, &["new-component", dir, "--description", "Service"]);
        assert_eq!(code, 2, "{dir}: {out}{err}");
        assert!(err.contains(&format!("git ignores {dir}")), "{err}");
        assert_eq!(snapshot(&own), before);
    }
}

/// Our own agents often try `init` inside an ignored directory. The refusal has to name the way
/// that works there.
#[test]
fn an_ignored_place_can_have_a_repository_of_its_own() {
    let scratch = Scratch::new("ignored-place");
    git(scratch.dir(), &["init", "-q"]);
    scratch.write(".gitignore", "trials/\n");
    let (out, err, code) = klarch(scratch.dir(), &["init", "trials/p"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("`--vcs git`"), "{err}");
    let (out, err, code) = klarch(scratch.dir(), &["init", "trials/p", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(scratch.path("trials/p/.git").is_dir());
}

/// Claude Code reads no AGENTS.md beside or below a CLAUDE.md, per
/// `grounding@harnesses@agents-file-hidden`, and nothing else in the run would show it.
#[test]
fn init_says_when_another_file_hides_its_instructions() {
    let scratch = Scratch::new("hidden");
    let said = |rel: &str| {
        let (out, err, code) = klarch(scratch.dir(), &["init", "--docs-only", rel, "--vcs", "git"]);
        assert_eq!(code, 0, "{rel}: {out}{err}");
        out.lines()
            .find(|line| line.starts_with("note: "))
            .map(str::to_string)
    };
    assert_eq!(said("none"), None);
    scratch.write("own/CLAUDE.md", "# Mine\n");
    assert!(said("own").unwrap().contains("reads CLAUDE.md instead"));
    scratch.write("local/CLAUDE.local.md", "Mine\n");
    assert!(said("local").unwrap().contains("reads CLAUDE.local.md"));
    scratch.write("imports/CLAUDE.md", "@AGENTS.md\n");
    assert_eq!(said("imports"), None);
    scratch.write("mentions/CLAUDE.md", "Do not import `@AGENTS.md`.\n");
    assert!(said("mentions").is_some());
    scratch.write("inner/.claude/CLAUDE.md", "# Mine\n");
    assert!(said("inner").unwrap().contains("`@../AGENTS.md`"));
    scratch.write("above/CLAUDE.md", "# Theirs\n");
    let note = said("above/p").unwrap();
    assert!(note.contains("Other projects may use that file"), "{note}");
}

/// A Component inside the pool would disappear from the walk. Both creation paths
/// refuse it before writing. A sibling with a longer name remains available.
/// Mutations caught by replacing the pool prefix test with `false` and
/// by making the private directory comparisons case sensitive.
#[test]
fn the_ignored_pool_cannot_hold_a_component() {
    let scratch = Scratch::new("ignored-pool");
    for dir in [
        ".knowledge-architect/worktrees",
        ".knowledge-architect/worktrees/service",
        ".KNOWLEDGE-ARCHITECT/Worktrees/service",
    ] {
        let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--component", dir, "Service"]);
        assert_eq!(code, 2, "{out}{err}");
        assert!(
            err.contains("lies at or under `.knowledge-architect/worktrees`"),
            "{err}"
        );
        assert!(!scratch.path("p").exists());
    }
    let (out, err, code) = klarch(
        scratch.dir(),
        &[
            "init",
            "p",
            "--component",
            ".knowledge-architect/worktrees-other",
            "Service",
        ],
    );
    assert_eq!(code, 0, "{out}{err}");
    let manifest = scratch.path("p/knowledge-architect.toml");
    let before = std::fs::read(&manifest).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &[
            "new-component",
            ".knowledge-architect/worktrees/service",
            "--description",
            "Service",
        ],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("lies at or under `.knowledge-architect/worktrees`"),
        "{err}"
    );
    for path in [".GiT/service", ".knowledge-architect/LOCAL.md/service"] {
        let (out, err, code) = klarch(
            &scratch.path("p"),
            &["new-component", path, "--description", "Service"],
        );
        assert_eq!(code, 2, "{out}{err}");
    }
    assert_eq!(std::fs::read(manifest).unwrap(), before);
    assert!(!scratch.path("p/.knowledge-architect/worktrees").exists());
}

/// Stdout, stderr and the exit code of one run in `dir` with environment variables set.
fn klarch_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> (String, String, i32) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_klarch"));
    command
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null());
    for (key, value) in env {
        command.env(key, value);
    }
    let out = command.output().expect("the binary runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// The claims of the git rule's edges: a new PATH under a worktree gets no repository; `--vcs git`
/// over an existing directory inside a worktree creates one at PATH; over a repository's root it
/// creates none and says nothing of one; a git failure other than "not a git repository", here a
/// repository git refuses as another user's, refuses the run instead of reading as outside every
/// repository; a variable that points git at another repository's files refuses the run.
#[test]
fn the_git_rule_holds_at_its_edges() {
    let scratch = Scratch::new("git-edges");
    let repo = |rel: &str| scratch.path(rel).join(".git").exists();
    std::fs::create_dir_all(scratch.path("host")).unwrap();
    git(&scratch.path("host"), &["init", "-q"]);

    assert_eq!(klarch(&scratch.path("host"), &["init", "new/deep"]).2, 0);
    assert!(
        !repo("host/new/deep"),
        "a new PATH under a worktree gets no repository"
    );

    scratch.write("host/existing/notes.txt", "mine");
    let (out, err, code) = klarch(&scratch.path("host"), &["init", "existing", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        repo("host/existing"),
        "--vcs git creates one at an existing PATH"
    );

    std::fs::create_dir_all(scratch.path("root")).unwrap();
    git(&scratch.path("root"), &["init", "-q"]);
    let (out, err, code) = klarch(scratch.dir(), &["init", "root", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains("created  a git repository"), "{out}");

    // A machine whose configuration sets `safe.directory = *` makes git trust every repository, so
    // the refusal is reached only with the machine's configuration kept out,
    // per `design@knowledge-architect@tests-apart-from-the-callers-git`.
    scratch.write("empty.gitconfig", "");
    let empty_config = scratch.path("empty.gitconfig");
    let (out, err, code) = klarch_env(
        &scratch.path("host"),
        &["init", "owned"],
        &[
            ("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_CONFIG_GLOBAL", empty_config.to_str().unwrap()),
        ],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("host/owned").exists());

    // An index named by the caller is refused; a variable selecting another repository is
    // removed, so `init` creates the new directory's own repository and leaves host's alone.
    let (out, err, code) = klarch_env(
        scratch.dir(),
        &["init", "indexed"],
        &[(
            "GIT_INDEX_FILE",
            scratch.path("host/.git/index").to_str().unwrap(),
        )],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("indexed").exists());
    for (variable, value) in [
        ("GIT_DIR", "host/.git"),
        ("GIT_WORK_TREE", "host"),
        ("GIT_COMMON_DIR", "host/.git"),
        ("GIT_OBJECT_DIRECTORY", "host/.git/objects"),
    ] {
        let dir = format!("hooked-{}", variable.to_lowercase().replace('_', "-"));
        let (out, err, code) = klarch_env(
            scratch.dir(),
            &["init", &dir],
            &[(variable, scratch.path(value).to_str().unwrap())],
        );
        assert_eq!(code, 0, "{variable}: {out}{err}");
        assert!(
            repo(&dir),
            "{variable}: the new directory gets its own repository"
        );
    }
}

/// The claims of the Rust scaffold against what exists: a Cargo.toml above PATH refuses it, as one at
/// PATH does; an existing file of the four it writes refuses it, a symlink included; a
/// `.gitignore` that is a symlink or a directory refuses it; each refusal writes nothing.
#[test]
fn rust_refuses_what_it_would_overwrite_or_nest_in() {
    let scratch = Scratch::new("rust-refuse");
    git(scratch.dir(), &["init", "-q"]);
    let refused = |rel: &str| {
        let before = listing(scratch.dir());
        let (out, err, code) = klarch(scratch.dir(), &["init", rel]);
        assert_eq!(code, 2, "{rel}: {out}{err}");
        assert_eq!(
            listing(scratch.dir()),
            before,
            "{rel}: a refused run writes nothing"
        );
    };
    scratch.write("ws/Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    refused("ws/crates/kp");
    scratch.write("cc/.cargo/config.toml", "[build]\njobs = 1\n");
    refused("cc");
    // Cargo prefers the older name, and `cargo klarch` would not exist.
    scratch.write("old/.cargo/config", "[build]\njobs = 1\n");
    refused("old");
    scratch.write("xf/xtask", "a file where the crate's directory is due");
    refused("xf");
    scratch.write("elsewhere.txt", "not this project's");
    std::fs::create_dir_all(scratch.path("sl")).unwrap();
    link_file(scratch.path("elsewhere.txt"), scratch.path("sl/.gitignore"));
    refused("sl");
    std::fs::create_dir_all(scratch.path("dg/.gitignore")).unwrap();
    refused("dg");
    assert_eq!(
        std::fs::read_to_string(scratch.path("elsewhere.txt")).unwrap(),
        "not this project's"
    );
}

/// A clone of one feature branch has no `main` of its own. Compared with the feature branch itself, the gates would
/// pass whatever it lacks.
#[test]
fn the_base_of_a_clone_of_one_branch_is_the_usual_one_on_its_remote() {
    let scratch = Scratch::new("base-clone");
    scratch.write("origin/notes.txt", "mine\n");
    let origin = scratch.path("origin");
    git(&origin, &["init", "-q", "-b", "main"]);
    let base = |clone: &str| {
        let (out, err, code) = klarch(scratch.dir(), &["init", clone, "--docs-only"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.contains("is meant"), "{out}");
        let manifest = scratch.path(&format!("{clone}/knowledge-architect.toml"));
        let manifest = std::fs::read_to_string(manifest).unwrap();
        let line = manifest.lines().find(|l| l.starts_with("base = "));
        line.expect("a base").to_string()
    };
    git(&origin, &["add", "-A"]);
    let commit = "-c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qm all";
    git(&origin, &commit.split(' ').collect::<Vec<_>>());
    git(&origin, &["branch", "feature/x"]);
    git(
        scratch.dir(),
        &["clone", "-q", "-b", "feature/x", "origin", "clone"],
    );
    assert_eq!(base("clone"), "base = \"origin/main\"");
    // A repository can have a `main` and bring its work together elsewhere.
    git(&origin, &["switch", "-qc", "develop"]);
    git(scratch.dir(), &["clone", "-q", "origin", "second"]);
    assert_eq!(base("second"), "base = \"develop\"");
    // Also where the clone has a `main` of its own.
    git(
        scratch.dir(),
        &["clone", "-q", "-b", "main", "origin", "third"],
    );
    assert_eq!(base("third"), "base = \"origin/develop\"");
    // A clone need not record the default branch of its remote.
    git(
        scratch.dir(),
        &["clone", "-q", "-b", "feature/x", "origin", "fourth"],
    );
    git(
        &scratch.path("fourth"),
        &["symbolic-ref", "-d", "refs/remotes/origin/HEAD"],
    );
    assert_eq!(base("fourth"), "base = \"origin/main\"");
}

/// The gates compare a branch with the one that work comes together on. `origin/main` once stood
/// there and stopped a project that had no remote, and `main` stops one that lives on `master`.
#[test]
fn the_gates_compare_with_a_branch_the_project_has() {
    let scratch = Scratch::new("base");
    for (branch, commit) in [
        (None, true),
        (Some("main"), true),
        (Some("master"), true),
        (Some("trunk"), true),
        (Some("master"), false),
    ] {
        let dir = format!("{}-{commit}", branch.unwrap_or("new"));
        let root = scratch.path(&dir);
        let identity = [
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ];
        let commit_all = || {
            git(&root, &["add", "-A"]);
            git(&root, &[&identity[..], &["commit", "-qm", "all"]].concat());
        };
        if let Some(branch) = branch {
            scratch.write(&format!("{dir}/notes.txt"), "mine\n");
            git(&root, &["init", "-q", "-b", branch]);
            if commit {
                commit_all();
                // Work on a side branch still comes together on the usual one.
                if branch != "trunk" {
                    git(&root, &["switch", "-qc", "adopt"]);
                }
            }
        }
        let (out, err, code) = klarch(scratch.dir(), &["init", &dir]);
        assert_eq!(code, 0, "{dir}: {out}{err}");
        commit_all();
        let manifest = std::fs::read_to_string(root.join("knowledge-architect.toml")).unwrap();
        let base = manifest
            .split_once("\nbase = \"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .expect("the manifest declares a base")
            .0;
        assert_eq!(base, branch.unwrap_or("main"), "{dir}");
        git(&root, &["rev-parse", "--verify", "-q", base]);
        assert_eq!(out.contains("is meant"), base != "main", "{dir}: {out}");
        // The handbook prints commands with it.
        let page = root.join(".knowledge-architect/handbook/methods/contribute.md");
        let page = std::fs::read_to_string(page).unwrap();
        assert!(
            page.contains(&format!("--is-ancestor {base} HEAD")),
            "{dir}"
        );
    }
}

/// Every project carries the two anchored rules even under broader
/// ancestor rules and a clone's excludes.
/// Mutation caught by accepting ancestor coverage alone.
#[test]
fn an_absent_gitignore_follows_the_repository_s_gitignore_files() {
    let scratch = Scratch::new("absent-ignore");
    let host = scratch.path("host");
    std::fs::create_dir_all(&host).unwrap();
    git(&host, &["init", "-q"]);
    scratch.write("host/.gitignore", "local.md\nstate/\nworktrees/\n");
    let (out, err, code) = klarch(&host, &["init", "--docs-only", "covered"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == "wrote    .gitignore"), "{out}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("host/covered/.gitignore")).unwrap(),
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
    assert_eq!(
        std::fs::read_to_string(host.join(".gitignore")).unwrap(),
        "local.md\nstate/\nworktrees/\n"
    );

    let other = scratch.path("other");
    std::fs::create_dir_all(&other).unwrap();
    git(&other, &["init", "-q"]);
    std::fs::write(other.join(".git/info/exclude"), "local.md\nstate/\n").unwrap();
    let (out, err, code) = klarch(&other, &["init", "--docs-only", "excluded"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == "wrote    .gitignore"), "{out}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("other/excluded/.gitignore")).unwrap(),
        "/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
}

/// The claims of the `.gitignore` rule: inside a repository, git decides whether `/target` is
/// ignored, so each usual spelling is kept and a negated or indented one is not taken for it;
/// outside every repository, a line holding one of the four spellings is; an empty file gains
/// the rule. Inside an existing worktree git decides too. Each file gains the missing
/// local information, state and worktree rules. The worktree line must be exact and, inside git,
/// effective even after a negation.
/// Mutation caught by returning `Ok(true)` for anchored coverage.
#[test]
fn the_gitignore_rule_follows_what_git_ignores() {
    let scratch = Scratch::new("ignore");
    let after = |rel: &str, given: &str, vcs: &str| -> String {
        scratch.write(&format!("{rel}/.gitignore"), given);
        let (out, err, code) = klarch(scratch.dir(), &["init", rel, "--vcs", vcs]);
        assert_eq!(code, 0, "{rel}: {out}{err}");
        std::fs::read_to_string(scratch.path(rel).join(".gitignore")).unwrap()
    };
    for (i, spelling) in ["/target", "/target/", "target", "target/"]
        .iter()
        .enumerate()
    {
        let given = format!("{spelling}\n");
        let local = format!(
            "{given}\n# Added by klarch\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
        );
        assert_eq!(after(&format!("kept{i}"), &given, "git"), local);
        assert_eq!(after(&format!("bare{i}"), &given, "none"), local);
    }
    let appended =
        "\n# Added by klarch\n/target\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n";
    assert_eq!(
        after("negated", "target/\n!target/\n", "git"),
        format!("target/\n!target/\n{appended}")
    );
    assert_eq!(
        after("indented", "  target\n", "git"),
        format!("  target\n{appended}")
    );
    assert_eq!(after("empty", "", "git"), appended);

    let anchored = "/.knowledge-architect/worktrees/\n";
    let present = format!("/target\n/.knowledge-architect/local.md\n{anchored}");
    let negated = format!("{present}!{anchored}");
    assert_eq!(
        after("pool-negated", &negated, "git"),
        format!("{negated}\n# Added by klarch\n{anchored}")
    );
    assert_eq!(after("pool-present", &present, "none"), present);
    let loose = "/target\n/.knowledge-architect/local.md\n.knowledge-architect/worktrees/\n";
    for vcs in ["git", "none"] {
        assert_eq!(
            after(&format!("pool-loose-{vcs}"), loose, vcs),
            format!("{loose}\n# Added by klarch\n{anchored}")
        );
    }

    // Inside an existing worktree, where no repository is created, git decides as well.
    std::fs::create_dir_all(scratch.path("host")).unwrap();
    git(&scratch.path("host"), &["init", "-q"]);
    scratch.write("host/inner/.gitignore", "/target*\n");
    let (out, err, code) = klarch(&scratch.path("host"), &["init", "--docs-only", "inner"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(scratch.path("host/inner/.gitignore")).unwrap(),
        "/target*\n\n# Added by klarch\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n"
    );
}

/// A directory where the managed entry belongs refuses the run before
/// its first write; a failure only the write itself meets, here a read-only `docs/`, comes after
/// other files are written, and makes the run exit 1, never 2.
#[test]
fn a_failure_after_the_first_write_exits_one() {
    let scratch = Scratch::new("late-failure");
    git(scratch.dir(), &["init", "-q"]);
    std::fs::create_dir_all(scratch.path("a/AGENTS.md")).unwrap();
    let (out, err, code) = klarch(scratch.dir(), &["init", "a"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("a/knowledge-architect.toml").exists());

    // Windows has no Unix mode bits, so the cases that take the write bit from a directory are for
    // the systems that have them, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The cases below make a write fail with a read-only directory: of the failures `init`'s
        // refusals before the first write cannot see, the one a test can build. A process that writes
        // into a read-only directory anyway, as one running as root does, cannot build them, so they
        // are skipped there. The skip line shows only under `--nocapture`, since the harness captures
        // a passing test's output: under root, a pass says nothing of cases b and d.
        std::fs::create_dir_all(scratch.path("probe")).unwrap();
        std::fs::set_permissions(
            scratch.path("probe"),
            std::fs::Permissions::from_mode(0o555),
        )
        .unwrap();
        let writes_through = std::fs::write(scratch.path("probe/file"), "").is_ok();
        std::fs::set_permissions(
            scratch.path("probe"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        if writes_through {
            #[expect(
                clippy::print_stderr,
                reason = "a test skipped for want of a read-only directory says so on stderr, \
                          where `cargo test` shows it; no command's exit code is at stake in a test"
            )]
            {
                eprintln!(
                    "skipped: this process writes into a read-only directory, as root does, so a write \
                     failure after the first write cannot be built"
                );
            }
            return;
        }

        std::fs::create_dir_all(scratch.path("b/docs")).unwrap();
        let own = scratch.path("b/AGENTS.md");
        std::fs::write(&own, "# Mine\n").unwrap();
        std::fs::set_permissions(
            scratch.path("b/docs"),
            std::fs::Permissions::from_mode(0o555),
        )
        .unwrap();
        let (out, err, code) = klarch(scratch.dir(), &["init", "b"]);
        std::fs::set_permissions(
            scratch.path("b/docs"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert_eq!(code, 1, "{out}{err}");
        // With a manifest the directory would be a project, and one that lacks files can still
        // pass the check.
        assert!(!scratch.path("b/knowledge-architect.toml").exists());
        assert!(err.contains("docs/goals.md"), "{err}");
        // Following the advice loses nothing of the project's own and lets the next run succeed.
        assert!(err.contains("remove the files listed above"), "{err}");
        for line in out.lines() {
            if let Some(file) = line.strip_prefix("wrote    ") {
                std::fs::remove_file(scratch.path("b").join(file)).unwrap();
            }
        }
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "# Mine\n");
        let (out, err, code) = klarch(scratch.dir(), &["init", "b"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(std::fs::read_to_string(&own).unwrap().contains("# Mine"));
        // The one file that is replaced comes after the manifest, so no advice covers it.
        let at = |file: &str| out.find(&format!("wrote    {file}\n")).expect("listed");
        assert!(at("knowledge-architect.toml") < at("AGENTS.md"), "{out}");

        // `new-component` writes the manifest, then fails on a read-only Component directory.
        assert_eq!(klarch(scratch.dir(), &["init", "d"]).2, 0);
        std::fs::create_dir_all(scratch.path("d/svc")).unwrap();
        std::fs::set_permissions(
            scratch.path("d/svc"),
            std::fs::Permissions::from_mode(0o555),
        )
        .unwrap();
        let (out, err, code) = klarch(
            &scratch.path("d"),
            &["new-component", "svc", "--description", "Service"],
        );
        std::fs::set_permissions(
            scratch.path("d/svc"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert_eq!(code, 1, "{out}{err}");
    }
}

/// The claims of the destination check, each a refusal before the first write, exit 2: a
/// dangling symlink at the manifest's path; a FIFO at a destination; a file where a directory is
/// due; a `--component` that overlaps a file the run writes; a Component in a `.git` directory; a
/// git that cannot run; a symlink where the Rust scaffold writes; a PATH that is a file, lies under one, is
/// a dangling symlink or lies in `.git`; a PATH or a Component git ignores. And: a home kept in its
/// other shape is named as it stands; an `index.md` where a register listing used to be generated
/// refuses nothing, and is kept byte for byte.
/// Mutation caught by planning the introduction from empty text.
#[test]
fn init_refuses_every_destination_it_cannot_write_safely() {
    let scratch = Scratch::new("destinations");
    git(scratch.dir(), &["init", "-q"]);
    let refused = |args: &[&str], dir: &str| {
        let before = listing(scratch.dir());
        let (out, err, code) = klarch(scratch.dir(), args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert_eq!(listing(scratch.dir()), before, "{args:?}: nothing written");
        let _ = dir;
    };
    std::fs::create_dir_all(scratch.path("a1")).unwrap();
    link_file(
        scratch.path("outside.toml"),
        scratch.path("a1/knowledge-architect.toml"),
    );
    refused(&["init", "a1"], "a1");
    assert!(!scratch.path("outside.toml").exists());

    // Windows has no named pipe in a directory, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    {
        std::fs::create_dir_all(scratch.path("a8")).unwrap();
        assert!(Command::new("mkfifo")
            .arg(scratch.path("a8/README.md"))
            .status()
            .unwrap()
            .success());
        refused(&["init", "a8"], "a8");
    }

    scratch.write("fd/docs", "a file where a directory is due");
    refused(&["init", "fd"], "fd");

    refused(&["init", "ov", "--component", "README.md", "Service"], "ov");
    refused(&["init", "g1", "--component", ".git/c", "Service"], "g1");
    scratch.write("syntax/AGENTS.md", "%% project notes");
    refused(&["init", "syntax"], "syntax");
    assert_eq!(
        std::fs::read_to_string(scratch.path("syntax/AGENTS.md")).unwrap(),
        "%% project notes"
    );
    std::fs::create_dir_all(scratch.path("entry-link")).unwrap();
    link_file(
        scratch.path("outside.md"),
        scratch.path("entry-link/AGENTS.md"),
    );
    refused(&["init", "entry-link"], "entry-link");
    assert!(!scratch.path("outside.md").exists());

    let nogit = scratch.path("no-git-bin");
    std::fs::create_dir_all(&nogit).unwrap();
    let (out, err, code) = klarch_env(
        scratch.dir(),
        &["init", "ng", "--vcs", "none"],
        &[("PATH", nogit.to_str().unwrap())],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("ng").exists());

    for (dir, index) in [
        ("a6", "a6/docs/open-issues/index.md"),
        ("a7", "a7/docs/work/index.md"),
    ] {
        scratch.write(index, "# Our own table\n");
        let (out, err, code) = klarch(scratch.dir(), &["init", dir]);
        assert_eq!(code, 1, "{dir}: {out}{err}");
        assert!(out.contains("migration registers"), "{dir}: {out}{err}");
        assert_eq!(
            std::fs::read_to_string(scratch.path(index)).unwrap(),
            "# Our own table\n"
        );
    }

    std::fs::create_dir_all(scratch.path("a9")).unwrap();
    link_dir(scratch.path("elsewhere"), scratch.path("a9/.cargo"));
    refused(&["init", "a9"], "a9");
    assert!(!scratch.path("elsewhere").exists());

    scratch.write("plain", "a file at PATH");
    refused(&["init", "plain"], "plain");
    refused(&["init", "plain/p"], "plain/p");
    link_dir(scratch.path("nowhere"), scratch.path("dangling"));
    refused(&["init", "dangling"], "dangling");
    refused(&["init", ".git/proj"], ".git/proj");

    scratch.write(".gitignore", "ign/\nbuild/\n");
    refused(&["init", "ign/p"], "ign/p");
    refused(&["init", "cb", "--component", "build", "Service"], "cb");

    scratch.write("ks/docs/design/README.md", "# Our design\n");
    let (out, err, code) = klarch(scratch.dir(), &["init", "ks"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("kept     docs/design/README.md"), "{out}");
    assert!(!scratch.path("ks/docs/design.md").exists());
}

/// The claim: `init` runs the build-origin refusal over PATH, so a directory holding a copy of
/// this tool's crate, at the trailing path it was compiled at, refuses it.
#[test]
fn init_refuses_a_foreign_build_over_path() {
    let scratch = Scratch::new("foreign");
    git(scratch.dir(), &["init", "-q"]);
    scratch.write(
        "copy/crates/cli/Cargo.toml",
        "[package]\nname = \"knowledge-architect\"\n",
    );
    let (out, err, code) = klarch(scratch.dir(), &["init", "copy", "--name", "copy"]);
    assert_eq!(code, 2, "{out}{err}");
    // The refusal names what to clean, every package the binary links.
    assert!(err.contains("-p knowledge-architect-check"), "{err}");
    assert!(!scratch.path("copy/knowledge-architect.toml").exists());
}

/// The claims of `new-component`'s edge: a destination it cannot write refuses it with the
/// manifest untouched; a manifest written with CRLF line breaks keeps them, and one with a
/// byte-order mark or mixed line endings keeps every byte outside the array.
#[test]
fn new_component_keeps_the_manifest_whole() {
    let scratch = Scratch::new("nc-whole");
    assert_eq!(klarch(scratch.dir(), &["init", "--docs-only", "p"]).2, 0);
    let manifest = scratch.path("p/knowledge-architect.toml");
    let before = std::fs::read_to_string(&manifest).unwrap();
    std::fs::create_dir_all(scratch.path("p/svc/README.md")).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "svc", "--description", "Service"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(std::fs::read_to_string(&manifest).unwrap(), before);

    std::fs::write(&manifest, before.replace('\n', "\r\n")).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "lib", "--description", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    let after = std::fs::read_to_string(&manifest).unwrap();
    assert_eq!(
        after.matches('\n').count(),
        after.matches("\r\n").count(),
        "{after:?}"
    );

    // Every byte outside the array is kept: a byte-order mark, and line endings that mix; the
    // array's own `\n` line breaks stay `\n`.
    let mixed = format!("\u{feff}{}", before.replacen('\n', "\r\n", 1)).replace(
        "components = []",
        "components = [\n    { path = \"lib\", description = \"Service\" },\n]",
    );
    std::fs::write(&manifest, &mixed).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "app", "--description", "Service"],
    );
    assert!(code < 2, "{out}{err}");
    assert!(out.contains("wrote    app/README.md"), "{out}");
    assert_eq!(
        std::fs::read_to_string(&manifest).unwrap(),
        mixed.replace("    { path = \"lib\", description = \"Service\" },\n]", "    { path = \"lib\", description = \"Service\" },\n    { path = \"app\", description = \"Service\" },\n]")
    );
}

/// The claim: a stdout that cannot be written ends `init` with 2, as every command, only once
/// everything is written, the generated files included, so `check` passes; and `new-component` the
/// same. Linux alone has the device /dev/full, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_closed_stdout_leaves_a_complete_project() {
    let scratch = Scratch::new("full");
    let full = || {
        std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap()
    };
    let status = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .args(["init", "p"])
        .current_dir(scratch.dir())
        .stdin(std::process::Stdio::null())
        .stdout(full())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
    let (out, err, code) = klarch(&scratch.path("p"), &["check"]);
    assert_eq!(code, 0, "{out}{err}");

    git(&scratch.path("p"), &["add", "-A"]);
    git(
        &scratch.path("p"),
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "p",
        ],
    );
    let status = Command::new(env!("CARGO_BIN_EXE_klarch"))
        .args(["new-component", "svc", "--description", "Service"])
        .current_dir(scratch.path("p"))
        .stdin(std::process::Stdio::null())
        .stdout(full())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
    let (out, err, code) = klarch(&scratch.path("p"), &["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// A Component may occupy a harness directory. The managed root file
/// still conflicts with a Component at the same path.
/// Mutation caught by omitting the entry from destination checks.
#[test]
fn a_component_cannot_overlap_the_root_entry() {
    let scratch = Scratch::new("over-entry");
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "p", "--component", "AGENTS.md", "Service"],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("p").exists());
    // The next generation would delete the documents of the component.
    let (out, err, code) = klarch(
        scratch.dir(),
        &[
            "init",
            "p",
            "--component",
            ".Codex/Agents/knowledge-architect/x",
            "Service",
        ],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert!(!scratch.path("p").exists());
    let component = ".claude/skills/knowledge-architect-x";
    let (out, err, code) = klarch(
        scratch.dir(),
        &["init", "p", "--component", component, "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(scratch
        .path("p")
        .join(component)
        .join("README.md")
        .is_file());
}

/// The claim: `init` lists the repository it creates and a `.gitignore` it keeps, and notes a
/// project above PATH that walks the new one. Mutations checked in `init` of
/// `path@cli@src/create/command.rs`: the line `created  a git repository` not logged, the note of
/// the enclosing project not printed; in `write_ignore_rules`, the line `kept     .gitignore` not
/// logged; each caught.
#[test]
fn init_lists_the_repository_the_kept_gitignore_and_the_enclosing_project() {
    let scratch = Scratch::new("listed");
    let (out, err, code) = klarch(scratch.dir(), &["init", "outer"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("created  a git repository")),
        "{out}"
    );
    assert!(!out.contains("walks this one too"), "{out}");

    let (out, err, code) = klarch(&scratch.path("outer"), &["init", "--docs-only", "inner"]);
    assert_eq!(code, 0, "{out}{err}");
    // The run prints its working directory as the system gives it, with no symbolic link in it, as the
    // temporary directory holds on macOS, so each side is made canonical.
    let named = out
        .lines()
        .find_map(|l| {
            l.strip_prefix("note: the project at ")?
                .strip_suffix(" walks this one too, unless its [walk] exclude names it")
        })
        .unwrap_or_else(|| panic!("no note: {out}"));
    assert_eq!(
        Path::new(named).canonicalize().unwrap(),
        scratch.path("outer").canonicalize().unwrap()
    );

    scratch.write(
        "r/.gitignore",
        "target/\n/.knowledge-architect/local.md\n/.knowledge-architect/worktrees/\n",
    );
    let (out, err, code) = klarch(scratch.dir(), &["init", "r", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.lines().any(|l| l == "kept     .gitignore"), "{out}");
}

/// Updating either project input leaves its other hard-linked name untouched.
/// Mutation in setup::apply_edit replacing persist with an in-place write caught.
#[test]
fn edits_do_not_follow_other_names() {
    let scratch = Scratch::new("other-names");
    scratch.write("p/.gitignore", "existing\n");
    let other = scratch.path("original");
    std::fs::hard_link(scratch.path("p/.gitignore"), &other).unwrap();
    let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--vcs", "git"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(std::fs::read_to_string(other).unwrap(), "existing\n");

    let manifest = scratch.path("p/knowledge-architect.toml");
    let before = std::fs::read(&manifest).unwrap();
    let alias = scratch.path("manifest-copy");
    std::fs::hard_link(&manifest, &alias).unwrap();
    let (out, err, code) = klarch(
        &scratch.path("p"),
        &["new-component", "engine", "--description", "Service"],
    );
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(std::fs::read(alias).unwrap(), before);
    assert_ne!(std::fs::read(manifest).unwrap(), before);
}

/// Preflight stops before creating a manifest or writing inside a nested checkout.
/// Mutation removing the ancestor directory check in refuse_unwritable caught.
#[test]
fn init_respects_nested_checkouts() {
    let scratch = Scratch::new("nested");
    let nested = scratch.path("p/docs");
    std::fs::create_dir_all(&nested).unwrap();
    git(&nested, &["init", "-q"]);
    let before = listing(scratch.dir());
    let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--vcs", "git"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("nested repository"), "{err}");
    assert_eq!(listing(scratch.dir()), before);
}

#[test]
fn nested_init_checks_the_edition_before_creating_the_destination() {
    let scratch = Scratch::new("hidden-edition");
    git(scratch.dir(), &["init", "-q"]);
    scratch.write(".gitignore", "/p/.knowledge-architect/handbook/roles/\n");
    let (out, err, code) = klarch(scratch.dir(), &["init", "p"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("roles/"), "{err}");
    assert!(!scratch.path("p").exists());
}

/// We own the directories of our agent definitions. Material already there
/// would be deleted by the next generation.
#[test]
fn init_refuses_to_take_over_an_occupied_definition_directory() {
    for dir in [
        ".claude/agents/knowledge-architect",
        ".codex/agents/knowledge-architect",
    ] {
        let scratch = Scratch::new("definitions");
        scratch.write(&format!("p/{dir}/mine.md"), "Preserve my work.\n");
        let before = listing(scratch.dir());
        let (out, err, code) = klarch(scratch.dir(), &["init", "p", "--vcs", "git"]);
        assert_eq!(code, 2, "{out}{err}");
        assert!(err.contains(dir), "{err}");
        assert_eq!(listing(scratch.dir()), before);
    }
}

#[test]
fn the_map_follows_declared_ancestors_and_changes_with_their_purpose() {
    let scratch = Scratch::new("outline");
    let (out, err, code) = klarch(
        scratch.dir(),
        &[
            "init",
            "--docs-only",
            "p",
            "--component",
            "io/adapters/json",
            "Read JSON",
            "--component",
            "other",
            "Other tools",
            "--component",
            "io",
            "Shared file formats",
        ],
    );
    assert_eq!(code, 0, "{out}{err}");
    let root = scratch.path("p");
    let page = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    let (anchors, err, code) = klarch(&root, &["anchors"]);
    assert_eq!(code, 0, "{anchors}{err}");
    for text in [&page, &anchors] {
        assert!(
            text.contains("└─ io ") && text.contains("   └─ json "),
            "{text}"
        );
        assert!(text.find("Shared file formats").unwrap() < text.find("Read JSON").unwrap());
    }
    let manifest = root.join("knowledge-architect.toml");
    let original = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(
        &manifest,
        original.replace("Shared file formats", "File exchange"),
    )
    .unwrap();
    let (out, err, code) = klarch(&root, &["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("AGENTS.md"));
    assert_eq!(klarch(&root, &["generate"]).2, 0);
    assert!(std::fs::read_to_string(root.join("AGENTS.md"))
        .unwrap()
        .contains("File exchange"));
    let old = original
        .replace(
            r#"{ path = "other", description = "Other tools" }"#,
            r#""other""#,
        )
        .replace("Shared file formats", "  ");
    std::fs::write(
        &manifest,
        format!("{old}\n[locations.notes]\npath = 'notes'\nregisters = ['issue']\n"),
    )
    .unwrap();
    let (out, err, code) = klarch(&root, &["check"]);
    assert_eq!(code, 1, "{out}{err}");
    for name in ["other", "io", "notes"] {
        assert!(
            out.contains(&format!("`{name}` needs a nonempty")),
            "{out}{err}"
        );
    }
}

#[test]
fn empty_or_multiline_purposes_never_create_a_component() {
    let scratch = Scratch::new("blank-description");
    for invalid in ["  ", "first\nsecond"] {
        assert_eq!(
            klarch(
                scratch.dir(),
                &["init", "p", "--component", "child", invalid]
            )
            .2,
            2
        );
        assert!(!scratch.path("p").exists());
    }
    assert_eq!(klarch(scratch.dir(), &["init", "p"]).2, 0);
    let path = scratch.path("p/knowledge-architect.toml");
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        klarch(
            &scratch.path("p"),
            &["new-component", "child", "--description", "  "]
        )
        .2,
        2
    );
    assert_eq!(before, std::fs::read(path).unwrap());
}

#[test]
fn an_old_trailing_project_path_cannot_be_consumed_as_a_description() {
    let scratch = Scratch::new("init-destination");
    assert_eq!(
        klarch(scratch.dir(), &["init", "--component", "svc", "proj"]).2,
        2
    );
    assert_eq!(std::fs::read_dir(scratch.dir()).unwrap().count(), 0);
}

#[test]
fn nested_subjects_share_context_but_leave_supporting_files_outside_the_scan() {
    let project = Scratch::new("subjects");
    let run = |args: &[&str], expected: i32| {
        let (out, err, status) = klarch(project.dir(), args);
        assert_eq!(status, expected, "{args:?}\n{out}\n{err}");
        format!("{out}{err}")
    };
    run(
        &[
            "init",
            ".",
            "--docs-only",
            "--name",
            "solver",
            "--component",
            "sub",
            "Subcomponent",
        ],
        0,
    );
    let manifest = "knowledge-architect.toml";
    let mut text = std::fs::read_to_string(project.path(manifest)).unwrap();
    text.push_str("\n[registers.numerics]\nscope = 'component'\nshape = 'subject'\n");
    project.write(manifest, &text);
    run(&["generate"], 0);
    run(&["check"], 0);
    project.write(
        "docs/numerics/flows/material/measurements.md",
        "raw `design@solver@missing-name`",
    );
    assert!(run(&["check"], 1).contains("docs/numerics/README.md"));
    project.write(
        "docs/numerics/README.md",
        "# Numerics\nUnits\n- `numerics-area@solver@flows`",
    );
    project.write(
        "docs/numerics/flows/README.md",
        "# Flows\nConditions\n- `numerics-area@solver@flows/time`",
    );
    let leaf = "docs/numerics/flows/time.md";
    let account = "# Time\nClock\n## Step `subject:time-step`\n### Stability\nSee `path@solver@docs/numerics/flows/material/measurements.md`";
    project.write(leaf, account);
    project.write("use.md", "See `numerics@solver@time-step`");
    run(&["check"], 0);
    let lookup = ["show", "numerics@solver@time-step"];
    let result = run(&lookup, 0);
    for expected in ["Units", "Conditions", "Clock", "Stability", "use.md:1"] {
        assert!(result.contains(expected), "{result}");
    }
    let material = run(
        &[
            "show",
            "path@solver@docs/numerics/flows/material/measurements.md",
        ],
        0,
    );
    assert!(
        material.contains("time.md:5") && !material.contains("missing-name"),
        "{material}"
    );
    project.write(
        leaf,
        &format!("{account}\nSee `numerics@solver@unknown-name`"),
    );
    assert!(run(&["check"], 1).contains("unknown-name"));
    assert!(run(&lookup, 0).contains("unknown-name"));
    project.write(leaf, &format!("{account}\n## Missing"));
    assert!(run(&lookup, 2).contains("time.md:6"));
    let overview = run(&["show", "register@*@numerics"], 0);
    assert!(
        overview.contains("time.md:6") && overview.contains("sub: sub/docs/numerics/  (0 entries)"),
        "{overview}"
    );
    run(&["show", "register@goal"], 0);
}

#[test]
fn discovery_rows_follow_the_declared_homes_even_before_the_first_subject() {
    let project = Scratch::new("discovery");
    let run = |args: &[&str], expected: i32| {
        let (out, err, status) = klarch(project.dir(), args);
        assert_eq!(status, expected, "{args:?}\n{out}\n{err}");
        format!("{out}{err}")
    };
    run(
        &[
            "init",
            ".",
            "--docs-only",
            "--name",
            "solver",
            "--component",
            "sub",
            "Subcomponent",
        ],
        0,
    );
    let manifest = "knowledge-architect.toml";
    let mut text = std::fs::read_to_string(project.path(manifest)).unwrap();
    text.push_str(
        r#"
[registers.conventions]
scope = "component"
shape = "subject"
[registers.readings]
scope = "opt-in"
components = ["solver"]
shape = "subject"
[registers.unused]
scope = "opt-in"
shape = "subject"
[registers.numerics]
scope = "component"
shape = "subject"
[registers.numerics.discovery]
name = "Methods"
question = "Which scheme applies?"
revisit = "The boundary conditions change."
[locations.lab]
path = "laboratory"
description = "Instrument calibration"
registers = ["calibration", "readings"]
[registers.calibration]
scope = "opt-in"
components = ["solver"]
shape = "file"
[registers.calibration.discovery]
name = "Calibration"
question = "How accurate is this reading?"
"#,
    );
    project.write(manifest, &text);
    run(&["generate"], 0);
    run(&["check"], 0);
    let intro = || std::fs::read_to_string(project.path("AGENTS.md")).unwrap();
    let page = intro();
    let table = page
        .split_once("| Reader's question |")
        .unwrap()
        .1
        .split_once("\n\n")
        .unwrap()
        .0;
    assert!(table.contains("`register@*@conventions`"));
    assert!(table.contains("`register@solver@readings`, `register@lab@readings`"));
    assert!(!table.contains("@unused`"));
    assert_eq!(table.matches("Which scheme applies?").count(), 1);
    assert!(
        table.contains("`register@*@numerics` | The boundary conditions change."),
        "{table}"
    );
    assert!(
        table.contains("`register@solver@calibration`, `register@lab@calibration` | — |"),
        "{table}"
    );
    for target in [
        "register@*@numerics",
        "register@solver@calibration",
        "register@lab@calibration",
    ] {
        run(&["show", target], 0);
    }
    text = text.replace("components = [\"solver\"]", "components = []");
    project.write(manifest, &text);
    run(&["generate"], 0);
    assert!(!intro().contains("register@solver@calibration"));
    project.write(
        manifest,
        &text.replace("Calibration", "[Calibration](missing.md)"),
    );
    assert!(run(&["check"], 1).contains("discovery table in knowledge-architect.toml"));
    project.write(manifest, &text.replace("Calibration", "Broken | row"));
    assert!(run(&["check"], 1).contains("discovery.name"));
}
