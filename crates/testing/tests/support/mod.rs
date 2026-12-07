//! What the test files that run the binary share: `klarch`, built from this checkout, and
//! `Sandbox`, a throwaway copy of a mock project to run it in.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub mod fixtures;
pub mod output_bytes;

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

/// One mock project as it sits in this crate, the source of every copy.
pub fn source(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/projects")
        .join(name)
}

/// Stdout, stderr and the exit code of one run in a directory.
pub fn run_in(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let before = output_bytes::before(dir, args);
    let out = Command::new(klarch())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the binary runs");
    recorded(before, args, out)
}

/// The run's stdout, stderr and exit code, after the byte instrument has recorded or compared it.
fn recorded(
    before: Option<output_bytes::Before>,
    args: &[&str],
    out: std::process::Output,
) -> (String, String, i32) {
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let code = out.status.code().unwrap_or(-1);
    if let Some(before) = before {
        output_bytes::after(before, args, &stdout, &stderr, code);
    }
    (stdout, stderr, code)
}

/// Stdout, stderr and the exit code of one run in a directory, with environment variables replaced.
pub fn run_with_env(dir: &Path, args: &[&str], env: &[(&str, &Path)]) -> (String, String, i32) {
    let mut command = Command::new(klarch());
    command.args(args).current_dir(dir);
    for (name, value) in env {
        command.env(name, value);
    }
    let before = output_bytes::before(dir, args);
    let out = command.output().expect("the binary runs");
    recorded(before, args, out)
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

    /// Write a file into the copy; a manifest is written pinned to this binary's version.
    pub fn write(&self, rel: &str, text: &str) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        let text = if rel == "knowledge-architect.toml" {
            pinned(text)
        } else {
            text.to_string()
        };
        std::fs::write(&path, text).expect("a written fixture file");
    }

    pub fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }

    /// Make the copy serve the `claude` harness, as a project that adopted the workflow does: the
    /// manifest declares the harness, the root CLAUDE.md imports the shipped primer, and
    /// `.gitignore` ignores the machine-local instruction file, as the check requires. Then stage
    /// it. The mocks declare `harness = []`, because the shipped set changes with every
    /// version of the skills; a test about the installed set declares the harness in its own copy.
    pub fn serve_claude(&self) {
        let path = self.path("knowledge-architect.toml");
        let manifest = std::fs::read_to_string(&path).expect("the manifest");
        assert_eq!(manifest.matches("harness = []").count(), 1, "{manifest}");
        std::fs::write(
            &path,
            manifest.replace("harness = []", "harness = [\"claude\"]"),
        )
        .expect("the manifest is rewritten");
        let claude = std::fs::read_to_string(self.path("CLAUDE.md")).expect("the root CLAUDE.md");
        self.write(
            "CLAUDE.md",
            &format!("@.claude/knowledge-architect/PRIMER.md\n\n{claude}"),
        );
        let ignore = std::fs::read_to_string(self.path(".gitignore")).unwrap_or_default();
        self.write(".gitignore", &format!("{ignore}CLAUDE.local.md\n"));
        self.stage();
    }
}

/// Copy a mock project, with its manifest pinned to this binary's version.
///
/// A mock says `checker-version = "fixture"`, which the binary confirms only inside a library it
/// links, per `design@check@checked-sentinel-values`, and this crate is none, so a copy carries the
/// version.
pub fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the sandbox directory");
    for entry in std::fs::read_dir(from).expect("a readable fixture") {
        let entry = entry.expect("a directory entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else if entry.file_name() == "knowledge-architect.toml" {
            let text = std::fs::read_to_string(entry.path()).expect("a mock manifest");
            std::fs::write(&target, pinned(&text)).expect("a copied manifest");
        } else {
            std::fs::copy(entry.path(), &target).expect("a copied file");
        }
    }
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

