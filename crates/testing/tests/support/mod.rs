//! What the test files that run the binary share: `klarch`, built from this checkout, and
//! `Sandbox`, a throwaway copy of a mock project to run it in.
//!
//! For a mutation of code built into the executable use
//! `cargo build -p knowledge-architect --bin klarch` as the build probe.
//! Building this test target alone can miss a binary compilation failure.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub mod fixtures;
#[path = "../mocks/mod.rs"]
pub mod mocks;

pub use mocks::source;

/// The real binary, built from this checkout once per run of this test file.
///
/// `CARGO_BIN_EXE_klarch` is set in `klarch`'s own package alone, and a dev-dependency on it does not
/// build its binary, so this test asks the cargo that runs it, per
/// `design@testing@nested-cargo-builds-the-binary`. The path is the one cargo reports for the build, so a
/// `CARGO_BUILD_TARGET` or any other setting that moves the output cannot leave a test judging an older
/// binary. A binary that does not build fails each test that asks for it: a mutation run owes a
/// `--build` probe that builds `klarch`, or a mutant that does not compile reads as caught.
pub fn klarch() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        // <target>/<profile>/deps/<this test>, or <target>/<triple>/<profile>/deps/<this test>.
        let exe = std::env::current_exe().expect("this test's path");
        let profile_dir = exe
            .parent()
            .and_then(Path::parent)
            .expect("a test sits under <profile>/deps");
        let profile = profile_dir
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a profile directory");
        let cargo = std::env::var_os("CARGO").expect("cargo sets CARGO for a test it runs");
        let mut build = Command::new(cargo);
        build
            .args([
                "build",
                "-q",
                "-p",
                "knowledge-architect",
                "--bin",
                "klarch",
            ])
            .arg("--message-format=json-render-diagnostics")
            .current_dir(env!("CARGO_MANIFEST_DIR"));
        match profile {
            "debug" => {}
            "release" => {
                build.arg("--release");
            }
            other => {
                build.args(["--profile", other]);
            }
        }
        let out = build.output().expect("cargo runs");
        assert!(
            out.status.success(),
            "klarch does not build: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        built_executable(&stdout).expect("cargo reports the binary it built")
    })
}

/// The path of `klarch` in cargo's JSON messages: the artifact line whose target is named `klarch`.
pub fn built_executable(messages: &str) -> Option<PathBuf> {
    const KEY: &str = "\"executable\":\"";
    let line = messages
        .lines()
        .rfind(|l| l.contains("\"name\":\"klarch\"") && l.contains(KEY))?;
    let rest = &line[line.find(KEY)? + KEY.len()..];
    Some(PathBuf::from(&rest[..rest.find('"')?]))
}

/// Stdout, stderr and the exit code of one run in a directory.
pub fn run_in(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let out = Command::new(klarch())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the binary runs");
    recorded(out)
}

/// The run's stdout and stderr as text, and its exit code.
fn recorded(out: std::process::Output) -> (String, String, i32) {
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let code = out.status.code().unwrap_or(-1);
    (stdout, stderr, code)
}

/// Stdout, stderr and the exit code of one run in a directory, with environment variables replaced.
pub fn run_with_env(dir: &Path, args: &[&str], env: &[(&str, &Path)]) -> (String, String, i32) {
    let mut command = Command::new(klarch());
    command.args(args).current_dir(dir);
    if args.first() == Some(&"transcript") {
        command.env("CODEX_HOME", dir.join("absent-codex-store"));
    }
    for (name, value) in env {
        command.env(name, value);
    }
    let out = command.output().expect("the binary runs");
    recorded(out)
}

/// A copy of a mock project, a [`Sandbox`] its caller owns, for a test that needs nothing of its own
/// in it: each call makes a copy, so no two tests share one.
pub fn project(name: &str) -> Sandbox {
    Sandbox::new(name, name)
}

/// A throwaway copy of a mock project, pinned to this binary's version, removed when dropped.
///
/// **The copy is a git repository of its own.** The walk is `git ls-files` from the project
/// root, so a copy outside any worktree walks nothing and every test over it passes for the
/// wrong reason. `git init` and `git add -A` are what make the copied files live, and anything
/// a test wants staged — a `.gitignore` above all — is written by `seeded` BEFORE the add.
///
/// **It sits in the temporary directory**, under a random name, so two runs do not meet, and it is
/// outside every worktree, this repository's included, as long as that directory is. The project is
/// a directory of the sandbox's own, so a test has a place outside the project that goes with it,
/// `outside`.
pub struct Sandbox {
    scratch: tempfile::TempDir,
    pub dir: PathBuf,
}

