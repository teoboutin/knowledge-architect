//! The fixtures the tests of the checker's commands share, in `binary.rs` and in
//! `check_outcome.rs`: a throwaway repository with its history, the small projects written into
//! it, and the readers of a tree's bytes and of git's index.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{pinned, run_in, Sandbox};

/// One git command in `dir`, with the variables that would point it elsewhere removed: a suite run
/// from a commit hook inherits them, and would otherwise write into the outer repository.
pub fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

/// A reference to a decision no home defines, for a document to carry.
pub const DANGLING: &str =
    "# Another mock document\n\nIt points at `design@minimal@no-such-thing`.\n";

/// A throwaway repository holding a project the checks find nothing wrong with.
///
/// **The mock projects under `path@testing@tests/projects/` are not used here.** A commit whose
/// tree fails fails the range, and `dirhome` is the mock over which every family
/// runs and finds nothing — so a copy of it could serve as a base. The project below is written out anyway, because each test
/// below states the exact findings its commits carry, and a mock's contents are shared with
/// every other test over it: a document added here for one commit's sake would move another
/// test's counts.
pub struct History {
    /// The project's own directory, which is where every command is run.
    pub dir: PathBuf,
    /// The repository's root, which is `dir` unless the project is vendored under it. It is removed
    /// when dropped.
    pub repo: tempfile::TempDir,
}

impl History {
    pub fn new(tag: &str) -> Self {
        Self::at(tag, "")
    }

    /// The same, with the project `under` a subdirectory of its repository.
    ///
    /// A project vendored that way is what the manifest's `find` already supports, and every
    /// git question the per-commit read asks has to be answered project-relative rather than
    /// repository-relative.
    pub fn at(tag: &str, under: &str) -> Self {
        let repo =
            tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch directory");
        let dir = if under.is_empty() {
            repo.path().to_path_buf()
        } else {
            repo.path().join(under)
        };
        std::fs::create_dir_all(&dir).expect("a temporary directory");
        let history = History { dir, repo };
        history.git(&["init", "-q"]);
        // An identity in the repository's own configuration, not the machine's: a fixture
        // that read the developer's would fail wherever none is set, which is every runner.
        history.git(&["config", "user.name", "fixture"]);
        history.git(&["config", "user.email", "fixture@example.invalid"]);
        history
    }

    /// One git command at the REPOSITORY root, which is where `init`, `add` and `commit`
    /// belong: `add -A` run inside a subdirectory stages that subdirectory alone.
    pub fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(self.repo.path())
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Write a file into the project; a manifest is written pinned to this binary's version.
    pub fn write(&self, rel: &str, text: &str) {
        if rel == "knowledge-architect.toml" {
            self.write_bytes(rel, pinned(text).as_bytes());
        } else {
            self.write_bytes(rel, text.as_bytes());
        }
    }

    /// The same, for bytes that are not text: a blob the walk reads as a document.
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        std::fs::write(&path, bytes).expect("a written fixture file");
    }

    pub fn remove(&self, rel: &str) {
        std::fs::remove_file(self.dir.join(rel)).expect("a fixture file to delete");
    }

    pub fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }

    /// Regenerate the indexes, stage everything, and commit with this message.
    ///
    /// The indexes are regenerated first because the `generated` family compares their text: a
    /// commit that adds or deletes a register entry and leaves the index alone has a tree
    /// that fails, and every such commit would fail the range for its tree rather than for
    /// what the test planted.
    pub fn commit(&self, message: &str) -> String {
        // **Staged, then regenerated, then staged again.** The walk is git's listing, so a
        // deleted file the index still holds is walked and its register entry still counted:
        // regenerating before the deletion is staged writes the listing the tree no longer
        // has. A tree whose manifest this tool refuses to load regenerates no index, and neither
        // does a tree that stops at phase 2, such as one holding a symlink; tests commit both
        // shapes on purpose, so the run's own code is not asserted.
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        self.run(&["generate"]);
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        let file = self.repo.path().join("message.txt");
        std::fs::write(&file, message).expect("a message file");
        let path = file.to_string_lossy().into_owned();
        // `--allow-empty`, because a test commits a message over a tree it did not change:
        // the subject here is the message, and a tree edit per commit would be noise the
        // reader has to discount.
        self.git(&[
            "commit",
            "-q",
            "--allow-empty",
            "--cleanup=verbatim",
            "-F",
            &path,
        ]);
        std::fs::remove_file(&file).expect("the message file leaves the tree");
        let out = Command::new("git")
            .args(["rev-parse", "--short=7", "HEAD"])
            .current_dir(self.repo.path())
            .output()
            .expect("git runs");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}

