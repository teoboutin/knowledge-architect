//! The handbook that a project generates from its own sources, also where the index and the working
//! tree differ.
mod support;
use std::fs;
use support::Sandbox;

const CONFIG: &str = ".knowledge-architect/handbook-src/methodology.toml";
const INTRO: &str = ".knowledge-architect/handbook-src/introduction.md";
const OLD: &str = ".knowledge-architect/handbook/methods/project/measure.md";
const NEW: &str = ".knowledge-architect/handbook/methods/project/observe.md";

fn declare(repo: &Sandbox, id: &str) {
    repo.write(CONFIG,&format!("version = 2\n[[method]]\nid = \"{id}\"\ndescription = \"Take measurements\"\nsource = \"procedure.md\"\n"));
}

fn fixture() -> Sandbox {
    let repo = Sandbox::new("edition", "minimal");
    repo.write(".knowledge-architect/handbook-src/project.md", "");
    repo.write(INTRO, "%% local notes\nInspect the apparatus.\n");
    repo.write(
        ".knowledge-architect/handbook-src/procedure.md",
        "# Measure\n",
    );
    declare(&repo, "measure");
    repo.stage();
    repo
}

fn ok(repo: &Sandbox, args: &[&str]) {
    let (out, err, code) = repo.run(args);
    assert_eq!(code, 0, "{args:?} {out}{err}");
}

#[test]
fn staged_rename_preserves_unstaged_edits() {
    let repo = fixture();
    ok(&repo, &["generate"]);
    ok(&repo, &["check"]);
    repo.stage();
    declare(&repo, "observe");
    repo.stage();
    declare(&repo, "measure");
    repo.write(OLD, "unstaged notes");
    ok(&repo, &["generate", "--staged"]);
    ok(&repo, &["check", "--staged"]);
    assert_eq!(
        fs::read_to_string(repo.path(OLD)).unwrap(),
        "unstaged notes"
    );
    assert!(!repo.path(NEW).exists());
    let show = |path: &str| {
        repo.git_command(&["show", &format!(":{path}")])
            .output()
            .unwrap()
    };
    assert!(!show(OLD).status.success());
    assert_eq!(show(NEW).stdout, b"# Measure\n");
    let staged = String::from_utf8(show("AGENTS.md").stdout).unwrap();
    assert!(staged.contains("project/observe") && !staged.contains("project/measure"));
    assert!(fs::read_to_string(repo.path("AGENTS.md"))
        .unwrap()
        .contains("project/measure"));
}

#[test]
fn invalid_source_blocks_publication_and_retirement() {
    let repo = fixture();
    ok(&repo, &["generate"]);
    let entry = fs::read(repo.path("AGENTS.md")).unwrap();
    let extra = ".knowledge-architect/handbook/old.md";
    repo.write(extra, "no notice");
    declare(&repo, "observe");
    repo.write(INTRO, "{{fragment:missing}}");
    for args in [&["generate"][..], &["check", "--fix"]] {
        let (out, err, code) = repo.run(args);
        assert!(
            code != 0 && format!("{out}{err}").contains("missing fragment"),
            "{out}{err}"
        );
        assert_eq!(fs::read(repo.path("AGENTS.md")).unwrap(), entry);
        assert!(repo.path(OLD).exists() && repo.path(extra).exists() && !repo.path(NEW).exists());
    }
    repo.write(INTRO, "");
    repo.stage();
    ok(&repo, &["check", "--fix"]);
    assert!(!repo.path(OLD).exists() && !repo.path(extra).exists() && repo.path(NEW).exists());
}

/// When a rewrite of history generates the files of a commit again, it must not replace the
/// handbook of an old commit by today's.
#[test]
fn historical_editions_are_not_rewritten() {
    let repo = fixture();
    ok(&repo, &["generate"]);
    repo.write(OLD, "Earlier edition");
    repo.stage();
    repo.git(&["commit", "-qm", "Record an earlier edition"]);
    let head = knowledge_architect_git::commit_of(&repo.dir, "HEAD").unwrap();
    let generated = knowledge_architect_check::commands::generated_files_of_commit(
        &repo.dir,
        &head,
        &[],
        &mut [],
    )
    .unwrap();
    assert!(!generated.iter().any(
        |(path, _)| path.starts_with(".knowledge-architect/handbook")
            || path == std::path::Path::new("AGENTS.md")
    ));
    assert_ne!(repo.run(&["check"]).2, 0);
}