impl Sandbox {
    pub fn new(tag: &str, from: &str) -> Self {
        Self::seeded(tag, from, &[])
    }

    /// The same, with extra files written into the copy before it is staged.
    pub fn seeded(tag: &str, from: &str, files: &[(&str, &str)]) -> Self {
        let sandbox = Self::without_git(tag, from);
        for (rel, text) in files {
            sandbox.write(rel, text);
        }
        sandbox.git(&["init", "-q"]);
        // `add` needs no identity, so none is configured: a fixture that wrote one would be
        // recording a name in a temporary repository nobody reads.
        sandbox.stage();
        sandbox
    }

    /// A copy that is NOT a git repository, for the tests about a project outside a worktree.
    pub fn without_git(tag: &str, from: &str) -> Self {
        let scratch =
            tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch directory");
        let dir = scratch.path().join("project");
        copy_dir(&source(from), &dir);
        Sandbox { scratch, dir }
    }

    /// A copy of `core` that is migrating the records of version 0.12.0, with one of each: a
    /// rejected design `other-way`, which the decision cites, an empty tripwire home, an issue
    /// `an-old-issue` in the shape with sections, and the two listings that version generated.
    ///
    /// **For a test about the migration window, and no other.** Every mock is in the current
    /// format, so a test elsewhere judges what a new project gets. What uses this or
    /// `open_migration_window` goes with the window, per `issue@model@retiring-legacy-records`.
    pub fn with_old_records(tag: &str) -> Self {
        let sandbox = Self::new(tag, "core");
        sandbox.open_migration_window();
        let listing = "**Generated — do not edit.** `klarch index`\n\n0 entries\n";
        for (rel, text) in [
            (
                "docs/design/choices.md",
                "# Choices\n\n## One decision `subject:one-decision`\n\n### What it decides\n\n\
                 The design it did not keep is `rejected@core-mock@other-way`.\n",
            ),
            (
                "docs/rejected.md",
                "# Rejected designs — core-mock\n\n### Deciding the other way `##other-way`\n\n\
                 `live`. The fixture's rejected design.\n",
            ),
            ("docs/tripwires.md", "# Tripwires — core-mock\n"),
            (
                "docs/open-issues/an-old-issue.md",
                "---\nkind: todo\n---\n# An issue in the old shape\n\n## Summary\n\nIt has sections.\n\n\
                 ## Details\n\n### What\n\nIts shape.\n\n### Why it matters\n\nProjects hold such \
                 issues.\n\n### What would close it\n\nNothing.\n",
            ),
            ("docs/open-issues/index.md", listing),
            ("docs/plans/index.md", listing),
        ] {
            sandbox.write(rel, text);
        }
        sandbox.stage();
        sandbox
    }

    /// Set `legacy-records` in the copy's manifest.
    pub fn open_migration_window(&self) {
        let manifest = std::fs::read_to_string(self.path("knowledge-architect.toml"))
            .expect("the copy's manifest");
        self.write(
            "knowledge-architect.toml",
            &manifest.replacen("[project]\n", "[project]\nlegacy-records = true\n", 1),
        );
    }

    /// Stage whatever the copy holds now.
    ///
    /// A test that deletes a fixture file has to call this: the walk reads git's listing, and
    /// a deleted file the index still holds is listed, read, and reported as unreadable.
    ///
    /// **The per-user ignore file is pinned away for this invocation and for no other.** `add`
    /// honours it, so a developer's global rule would otherwise decide which fixture files are
    /// tracked. Nothing is written to the copy's configuration: the tool's own pin is what a
    /// test of that pin has to be able to see.
    pub fn stage(&self) {
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
    }