/// A copy of `minimal` serving the `claude` harness, its shipped set installed and staged: a tree
/// the check passes.
pub fn harnessed(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    sandbox.serve_claude();
    let (out, err, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    sandbox
}

/// The `core` mock with a Component `part` that carries every home it owes, and `extra` written
/// beside them; staged.
pub fn core_with_a_part(tag: &str, extra: &[(&str, &str)]) -> Sandbox {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let mut files: Vec<(&str, String)> = vec![
        (
            "knowledge-architect.toml",
            manifest.replace("components = []", "components = [\"part\"]"),
        ),
        ("part/README.md", "# part\n\nA Component.\n".to_string()),
        (
            "part/docs/design.md",
            "# part — design\n\nNo entry.\n".to_string(),
        ),
        (
            "part/docs/tripwires.md",
            "# part — tripwires\n\nNo entry.\n".to_string(),
        ),
        (
            "part/docs/rejected.md",
            "# part — rejected\n\nNo entry.\n".to_string(),
        ),
        (
            "part/docs/open-issues/README.md",
            "# part — open issues\n".to_string(),
        ),
        // The generated index of an issue home with no entry, as the root's in `core`; written
        // here since `index` refuses a tree holding a phase-2 finding.
        (
            "part/docs/open-issues/index.md",
            "**Generated — do not edit.** `klarch index`\n\n0 entries\n".to_string(),
        ),
    ];
    files.extend(extra.iter().map(|(p, t)| (*p, t.to_string())));
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    Sandbox::seeded(tag, "core", &borrowed)
}

/// The manifest of the worklist project: the root `core-mock`, a Component `widget` whose design
/// home is a directory, and a location `notes` carrying a declared file register with groups and a
/// declared Directory register, `topic`, whose entry anchors the tool constructs, each carrying a
/// declared heading register `rule`.
pub const WORKLIST_MANIFEST: &str =
    "[project]\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
    components = [\"widget\"]\n\n\
    [locations.notes]\npath = \"notes\"\nregisters = [\"reading\", \"topic\"]\n\n\
    [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\
    sections = [\"Reading\"]\n\n\
    [registers.topic]\nscope = \"opt-in\"\nshape = \"directory\"\ndir = \"topics\"\n\
    carries = [\"rule\"]\n\n\
    [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";

/// The root's design home, one file: a head before any subject, then two subjects. The second
/// subject's head is long, so that a small bound puts its cluster above it, and the root's search
/// unit above half of a bound the others fit under.
pub const WORKLIST_DESIGN: &str = "# Design — core-mock\n\n\
    ### One decision `##one-decision`\n\nA decision under no subject. The design it did not keep is \
    `rejected@core-mock@other-way`.\n\n\
    ## First subject\n\n\
    ### A first head `##first-head`\n\nIt serves `goal@fine-goal`.\n\n\
    ## Second subject\n\n\
    ### A long head `##long-head`\n\n\
    one two three four five six seven eight nine ten one two three four five six seven eight nine \
    ten one two three four five six seven eight nine ten one two three four five six seven eight \
    nine ten one two three four five six seven eight nine ten one two three four five six seven \
    eight nine ten one two three four five six seven eight nine ten one two three four five six.\n";

pub const WORKLIST_GOALS: &str = "# Goals — core-mock\n\nThe root's prose.\n\n\
    ## A fine goal `##fine-goal`\n\nIt refines `goal@middle-goal`.\n\n\
    ## A middle goal `##middle-goal`\n\nIt refines `goal@top-goal`.\n\n\
    ## A top goal `##top-goal`\n\nThe top.\n";

pub const WORKLIST_TRIPWIRES: &str = "# Tripwires — core-mock\n\n\
    ## Guarding `design@core-mock@first-head`: a premise `##first-premise`\n\n\
    **Fires when:** x.\n";

pub fn worklist_issue(cites: &str) -> String {
    format!(
        "---\nkind: todo\n---\n# An issue\n\n## Summary\n\nIt names {cites}.\n\n## Details\n\n\
         ### What\n\nx\n\n### Why it matters\n\nx\n\n### What would close it\n\nx\n"
    )
}

/// The worklist project, and a directory outside it for the work list, which does not exist yet.
///
/// Beside the entries above: an issue of the root citing heads of both its subjects, one of
/// `widget` citing a head of the root, and a topic of `notes`, `alpha-topic`,
/// whose rule is an entry of an anchor the tool constructs.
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
            ("docs/design.md", WORKLIST_DESIGN),
            ("docs/goals.md", WORKLIST_GOALS),
            ("docs/tripwires.md", WORKLIST_TRIPWIRES),
            ("docs/open-issues/on-the-goal.md", &on_goal),
            ("docs/open-issues/on-the-head.md", &on_head),
            ("docs/open-issues/on-both-subjects.md", &on_both),
            ("widget/README.md", "# widget\n\nA Component.\n"),
            ("widget/docs/open-issues/on-the-root.md", &on_the_root),
            ("widget/docs/rejected.md", "# Rejected — widget\n"),
            ("widget/docs/tripwires.md", "# Tripwires — widget\n"),
            (
                "widget/docs/open-issues/README.md",
                "# Open issues — widget\n",
            ),
            (
                "widget/docs/design/README.md",
                "# Design — widget\n\n- [Parts](parts.md)\n",
            ),
            (
                "widget/docs/design/parts.md",
                "# Parts\n\n## The gears\n\n### Gears turn `##gears-turn`\n\nThey do.\n\n\
                 ## The springs\n\n### Springs coil `##springs-coil`\n\nThey do.\n",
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
            ("notes/topics/README.md", "# Topics\n"),
            (
                "notes/topics/alpha-topic/README.md",
                "# Alpha\n\n- [Rules](rules.md)\n",
            ),
            (
                "notes/topics/alpha-topic/rules.md",
                "# Rules — alpha\n\n## An alpha rule `##alpha-rule`\n\nx\n",
            ),
        ],
    );
    // The generated indexes of the issue homes and of the topics, written as the tree holds them.
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let out = sandbox.outside("out");
    (sandbox, out)
}