/// A plan's `README.md`: its title and one paragraph. A plan owes no section, so nothing else
/// is written.
pub fn plan_document(title: &str, intro: &str) -> String {
    format!("# {title}\n\n{intro}\n")
}

/// An authored document of a plan whose title names the item `slug`, as a step's document
/// nested in its plan names itself.
pub fn item_document(title: &str, slug: &str) -> String {
    format!("# {title} `##{slug}`\n\nOne document of its plan.\n")
}

/// Everything a project owes, written out, with one design subject and one issue entry.
///
/// `unloadable` writes a `[project]` key the grammar does not know, so the manifest does not
/// load and the commit fails the range.
pub fn tiny_project(history: &History, unloadable: bool) {
    let rule = "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\n";
    history.write(".gitignore", rule);
    if history.dir != history.repo.path() {
        std::fs::write(history.repo.path().join(".gitignore"), rule).expect("the host's pool rule");
    }
    let unknown = if unloadable { "no-such-key = []\n" } else { "" };
    history.write(
        "knowledge-architect.toml",
        &format!(
            "[project]\nhandbook = \"v1\"\nlegacy-records = true\nname = \"tiny\"\ncomponents = []\n{unknown}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
             [agents]\nharness = []\n"
        ),
    );
    history.write(
        "README.md",
        "# tiny\n\nA project a test builds so a commit has a tree with nothing wrong in it.\n",
    );
    // The sources of the handbook. `commit` generates its pages.
    for name in ["methodology.toml", "introduction.md", "project.md"] {
        let rel = format!("{}/{name}", knowledge_architect_model::handbook::SOURCE);
        let text = std::fs::read_to_string(super::source("core").join(&rel));
        history.write(&rel, &text.expect("a source of core's handbook"));
    }
    history.write(
        "docs/design/README.md",
        "# tiny — design\n\n- `design-area@tiny@recorded` — the one decision\n",
    );
    history.write(
        "docs/design/recorded.md",
        "# Recorded decisions\n\n## A decision this project records `subject:tiny-anchor`\n\n\
         ### Why\n\nIt exists so that a message has something to name.\n",
    );
    history.write(
        "docs/goals.md",
        "# Goals — tiny\n\n### Be committed, so a message has a tree `##tiny-goal`\n\n\
         The one goal of this project.\n",
    );
    // The generated reading copies of a project that declares neither kind, as `core` holds them.
    history.write(
        "docs/principles.md",
        include_str!("../projects/core/docs/principles.md"),
    );
    history.write(
        "docs/assumptions.md",
        include_str!("../projects/core/docs/assumptions.md"),
    );
    history.write(
        "docs/tripwires.md",
        "# Tripwires — tiny\n\n## Guarding `design@tiny@tiny-anchor` `##tiny-tripwire`\n\n\
         **Fires when:** the project stops being committed.\n**Response:** reopen it.\n",
    );
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\nNothing has lost yet.\n",
    );
    history.write(
        "docs/open-issues/README.md",
        "# Open issues — tiny\n\nOne file per entry; the listing beside this file is generated.\n",
    );
    history.write(
        "docs/open-issues/a-closable-issue.md",
        "---\nkind: observation\n---\n# A closable issue\n\n## Summary\n\n\
         An entry a commit can delete.\n\n## Details\n\n### What\n\n\
         This entry exists to be closed.\n\n### Why it matters\n\n\
         A message naming a deleted entry resolves against the parent tree or against nothing.\n\n\
         ### What would close it\n\nThe commit that deletes this file.\n",
    );
    // The plans home every project carries, holding no plan; `commit` generates its index.
    history.write(
        "docs/plans/README.md",
        "# Plans — tiny\n\nOne directory per plan; the listing beside this file is generated.\n",
    );
}