    /// One git command in the copy, not yet run, for a test that judges its exit itself.
    ///
    /// **It carries the sandbox's identity, and no other**: `user.name` and `user.email` on its
    /// command line, and the environment variables that would override them removed. A command
    /// that writes a commit asks for an identity, a merge before it starts, and a test that passed
    /// on a machine with an identity would otherwise fail on a runner with none; git also exports
    /// `GIT_AUTHOR_NAME` and its kin to a commit hook, so a suite run from one would otherwise
    /// commit under the hook's identity. The identity is written to no configuration file: a
    /// command line reaches only the command it is given to.
    pub fn git_command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .env_remove("GIT_AUTHOR_NAME")
            .env_remove("GIT_AUTHOR_EMAIL")
            .env_remove("GIT_COMMITTER_NAME")
            .env_remove("GIT_COMMITTER_EMAIL")
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE")
            .current_dir(&self.dir);
        command
    }

    /// One git command in the copy, which must succeed, with the identity `git_command` gives.
    pub fn git(&self, args: &[&str]) {
        let out = self.git_command(args).output().expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?} in the sandbox: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }

    /// A path outside the project, under the sandbox's own directory. It holds nothing until the test
    /// writes it.
    pub fn outside(&self, rel: &str) -> PathBuf {
        self.scratch.path().join(rel)
    }

    /// Write a file into the copy; a manifest is written pinned to this binary's version, and the
    /// handbook it declares is published again, since the project map comes from it.
    pub fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        let text = if rel == "knowledge-architect.toml" {
            pinned(text)
        } else {
            text.to_string()
        };
        std::fs::write(&path, text).expect("a written fixture file");
        if rel == "knowledge-architect.toml" {
            mocks::publish(&self.dir);
        }
    }

    pub fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }
}

/// Copy a mock project with its handbook, and its manifest pinned to this binary's version.
///
/// A mock says `checker-version = "fixture"`, which the binary confirms only inside a library it
/// links, per `design@check@checked-sentinel-values`, and this crate is none, so a copy carries the
/// version.
pub fn copy_dir(from: &Path, to: &Path) {
    mocks::copy_tree(from, to);
    let manifest = to.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("a mock manifest");
    std::fs::write(&manifest, pinned(&text)).expect("a pinned manifest");
}

/// A manifest's text with `[project] checker-version` set to this binary's version: the key's
/// line replaced where `[project]` holds one, and inserted after the `[project]` line where it
/// does not. A text with no `[project]` table is returned as it is.
pub fn pinned(text: &str) -> String {
    let key = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    let mut out = Vec::new();
    let mut in_project = false;
    let mut done = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_project && !done {
                out.push(key.clone());
                done = true;
            }
            in_project = trimmed == "[project]";
            out.push(line.to_string());
            if in_project && !done {
                out.push(key.clone());
                done = true;
            }
            continue;
        }
        if in_project && trimmed.starts_with("checker-version") {
            continue;
        }
        out.push(line.to_string());
    }
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

/// The `core` mock with a Component `part` that carries every home it owes, and `extra` written
/// beside them; staged.
pub fn core_with_a_part(tag: &str, extra: &[(&str, &str)]) -> Sandbox {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let mut files: Vec<(&str, String)> = vec![
        (
            "knowledge-architect.toml",
            manifest.replace(
                "components = []",
                "components = [{ path = \"part\", description = \"Test part records\" }]",
            ),
        ),
        ("part/README.md", "# part\n\nA Component.\n".to_string()),
        (
            "part/docs/design/README.md",
            "# part — design\n\nNo entry.\n".to_string(),
        ),
        (
            "part/docs/open-issues/README.md",
            "# part — open issues\n".to_string(),
        ),
    ];
    files.extend(extra.iter().map(|(p, t)| (*p, t.to_string())));
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    Sandbox::seeded(tag, "core", &borrowed)
}