#[test]
fn deleting_entry_and_source_does_not_cancel_ownership() {
    let repo = fixture();
    ok(&repo, &["generate"]);
    fs::remove_file(repo.path("AGENTS.md")).unwrap();
    fs::remove_file(repo.path(INTRO)).unwrap();
    repo.stage();
    for args in [&["check"][..], &["check", "--staged"]] {
        let (out, err, code) = repo.run(args);
        assert!(
            code != 0 && format!("{out}{err}").contains("introduction.md"),
            "{out}{err}"
        );
    }
}

#[test]
fn navigation_uses_the_published_position_and_staged_destinations() {
    let repo = fixture();
    repo.write(INTRO, "[guide](guide.md)\n");
    repo.write("guide.md", "# Local\n");
    repo.write(
        ".knowledge-architect/handbook-src/procedure.md",
        "[guide](../../../../guide.md)\n\n[review](handbook:methods/review.md)\n",
    );
    ok(&repo, &["generate"]);
    ok(&repo, &["check"]);
    repo.stage();
    repo.git(&["rm", "--cached", "-q", "--", "guide.md"]);
    for cmd in ["generate", "check"] {
        let (out, err, code) = repo.run(&[cmd, "--staged"]);
        assert_ne!(code, 0);
        assert!(
            format!("{out}{err}").contains("unresolved link"),
            "{out}{err}"
        );
    }
    ok(&repo, &["check"]);
}

/// AGENTS.md lists the goals of the tree it is generated for. A title can link to a document beside
/// the goals. That link would lead nowhere from the root, so only its text is kept.
#[test]
fn the_introduction_lists_the_goals_of_the_selected_tree() {
    let goals = "docs/goals.md";
    let repo = fixture();
    let entry = || fs::read_to_string(repo.path("AGENTS.md")).unwrap();
    // Not through `Sandbox::write`, which would publish AGENTS.md itself.
    let edit = |text: &str| fs::write(repo.path(goals), text).unwrap();
    edit("# Goals\n");
    ok(&repo, &["generate"]);
    assert!(entry().contains("recorded no goals yet"));
    edit("# Goals\n\n### Follow [the notes](design/README.md) `##follow-notes`\n");
    repo.stage();
    let (out, _, code) = repo.run(&["check"]);
    assert!(code == 1 && out.contains("AGENTS.md"), "{out}");
    edit("# Goals\n\n### Unstaged `##later-idea`\n");
    ok(&repo, &["generate", "--staged"]);
    let staged = repo
        .git_command(&["show", ":AGENTS.md"])
        .output()
        .unwrap()
        .stdout;
    let staged = String::from_utf8(staged).unwrap();
    assert!(
        staged.contains("- Follow the notes · `goal@follow-notes`")
            && !staged.contains("later-idea"),
        "{staged}"
    );
    // A goal without its id would be missing from the list, so nothing is written.
    let before = entry();
    edit("# Goals\n\n### Unnamed\n");
    let (out, err, code) = repo.run(&["generate"]);
    assert!(code != 0, "{out}{err}");
    assert_eq!(entry(), before);
}

/// Codex cuts the middle out of a result of more than about 40,000 bytes, and the reader may not
/// notice. A shell can add lines of its own. See `design@methodology@no-handbook-page-over-40000-bytes`.
#[test]
fn each_page_of_our_handbook_fits_in_one_read() {
    const LIMIT: usize = 39_500;
    let handbook = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.knowledge-architect/handbook");
    let mut directories = vec![handbook];
    let mut pages = 0;
    let mut too_long = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(&directory).expect("a directory of the handbook") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let bytes = fs::read(&path).expect("a page").len();
            pages += 1;
            if bytes > LIMIT {
                too_long.push(format!("{}: {bytes} bytes", path.display()));
            }
        }
    }
    assert!(pages > 20, "found only {pages} pages");
    assert!(too_long.is_empty(), "over {LIMIT} bytes: {too_long:#?}");
}