/// `tiny_project`, with `[commits] refuse-branch-shas = true` in its manifest, and
/// `[project] base = "base"`, the option's base, a ref the test creates where a run reads it
/// rather than a `--base`.
pub fn tiny_project_refusing_branch_shas(history: &History) {
    tiny_project(history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    assert!(
        text.starts_with("[project]\n"),
        "the base goes under the first table"
    );
    std::fs::write(
        &manifest,
        format!(
            "[project]\nbase = \"base\"\n{}\n[commits]\nrefuse-branch-shas = true\n",
            &text["[project]\n".len()..]
        ),
    )
    .expect("the manifest is rewritten");
}

/// The case of an ignore refusal over a span that its own tree holds, as its repair names it.
pub const CORRECT_SPAN_REPAIR: &str = "where a tree the span is judged in holds the path git's \
     reason names, the span is correct, and git, which answers about the working tree alone, \
     refuses it because the working tree holds a symbolic link or a submodule in its place";

/// The plan `a-milestone` of a `tiny_project_refusing_branch_shas`, under `history`'s project,
/// with a nested document `<name>/README.md` for each of `names`, its title naming the item
/// `<name>`. Its README.md links none of them, so a document moved under `material/` leaves no
/// link dangling.
pub fn plan_with_documents(history: &History, names: &[&str]) {
    let m = "docs/plans/a-milestone";
    tiny_project_refusing_branch_shas(history);
    history.write(
        &format!("{m}/README.md"),
        &plan_document("A milestone", "Its steps are its directories."),
    );
    for name in names {
        history.write(
            &format!("{m}/{name}/README.md"),
            &item_document("One of its steps", name),
        );
    }
}

impl History {
    /// `git mv` of a path of the project to another, the target's parent created first.
    pub fn mv(&self, from: &str, to: &str) {
        let target = self.dir.join(to);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("the target's parent");
        let from = self.dir.join(from).to_string_lossy().into_owned();
        self.git(&["mv", &from, &target.to_string_lossy()]);
    }
}

/// Every file under `dir` with its bytes, `.git` left out.
pub fn tree_bytes(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).expect("a readable directory") {
            let path = entry.expect("a directory entry").path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("a readable file");
                out.insert(
                    path.strip_prefix(dir)
                        .expect("under the copy")
                        .to_path_buf(),
                    bytes,
                );
            }
        }
    }
    out
}

/// The issue of `minimal` that a test of an entry retitles.
pub const FIX_ISSUE: &str = "docs/open-issues/the-mock-has-one-issue.md";

/// The source of the project method a `handbook_project` declares, which its page copies.
pub const FIX_SOURCE: &str = ".knowledge-architect/handbook-src/procedure.md";

/// The page `generate` writes from `FIX_SOURCE`, the generated file the `--fix` tests act on.
pub const FIX_PAGE: &str = ".knowledge-architect/handbook/methods/project/measure.md";

/// The project's introduction, which the generated root entry carries.
pub const FIX_INTRODUCTION: &str = ".knowledge-architect/handbook-src/introduction.md";

/// The generated root entry, a second generated file whose source is independent of the page's.
pub const FIX_ENTRY: &str = "AGENTS.md";

/// A copy of `minimal` whose handbook has one project method, its generated files
/// written by `generate` and staged, so the tree passes. Register indexes are no longer
/// generated, so the handbook supplies several generated files whose sources can be edited
/// apart: `FIX_SOURCE` for `FIX_PAGE` and `FIX_INTRODUCTION` for `FIX_ENTRY`.
pub fn handbook_project(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    sandbox.write(".knowledge-architect/handbook-src/project.md", "");
    sandbox.write(FIX_INTRODUCTION, "Inspect the apparatus.\n");
    sandbox.write(FIX_SOURCE, "# Measure\n");
    sandbox.write(
        ".knowledge-architect/handbook-src/methodology.toml",
        "version = 2\n[[method]]\nid = \"measure\"\ndescription = \"Take measurements\"\n\
         source = \"procedure.md\"\n",
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    sandbox.stage();
    sandbox
}

/// A `handbook_project` whose method source is retitled and staged, so its page is stale on its
/// first line.
pub fn stale_page(tag: &str) -> Sandbox {
    let sandbox = handbook_project(tag);
    sandbox.write(FIX_SOURCE, "# A retitled method\n");
    sandbox.stage();
    sandbox
}

/// A note citing what no entry defines, so a tree has a finding of the reference check.
pub const UNRESOLVED_NOTE: &str = "A reference to `issue@minimal@no-such-entry`.\n";

/// A historical Claude installation. Freeze only the definitions these histories cite.
/// In particular the review heading must be present even if today's guidance shares
/// no wording or headings with the historical one. It declares no `legacy-records`,
/// which would make the installed names pointers to migrate instead of definitions.
pub fn tiny_project_serving_claude(history: &History) {
    tiny_project(history, false);
    // Generate the unchanged indexes before adding legacy-only section definitions.
    let (out, err, code) = history.run(&["generate"]);
    assert_eq!(code, 0, "{out}{err}");
    history.remove("AGENTS.md");
    // Tripwires and issues in the old shape pass only while `legacy-records` is on.
    history.remove("docs/tripwires.md");
    history.write(
        "docs/open-issues/a-closable-issue.md",
        "---\nkind: observation\n---\n# A closable issue\n\nAn entry a commit can delete.\n",
    );
    std::fs::remove_dir_all(history.dir.join(".knowledge-architect")).expect("no handbook yet");
    history.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    history.write(
        "knowledge-architect.toml",
        "[project]\nname = \"tiny\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
         [agents]\nharness = [\"claude\"]\n",
    );
    history.write(
        "CLAUDE.md",
        "@.claude/knowledge-architect/PRIMER.md\n\n# tiny\n\n\
         Nothing here holds of any code: this project has none.\n",
    );
    history.write(
        ".claude/knowledge-architect/PRIMER.md",
        "# Primer\n\n## Room to judge `##room-to-judge`\n\nUse judgement.\n",
    );
    history.write(
        ".claude/skills/knowledge-architect-review/SKILL.md",
        "---\nname: knowledge-architect-review\ndescription: Review changes\n---\n\n\
         # Review\n\n## Review axes `##review-axes`\n\nReview the whole change.\n",
    );
}

/// Commit what the sandbox holds, with the identity `Sandbox::git_command` gives.
pub fn commit_all(sandbox: &Sandbox, subject: &str) {
    sandbox.stage();
    sandbox.git(&["commit", "-qm", subject]);
}

/// The line of a report that opens with `prefix`, or `None`.
pub fn line_of<'a>(out: &'a str, prefix: &str) -> Option<&'a str> {
    out.lines().find(|l| l.starts_with(prefix))
}