/// The manifest of the worklist project: the root `core-mock`, a Component `widget` whose design
/// home holds one area of two subjects, and a location `notes` carrying a declared file register with groups, a
/// declared subject register, `topic`, and a declared heading register, `rule`.
pub const WORKLIST_MANIFEST: &str =
    "[project]\nhandbook = \"v1\"\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
    components = [{ path = \"widget\", description = \"Test widget records\" }]\n\n\
    [locations.notes]\ndescription = \"Test notes records\"\npath = \"notes\"\nregisters = [\"reading\", \"topic\", \"rule\"]\n\n\
    [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\
    sections = [\"Reading\"]\n\n\
    [registers.topic]\nscope = \"opt-in\"\nshape = \"subject\"\ndir = \"topics\"\n\n\
    [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";

/// The map of the root's design home: the area `core` holds, whose one subject is
/// `one-decision`, then two areas of one subject each.
pub const WORKLIST_DESIGN: &str = "# Design — core-mock\n\n\
    - `design-area@core-mock@choices` — the choice of the mock\n\
    - `design-area@core-mock@first-topic` — a short argument\n\
    - `design-area@core-mock@second-topic` — a long one\n";

pub const WORKLIST_FIRST_TOPIC: &str = "# First topic\n\n\
    ## A first head `subject:first-head`\n\n### Purpose\n\nIt serves `goal@fine-goal`.\n";

/// The one subject of this area is long, so that a small bound puts it above the bound the other
/// areas fit under.
pub const WORKLIST_SECOND_TOPIC: &str = "# Second topic\n\n\
    ## A long head `subject:long-head`\n\n### Argument\n\n\
    one two three four five six seven eight nine ten one two three four five six seven eight nine \
    ten one two three four five six seven eight nine ten one two three four five six seven eight \
    nine ten one two three four five six seven eight nine ten one two three four five six seven \
    eight nine ten one two three four five six seven eight nine ten one two three four five six.\n";

pub const WORKLIST_GOALS: &str = "# Goals — core-mock\n\nThe root's prose.\n\n\
    ### A fine goal `##fine-goal`\n\nIt refines `goal@middle-goal`.\n\n\
    ### A middle goal `##middle-goal`\n\nIt refines `goal@top-goal`.\n\n\
    ### A top goal `##top-goal`\n\nThe top.\n";

pub fn worklist_issue(cites: &str) -> String {
    format!("---\nkind: task\n---\n# An issue\n\nIt names {cites}.\n")
}

/// The worklist project, and a directory outside it for the work list, which does not exist yet.
///
/// Beside the entries above: an issue of the root citing subjects of two of its areas, one of
/// `widget` citing a head of the root, and in `notes` a topic area, `alpha-topic`, holding one
/// subject, and one rule.
pub fn worklist_project(tag: &str) -> (Sandbox, PathBuf) {
    let on_goal = worklist_issue("`goal@top-goal`");
    let on_head = worklist_issue("`design@core-mock@first-head`");
    let on_both = worklist_issue("`design@core-mock@first-head` and `design@core-mock@long-head`");
    let on_the_root = worklist_issue("`design@core-mock@first-head`");
    let sandbox = Sandbox::seeded(
        tag,
        "core",
        &[
            ("knowledge-architect.toml", WORKLIST_MANIFEST),
            ("docs/design/README.md", WORKLIST_DESIGN),
            ("docs/design/first-topic.md", WORKLIST_FIRST_TOPIC),
            ("docs/design/second-topic.md", WORKLIST_SECOND_TOPIC),
            ("docs/goals.md", WORKLIST_GOALS),
            ("docs/open-issues/on-the-goal.md", &on_goal),
            ("docs/open-issues/on-the-head.md", &on_head),
            ("docs/open-issues/on-both-subjects.md", &on_both),
            ("widget/README.md", "# widget\n\nA Component.\n"),
            ("widget/docs/open-issues/on-the-root.md", &on_the_root),
            (
                "widget/docs/open-issues/README.md",
                "# Open issues — widget\n",
            ),
            (
                "widget/docs/design/README.md",
                "# Design — widget\n\n- `design-area@widget@parts` — what moves\n",
            ),
            (
                "widget/docs/design/parts.md",
                "# Parts\n\n## Gears turn `subject:gears-turn`\n\n### Why\n\nThey do.\n\n\
                 ## Springs coil `subject:springs-coil`\n\n### Why\n\nThey do.\n",
            ),
            ("notes/readings/README.md", "# Readings\n"),
            (
                "notes/readings/top-reading.md",
                "# Top\n\n## Reading\n\nx\n",
            ),
            (
                "notes/readings/loops/loop-reading.md",
                "# Loop\n\n## Reading\n\nx\n",
            ),
            (
                "notes/topics/README.md",
                "# Topics\n\n- `topic-area@notes@alpha-topic` — the first\n",
            ),
            (
                "notes/topics/alpha-topic.md",
                "# Alpha\n\n## An alpha claim `subject:alpha-claim`\n\n### Reason\n\nx\n",
            ),
            (
                "notes/rules.md",
                "# Rules\n\n## An alpha rule `##alpha-rule`\n\nx\n",
            ),
        ],
    );
    // The generated files, written as the tree holds them.
    let (stdout, stderr, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let out = sandbox.outside("out");
    (sandbox, out)
}

/// The claim of a refused invocation: exit 2, and the project left as it was.
pub fn refused_with_an_untouched_tree(sandbox: &Sandbox, args: &[&str]) {
    let status = || {
        let out = sandbox
            .git_command(&["status", "--porcelain", "--ignored"])
            .output()
            .expect("git status");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let before = status();
    let (out, stderr, code) = sandbox.run(args);
    assert_eq!(code, 2, "{args:?}: {out}{stderr}");
    assert_eq!(status(), before, "{args:?} touched the tree");
}

/// A Rust source whose unbound string literal cites `reference`, which the walk reads as a
/// citation unless a checker directory covers it.
pub fn a_tool_citing(reference: &str) -> String {
    format!("pub fn f() {{\n    println!(\"{{}}\", \"`{reference}`\");\n}}\n")
}
