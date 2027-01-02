//! What the test files that run the program share: `klarch`, built from this checkout, and
//! `Sandbox`, a throwaway copy of a mock project to run it in.
//!
//! Under `cargo x mutate`, pass `--build 'cargo build -p knowledge-architect --bin klarch'`.
//! Building a test file does not build the program, and a mutant that does not compile then looks
//! caught.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use knowledge_architect_query::{ShowView, Shown};

pub mod fixtures;
#[path = "../mocks/mod.rs"]
pub mod mocks;

pub use mocks::source;

/// The program `klarch`, built from this checkout by the first test that asks for it, per
/// `design@testing@nested-cargo-builds-the-binary`. Use the path that cargo reports. One worked out
/// here led to an older program when another build target was configured.
///
/// Panics if it does not build.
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

/// Runs `klarch` in a directory. Returns stdout, stderr and the exit code, which is -1 if a signal
/// ended the run.
pub fn run_in(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let out = Command::new(klarch())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the binary runs");
    recorded(out)
}

/// The reason `klarch` gives for refusing `args` in a directory, without starting the program. It
/// exits 2 with this text. What a command prints before it refuses is not seen here.
///
/// Panics if clap refuses the arguments, or if the command runs.
pub fn refusal_in(dir: &Path, args: &[&str]) -> String {
    use knowledge_architect::klarch;
    let words = std::iter::once("klarch").chain(args.iter().copied());
    let command = klarch::parse(words).unwrap_or_else(|e| panic!("{args:?}: {e}"));
    match klarch::run(command, dir) {
        Ok(code) => panic!("{args:?} ran, with {code:?}"),
        Err(why) => why,
    }
}

/// The run's stdout and stderr as text, and its exit code.
fn recorded(out: std::process::Output) -> (String, String, i32) {
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let code = out.status.code().unwrap_or(-1);
    (stdout, stderr, code)
}

/// The same with environment variables set. For `transcript` it also names a Codex store that does
/// not exist, unless `env` gives one, so that no test reads the machine's own. `run_in` does
/// neither.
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

/// A copy of a mock project for a test that adds nothing to it.
pub fn project(name: &str) -> Sandbox {
    Sandbox::new(name, name)
}

/// A throwaway copy of a mock project, pinned to this program's version and removed when dropped.
///
/// It is a git repository of its own, because the tools read git's list of files. A test gives the
/// files that have to be there before `git add` to `seeded`, above all a `.gitignore`.
///
/// The project is a directory inside a temporary one, so a test can put a file beside it, with
/// `outside`, that is removed as well.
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
        sandbox.stage();
        sandbox
    }

    /// A copy that is no git repository, for tests of a project outside a work tree. It needs a
    /// temporary directory that lies in no repository.
    pub fn without_git(tag: &str, from: &str) -> Self {
        let scratch =
            tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch directory");
        let dir = scratch.path().join("project");
        copy_dir(&source(from), &dir);
        Sandbox { scratch, dir }
    }

    /// A copy of `core` that still holds records of version 0.12.0: a rejected design `other-way`,
    /// which the decision cites, an empty tripwire home, an issue `an-old-issue` in the shape with
    /// sections, and the two listings that version generated.
    ///
    /// Use it for a test about upgrading, and for no other. The mocks are in the current format, so
    /// the other tests judge what a project gets today.
    pub fn with_old_records(tag: &str) -> Self {
        let sandbox = Self::new(tag, "core");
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
            ("docs/work/index.md", listing),
        ] {
            sandbox.write(rel, text);
        }
        sandbox.stage();
        sandbox
    }

    /// Stages whatever the copy holds. Call it after a deletion too. The tools read git's list, and
    /// report a file as unreadable if it is gone and still listed.
    ///
    /// The user's own ignore file is set aside for this command alone, since it would decide which
    /// fixtures are tracked. The copy's configuration does not say so, because a test may ask
    /// whether the tool itself sets that file aside.
    pub fn stage(&self) {
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
    }

    /// A git command in the copy, for a test that looks at its exit itself.
    ///
    /// It carries an identity, since a commit or a merge fails on a machine without one. The
    /// variables that git gives to a hook are removed. They would replace the identity or lead to
    /// the outer repository.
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

    /// Writes a file into the copy and does not stage it. A manifest is pinned to this program's
    /// version. After a manifest or a goal the handbook is published again, because AGENTS.md holds
    /// the project map and the titles of the goals.
    pub fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        let text = if rel == "knowledge-architect.toml" {
            pinned(text)
        } else {
            text.to_string()
        };
        std::fs::write(&path, text).expect("a written fixture file");
        if rel == "knowledge-architect.toml" || rel.starts_with("docs/goals") {
            mocks::publish(&self.dir);
        }
    }

    pub fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }

    /// The project of the copy, for a call of a library. No extension is configured.
    pub fn manifest(&self) -> knowledge_architect::Manifest {
        knowledge_architect::Manifest::load(&self.dir).expect("the manifest of the copy")
    }

    /// What `show` answers to one reference, without starting the program.
    pub fn shown(&self, reference: &str, view: ShowView) -> Shown {
        let references = [reference.to_string()];
        let answers = knowledge_architect_query::show(&self.manifest(), &references, view, &[]);
        answers
            .unwrap_or_else(|why| panic!("{reference}: {why}"))
            .found
            .remove(0)
    }

    /// The text that `show` gives for a reference, which must name something.
    pub fn show(&self, reference: &str) -> String {
        let shown = self.shown(reference, ShowView::Whole);
        assert!(shown.found, "{}", shown.text);
        shown.text
    }

    /// The text that `show` gives for a reference that names nothing.
    pub fn show_nothing(&self, reference: &str) -> String {
        let shown = self.shown(reference, ShowView::Whole);
        assert!(!shown.found, "{}", shown.text);
        shown.text
    }

    /// [`refusal_in`] the copy.
    pub fn refusal(&self, args: &[&str]) -> String {
        refusal_in(&self.dir, args)
    }
}

/// Copies a mock project with its handbook, and pins its manifest to this program's version. A mock
/// says `checker-version = "fixture"`, which the program does not accept in a copy, per
/// `design@check@self-and-fixture-pins-are-confirmed-by-the-build`.
pub fn copy_dir(from: &Path, to: &Path) {
    mocks::copy_tree(from, to);
    let manifest = to.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("a mock manifest");
    std::fs::write(&manifest, pinned(&text)).expect("a pinned manifest");
}

/// Sets `[project] checker-version` to this program's version in the text of a manifest. A text
/// without a `[project]` table stays as it is.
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

/// The manifest of the worklist project. It has the root `core-mock`, a component `widget` whose
/// design home holds one area of two subjects, and a location `notes` with three declared
/// registers: `reading` of files, where the group `loops` holds one of them, `topic` of subjects
/// and `rule` of headings.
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

/// A refused run exits 2 and leaves the project as it was, ignored files included.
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