/// Every file of the sandbox but git's own, with its bytes.
pub fn working_files(sandbox: &Sandbox) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    pub fn walk(dir: &Path, root: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .expect("under the root")
                    .to_path_buf();
                out.insert(rel, std::fs::read(&path).expect("a file"));
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(&sandbox.path(""), &sandbox.path(""), &mut out);
    out
}

/// What `git ls-files -s` lists in the sandbox, one entry per line.
pub fn index_lines(sandbox: &Sandbox) -> Vec<String> {
    let out = Command::new("git")
        .args(["ls-files", "-s"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The lines of `after` that `before` does not hold.
pub fn changed_lines(before: &[String], after: &[String]) -> Vec<String> {
    after
        .iter()
        .filter(|l| !before.contains(l))
        .cloned()
        .collect()
}

pub const STAGED_ENTRY: &str = "---\nkind: todo\n---\n# An entry staged for this commit\n\n## Summary\n\nStaged.\n\n## Details\n\n### What\n\nStaged.\n\n### Why it matters\n\nIt is.\n\n### What would close it\n\nA commit.\n";

pub const WORKING_ENTRY: &str = "---\nkind: todo\n---\n# An entry left for a later commit\n\n## Summary\n\nUnstaged.\n\n## Details\n\n### What\n\nUnstaged.\n\n### Why it matters\n\nIt is.\n\n### What would close it\n\nA later commit.\n";

/// The location that carries the game design in `GAME_MANIFEST`.
const GAME_LOCATION: &str = "[locations.gdd]\ndescription = \"Test gdd records\"\n\
    path = \"game-design\"\nregisters = [\"game-design\"]\n\n";

/// The manifest of a project that declares an `opt-in` subject register at a location's own path,
/// per `design@model@home-at-the-carrier-path`: the layout a game project keeps its game design
/// in, one area per directory.
pub const GAME_MANIFEST: &str =
    "[project]\nhandbook = \"v1\"\nlegacy-records = true\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
    components = []\n\n\
    [locations.gdd]\ndescription = \"Test gdd records\"\n\
    path = \"game-design\"\nregisters = [\"game-design\"]\n\n\
    [registers.game-design]\nscope = \"opt-in\"\nshape = \"subject\"\ndir = \".\"\n\n\
    [walk]\nskip-dirs = []\nskip-files = []\n\n\
    [agents]\nharness = []\n";

/// The map of that project's game design, which lists its two areas.
pub const GAME_MAP: &str = "# Game design\n\nOne directory per area.\n\n\
    - `game-design-area@gdd@close-combat` — how a fight plays\n\
    - `game-design-area@gdd@war-economy` — what a fight costs\n";

/// The documents of that project's game design: two areas, each a map of its files, whose subjects
/// cite each other across areas.
pub const GAME_FILES: [(&str, &str); 7] = [
    ("knowledge-architect.toml", GAME_MANIFEST),
    ("game-design/README.md", GAME_MAP),
    (
        "game-design/close-combat/README.md",
        "# Combat\n\n- `game-design-area@gdd@close-combat/melee` — blades\n\
         - `game-design-area@gdd@close-combat/ranged` — bows\n",
    ),
    (
        "game-design/close-combat/melee.md",
        "# Melee\n\n## A sword swing takes 400 ms `subject:sword-swing`\n\n### Cost\n\n\
         It costs stamina, per `game-design@gdd@stamina-is-a-currency`.\n",
    ),
    (
        "game-design/close-combat/ranged.md",
        "# Ranged\n\n## Arrows drop with gravity `subject:arrow-drop`\n\n### Flight\n\n\
         Slower than `game-design@gdd@sword-swing`, in the area `game-design-area@gdd@close-combat`, \
         beside `path@gdd@close-combat/melee.md`.\n",
    ),
    (
        "game-design/war-economy/README.md",
        "# Economy\n\n- `game-design-area@gdd@war-economy/resources` — what is spent\n",
    ),
    (
        "game-design/war-economy/resources.md",
        "# Resources\n\n## Stamina is spent like a currency `subject:stamina-is-a-currency`\n\n\
         ### Spending\n\n\
         See `game-design@gdd@arrow-drop`, and every subject in `register@gdd@game-design`.\n",
    ),
];

/// The same game design attached to the root Component, at its docs/game-design/, with no location:
/// a copy of the `core` mock, staged.
pub fn attached_game_sandbox(tag: &str) -> Sandbox {
    let manifest = GAME_MANIFEST.replace(GAME_LOCATION, "").replace(
        "dir = \".\"\n",
        "dir = \"game-design\"\ncomponents = [\"core-mock\"]\n",
    );
    assert!(
        !manifest.contains("[locations.") && manifest.contains("components = [\"core-mock\"]"),
        "{manifest}"
    );
    let files: Vec<(String, String)> = GAME_FILES[1..]
        .iter()
        .map(|(rel, text)| {
            (
                format!("docs/{rel}"),
                text.replace("path@gdd@", "path@core-mock@docs/game-design/")
                    .replace("@gdd@", "@core-mock@"),
            )
        })
        .chain(std::iter::once((
            "knowledge-architect.toml".to_string(),
            manifest,
        )))
        .collect();
    let seeded: Vec<(&str, &str)> = files
        .iter()
        .map(|(rel, text)| (rel.as_str(), text.as_str()))
        .collect();
    Sandbox::seeded(tag, "core", &seeded)
}

/// A copy of the `core` mock holding that game design, its indexes generated, staged.
pub fn game_sandbox(tag: &str) -> Sandbox {
    let sandbox = Sandbox::seeded(tag, "core", &GAME_FILES);
    let (stdout, stderr, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    sandbox
}

/// The game sandbox with a second location, `zz` at aa-lore/, carrying the same subject register
/// at its own path, so one register keeps two homes; staged.
pub fn two_homes_sandbox(tag: &str) -> Sandbox {
    let sandbox = game_sandbox(tag);
    let manifest = GAME_MANIFEST.replace(
        "[registers.game-design]",
        "[locations.zz]\ndescription = \"Test zz records\"\npath = \"aa-lore\"\n\
         registers = [\"game-design\"]\n\n[registers.game-design]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write(
        "aa-lore/README.md",
        "# Lore\n\n- `game-design-area@zz@high-magic` — spells\n",
    );
    sandbox.write(
        "aa-lore/high-magic.md",
        "# Magic\n\n## A fireball costs mana `subject:fireball-cost`\n\n### Cost\n\nMana.\n",
    );
    sandbox.stage();
    sandbox
}

/// The game sandbox with a component-scoped subject register, `region`, at every Component's
/// docs/regions/, holding one area at the root; staged.
pub fn component_subject_sandbox(tag: &str) -> Sandbox {
    let sandbox = game_sandbox(tag);
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[registers.region]\nscope = \"component\"\nshape = \"subject\"\ndir = \"regions\"\n\n[walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write(
        "docs/regions/README.md",
        "# Regions\n\n- `region-area@core-mock@far-north` — the cold\n",
    );
    sandbox.write(
        "docs/regions/far-north.md",
        "# North\n\n## A path crosses it `subject:a-path`\n\n### Route\n\nOver the ice.\n",
    );
    sandbox.stage();
    sandbox
}