/// A work list written by `--out` with `args`, its stdout, and its directory; `tag` names it.
pub fn worklist_out(tag: &str, args: &[&str]) -> (Sandbox, PathBuf, String) {
    let (sandbox, out) = worklist_project(tag);
    let out_text = out.to_string_lossy().into_owned();
    let mut all = vec!["worklist", "--out", out_text.as_str()];
    all.extend_from_slice(args);
    let (stdout, stderr, code) = worklist_whole(&sandbox, &all);
    assert_eq!(code, 0, "{stdout}{stderr}");
    (sandbox, out, stdout)
}

/// The snapshot of a work list, as each reference with its own text and its inbound list, in the
/// file's order.
pub fn worklist_snapshot(out: &Path) -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    let mut entries = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(reference) = line.strip_prefix("=== ") else {
            continue;
        };
        let mut blocks = Vec::new();
        for _ in 0..2 {
            assert_eq!(
                lines.next(),
                Some(""),
                "{reference}: a blank line before each block"
            );
            let open = lines.next().expect("a fence");
            let fence = open.strip_suffix("text").expect("a fence opening `text`");
            let mut block = Vec::new();
            for line in lines.by_ref() {
                if line == fence {
                    break;
                }
                block.push(line);
            }
            blocks.push(block.join("\n"));
        }
        let inbound = blocks.pop().expect("an inbound list");
        let own = blocks.pop().expect("an own text");
        entries.push((reference.to_string(), own, inbound));
    }
    entries
}

/// Stage everything the worklist project's copy holds and commit it as `subject`, with the
/// sandbox's identity.
pub fn worklist_commit(sandbox: &Sandbox, subject: &str) {
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", subject]);
}

/// The marks of each line of `agents.txt`, by reference: the words after the reference.
pub fn worklist_marks(out: &Path) -> std::collections::BTreeMap<String, Vec<String>> {
    std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
        .map(|line| {
            let mut parts = line.split(' ').skip(2);
            let reference = parts.next().expect("a reference").to_string();
            (reference, parts.map(String::from).collect())
        })
        .collect()
}

/// The text of a spec of the worklist project, whose section "What is already decided" cites a
/// head, a rule of a declared register, a goal, an issue and a `rejected` entry, and whose other
/// sections cite a head too.
pub const WORKLIST_SPEC: &str = "# An audited spec\n\n## Status and audience\n\nIt names \
    `design@core-mock@long-head`.\n\n## What is already decided\n\n\
    - `design@core-mock@first-head`\n- `goal@top-goal`\n\
    - `issue@core-mock@on-the-head`\n- `rejected@core-mock@other-way`\n\n\
    ### Of the notes\n\n- `rule@alpha-topic@alpha-rule`\n\n\
    ## Criteria\n\nIt names `design@widget@springs-coil`.\n";

/// The worklist project with the specs `an-audit` and `no-section`, the second holding no section
/// "What is already decided", its plans index regenerated and staged.
pub fn worklist_audit_project(tag: &str) -> (Sandbox, PathBuf) {
    let (sandbox, out) = worklist_project(tag);
    sandbox.write("docs/plans/specs/an-audit/README.md", WORKLIST_SPEC);
    sandbox.write(
        "docs/plans/specs/no-section/README.md",
        "# A spec with no decided section\n\n## Status and audience\n\nIt names \
         `design@core-mock@first-head`.\n",
    );
    sandbox.write(
        "docs/plans/milestones/a-milestone/README.md",
        "# A milestone\n\nIts slice is [the slice](a-slice/README.md).\n",
    );
    sandbox.write(
        "docs/plans/milestones/a-milestone/a-slice/README.md",
        "# An audited slice\n\n## Builds\n\nIt names `design@core-mock@long-head`.\n\n\
         ## What is already decided\n\n- `design@widget@springs-coil`\n",
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    (sandbox, out)
}

/// Runs `worklist` with `args`, a run of `--out`, with every entry of the record but the goals
/// pulled in, so that the selection holds the whole record and the work list groups and packs
/// every entry, as the tests of the grouping, the packing and the judge read it. The entries are
/// the left-out list of a first run, whose selection holds the goals alone.
pub fn worklist_whole(sandbox: &Sandbox, args: &[&str]) -> (String, String, i32) {
    static PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = PROBES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let probe = sandbox.outside(&format!("whole-record-probe-{n}"));
    let probe_text = probe.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &probe_text]);
    assert_eq!(code, 0, "the probe of the record: {stdout}{stderr}");
    let (left, stderr, code) = sandbox.run(&["worklist", "--left-out", &probe_text]);
    assert_eq!(code, 0, "the probe's left-out list: {left}{stderr}");
    let pulled: Vec<String> = left
        .lines()
        .filter(|l| !l.contains(' '))
        .map(String::from)
        .collect();
    let mut all: Vec<&str> = args.to_vec();
    for reference in &pulled {
        all.push("--pull-in");
        all.push(reference);
    }
    sandbox.run(&all)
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
