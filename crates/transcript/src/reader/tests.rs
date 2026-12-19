use super::*;
use serde_json::json;

// A copy of the helper each package whose tests make a link holds, per
// `design@knowledge-architect@symlink-helper-home`, inside this module since xtask compiles this file
// by its path. No test skips where the machine refuses a link, per
// `design@knowledge-architect@no-skip-where-links-are-refused`.
/// Makes `link` a symbolic link to `target`, a directory or nothing yet. A relative target is written with
/// the system's separator, since Windows follows no link whose relative target holds `/`.
///
/// # Panics
///
/// Where the machine refuses the link.
#[track_caller]
fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.expect("a symbolic link");
}

/// A file read from these lines, as `File::read` parses them.
fn file(lines: &[&str]) -> File {
    File {
        path: PathBuf::from("t.jsonl"),
        lines: lines
            .iter()
            .map(|l| Raw::Json(serde_json::from_str(l).expect("a fixture line is JSON")))
            .collect(),
    }
}

/// The labels of every line of `lines`, in a top-level file or a subagent file.
fn labels(lines: &[&str], in_subagent: bool) -> Vec<String> {
    let file = file(lines);
    let mut inventory = Inventory::default();
    let mut ctx = Labelling {
        file: &file,
        name: "t.jsonl",
        in_subagent,
        inventory: &mut inventory,
        shell_inputs: HashSet::new(),
        commands: HashSet::new(),
    };
    let all: Vec<usize> = (0..file.lines.len()).collect();
    ctx.label(&all).iter().map(|e| e.label.display()).collect()
}

const INTERRUPT: &str = r#"{"type":"user","uuid":"a","message":{"content":[{"type":"text","text":"[Request interrupted by user]"}]}}"#;
const INTERRUPT_MORE: &str =
    r#"{"type":"user","uuid":"b","message":{"content":"[Request interrupted by user] and more"}}"#;
const SHELL_IN: &str =
    r#"{"type":"user","uuid":"c","message":{"content":"<bash-input>ls</bash-input>"}}"#;
const SHELL_OUT: &str = r#"{"type":"user","uuid":"d","parentUuid":"c","message":{"content":"<bash-stdout>x</bash-stdout>"}}"#;
const PASTED_OUT: &str = r#"{"type":"user","uuid":"e","parentUuid":"a","message":{"content":"<bash-stdout>pasted</bash-stdout>"}}"#;
const TYPED_TAG: &str = r#"{"type":"user","uuid":"f","origin":{"kind":"human"},"message":{"content":"<bash-input>typed</bash-input>"}}"#;

#[test]
fn an_interrupt_with_no_id_is_placed_by_its_whole_text_only() {
    assert_eq!(
        labels(&[INTERRUPT, INTERRUPT_MORE], false),
        ["owner-interrupt", "unlabelled"]
    );
    assert_eq!(
        labels(&[INTERRUPT, INTERRUPT_MORE], true),
        ["owner-interrupt", "dispatch"]
    );
}

#[test]
fn a_shell_tag_places_a_top_level_line_no_field_places_and_its_output_by_its_parent() {
    assert_eq!(
        labels(
            &[SHELL_IN, SHELL_OUT, INTERRUPT, PASTED_OUT, TYPED_TAG],
            false
        ),
        [
            "owner-shell",
            "injected shell-output",
            "owner-interrupt",
            "unlabelled",
            "owner"
        ]
    );
    assert_eq!(
        labels(&[SHELL_IN, SHELL_OUT], true),
        ["dispatch", "dispatch"]
    );
}

#[test]
fn a_text_row_reads_neither_a_line_its_fields_place_nor_a_text_with_space_around_it() {
    let typed = r#"{"type":"user","uuid":"g","origin":{"kind":"human"},"message":{"content":"[Request interrupted by user]"}}"#;
    let meta = r#"{"type":"user","uuid":"h","isMeta":true,"message":{"content":"[Request interrupted by user]"}}"#;
    let compact = r#"{"type":"user","uuid":"i","isCompactSummary":true,"message":{"content":"[Request interrupted by user]"}}"#;
    let spaced =
        r#"{"type":"user","uuid":"j","message":{"content":" [Request interrupted by user]\n"}}"#;
    let indented =
        r#"{"type":"user","uuid":"k","message":{"content":" <bash-input>ls</bash-input>"}}"#;
    assert_eq!(
        labels(&[typed, meta, compact, spaced, indented], false),
        [
            "owner",
            "injected meta",
            "injected compact-summary",
            "unlabelled",
            "unlabelled"
        ]
    );
    assert_eq!(labels(&[compact], true), ["injected compact-summary"]);
}

#[test]
fn a_command_s_parent_is_consumed_only_where_no_row_but_the_command_tag_places_it() {
    let command = |uuid: &str, parent: &str| {
        format!(
            r#"{{"type":"system","subtype":"local_command","uuid":"{uuid}","parentUuid":"{parent}","commandRun":{{"command":"clear","args":""}}}}"#
        )
    };
    let echo =
        r#"{"type":"user","uuid":"z","message":{"content":"<command-name>/clear</command-name>"}}"#;
    let (c1, c2, c3, c4) = (
        command("x1", "a"),
        command("x2", "c"),
        command("x3", "d"),
        command("x4", "z"),
    );
    let with_id =
        r#"{"type":"user","uuid":"y","interruptedMessageId":"m","message":{"content":"a stop"}}"#;
    let c5 = command("x5", "y");
    assert_eq!(
        labels(
            &[with_id, &c5, INTERRUPT, &c1, SHELL_IN, &c2, SHELL_OUT, &c3, echo, &c4],
            false
        ),
        [
            "owner-interrupt",
            "owner-command",
            "owner-interrupt",
            "owner-command",
            "owner-shell",
            "owner-command",
            "injected shell-output",
            "owner-command",
            "owner-command"
        ]
    );
}

/// The claim: the cut marker counts only on its own line, with or without the pointer, and
/// never inside a sentence that quotes it.
#[test]
fn the_cut_marker_is_read_on_its_own_line_only() {
    let found = |text: &str| -> Vec<(String, Option<String>)> {
        CUT_MARKER
            .captures_iter(text)
            .map(|c| (c[1].to_string(), c.get(2).map(|m| m.as_str().to_string())))
            .collect()
    };
    assert_eq!(
        found("head\n... (truncated 12 chars, full result in /a/b.output)</result>"),
        [("12".to_string(), Some("/a/b.output".to_string()))]
    );
    assert_eq!(
        found("head\n... (truncated 7 chars)"),
        [("7".to_string(), None)]
    );
    assert!(found(r#"it was cut ("truncated 138376 chars")"#).is_empty());
    assert!(found("head ... (truncated 7 chars)").is_empty());
}

/// The texts of every line of `lines`, in a top-level file, beside their labels.
fn labelled(lines: &[&str]) -> Vec<(String, String)> {
    let file = file(lines);
    let mut inventory = Inventory::default();
    let mut ctx = Labelling {
        file: &file,
        name: "t.jsonl",
        in_subagent: false,
        inventory: &mut inventory,
        shell_inputs: HashSet::new(),
        commands: HashSet::new(),
    };
    let all: Vec<usize> = (0..file.lines.len()).collect();
    ctx.label(&all)
        .iter()
        .map(|e| (e.label.display(), e.text.clone()))
        .collect()
}

const COMPACT: &str = r#"{"type":"user","uuid":"m1","message":{"content":"<command-name>/compact</command-name>\n<command-message>compact</command-message>\n<command-args>keep it short</command-args>"}}"#;
const COMPACTED: &str = r#"{"type":"user","uuid":"m2","parentUuid":"m1","message":{"content":"<local-command-stdout>Compacted </local-command-stdout>"}}"#;
const RESTART: &str = r#"{"type":"system","subtype":"local_command","uuid":"r1","content":"<command-name>/restart</command-name>\n<command-message>restart</command-message>\n<command-args></command-args>"}"#;
const RESTARTED: &str = r#"{"type":"system","subtype":"local_command","uuid":"r2","parentUuid":"r1","content":"<local-command-stdout>Successfully updated</local-command-stdout>"}"#;

/// The claim: a command the harness wrote with no `commandRun`, on a field-less `user` line or
/// a `local_command` line, is the owner's, named by its tags, and its output is injected; an
/// output tag on a line whose parent is no such command places nothing.
#[test]
fn a_command_with_no_command_run_is_named_by_its_tags() {
    let stray = r#"{"type":"user","uuid":"m3","parentUuid":"zz","message":{"content":"<local-command-stdout>pasted</local-command-stdout>"}}"#;
    let stray_system = r#"{"type":"system","subtype":"local_command","uuid":"r3","parentUuid":"zz","content":"<local-command-stdout>x</local-command-stdout>"}"#;
    let owned = |l: &str, t: &str| (l.to_string(), t.to_string());
    assert_eq!(
        labelled(&[COMPACT, COMPACTED, RESTART, RESTARTED, stray, stray_system]),
        [
            owned("owner-command", "/compact keep it short"),
            owned(
                "injected command-output",
                "<local-command-stdout>Compacted </local-command-stdout>"
            ),
            owned("owner-command", "/restart"),
            owned(
                "injected command-output",
                "<local-command-stdout>Successfully updated</local-command-stdout>"
            ),
            owned(
                "unlabelled",
                "<local-command-stdout>pasted</local-command-stdout>"
            ),
        ]
    );
    assert_eq!(
        labels(&[COMPACT, COMPACTED], true),
        ["dispatch", "dispatch"]
    );
}

/// The claim: a `<command-name>` line that a `commandRun` line names is that command's echo,
/// printed once, on a `user` line and on a `local_command` line alike.
#[test]
fn a_command_s_echo_named_by_its_command_run_line_prints_once() {
    let echo_system = r#"{"type":"system","subtype":"local_command","uuid":"e1","content":"<command-name>/remote-control</command-name>\n<command-args></command-args>"}"#;
    let run = r#"{"type":"system","subtype":"local_command","uuid":"e2","parentUuid":"e1","commandRun":{"command":"remote-control","args":""},"content":"<local-command-stdout></local-command-stdout>"}"#;
    let echo_user = r#"{"type":"user","uuid":"e3","message":{"content":"<command-name>/clear</command-name>"}}"#;
    let run_clear = r#"{"type":"system","subtype":"local_command","uuid":"e4","parentUuid":"e3","commandRun":{"command":"clear","args":""}}"#;
    assert_eq!(
        labels(&[echo_system, run, echo_user, run_clear], false),
        ["owner-command", "owner-command"]
    );
}

/// The claim: a cut is read in a line its fields label injected or tool, with its file and line,
/// its count and its pointer, and never in the output of a command the owner ran, which a text
/// row places.
#[test]
fn a_cut_is_read_only_in_a_line_its_fields_label_injected_or_tool() {
    let notice = r#"{"type":"user","uuid":"n1","origin":{"kind":"task-notification"},"message":{"content":"<task-notification><result>report\n... (truncated 12 chars, full result in /t/w.output)</result>\n<usage>summary</usage>\n</task-notification>"}}"#;
    let result = r#"{"type":"user","uuid":"n2","parentUuid":"n1","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"r\n... (truncated 7 chars)"}]}}"#;
    let shell = r#"{"type":"user","uuid":"n3","parentUuid":"n2","message":{"content":"<bash-input>cat x</bash-input>"}}"#;
    let printed = r#"{"type":"user","uuid":"n4","parentUuid":"n3","message":{"content":"<bash-stdout>head\n... (truncated 9 chars)</bash-stdout>"}}"#;
    let file = file(&[
        notice,
        result,
        shell,
        printed,
        RESTART,
        RESTARTED
            .replace("Successfully updated", "x\\n... (truncated 4 chars)")
            .as_str(),
        COMPACT,
        COMPACTED
            .replace("Compacted ", "x\\n... (truncated 5 chars)")
            .as_str(),
    ]);
    let mut inventory = Inventory::default();
    let mut ctx = Labelling {
        file: &file,
        name: "t.jsonl",
        in_subagent: false,
        inventory: &mut inventory,
        shell_inputs: HashSet::new(),
        commands: HashSet::new(),
    };
    let all: Vec<usize> = (0..file.lines.len()).collect();
    let entries = ctx.label(&all);
    let cuts: Vec<_> = entries.iter().flat_map(|e| &e.cuts).collect();
    assert_eq!(cuts.len(), 2);
    assert_eq!(cuts[0].at, "t.jsonl:1");
    assert!(
        matches!(&cuts[0].evidence,CutEvidence::Marker{chars,whole_in:Some(path)} if chars=="12" && path=="/t/w.output")
    );
    assert_eq!(cuts[1].at, "t.jsonl:2");
    assert!(matches!(cuts[1].evidence, CutEvidence::Uncertain));
}

/// The claim: a handle names one session, so two `sessionId`s sharing their first 8 characters,
/// one of them cut twice, give three handles.
#[test]
fn two_session_ids_sharing_a_prefix_give_distinct_handles() {
    let line = |uuid: &str, parent: &str, id: &str| {
        format!(
            r#"{{"type":"user","uuid":"{uuid}","parentUuid":{parent},"sessionId":"{id}","origin":{{"kind":"human"}},"message":{{"content":"hi"}}}}"#
        )
    };
    let a = "9a9a9a9a-0000-0000-0000-000000000020";
    let b = "9a9a9a9a-0000-0000-0000-000000000021";
    let first = file(&[&line("a1", "null", a), &line("a2", "null", a)]);
    let second = file(&[&line("b1", "null", b)]);
    let corpus = Corpus::of_files(Path::new("."), vec![first, second]);
    let handles: Vec<&str> = corpus.sessions.iter().map(|s| s.handle.as_str()).collect();
    assert_eq!(handles, ["9a9a9a9a", "9a9a9a9a#2", "9a9a9a9a#3"]);
    // A `sessionId` that holds `#` takes a handle another would be numbered to.
    let hashed = file(&[&line("c1", "null", "ab#2")]);
    let plain = file(&[&line("d1", "null", "ab"), &line("d2", "null", "ab")]);
    let corpus = Corpus::of_files(Path::new("."), vec![hashed, plain]);
    let handles: Vec<&str> = corpus.sessions.iter().map(|s| s.handle.as_str()).collect();
    assert_eq!(handles, ["ab#2", "ab", "ab#3"]);
}

/// The values a labelling of `lines` reports, in a top-level file or a subagent file.
fn reported(lines: &[&str], in_subagent: bool) -> Vec<(String, String)> {
    let file = file(lines);
    let mut inventory = Inventory::default();
    let mut ctx = Labelling {
        file: &file,
        name: "t.jsonl",
        in_subagent,
        inventory: &mut inventory,
        shell_inputs: HashSet::new(),
        commands: HashSet::new(),
    };
    let all: Vec<usize> = (0..file.lines.len()).collect();
    ctx.label(&all);
    inventory.unknown.keys().cloned().collect()
}

/// The claim: a `local_command` line with no `commandRun` that prints nothing is reported, and
/// one that prints, a command named by its tag or its output, or an echo, is not: the output of
/// an echo, of a line the owner typed, or of a subagent's command, and a subagent's command
/// itself, are each reported.
#[test]
fn a_local_command_line_that_prints_nothing_is_reported() {
    let gap = vec![(
        "system local_command shape".to_string(),
        "no commandRun".to_string(),
    )];
    assert!(reported(&[RESTART, RESTARTED, COMPACT, COMPACTED], false).is_empty());
    let unknown = r#"{"type":"system","subtype":"local_command","uuid":"u1","content":"<something-else>x</something-else>"}"#;
    let stray = r#"{"type":"system","subtype":"local_command","uuid":"u2","parentUuid":"zz","content":"<local-command-stdout>x</local-command-stdout>"}"#;
    assert_eq!(reported(&[unknown], false), gap);
    assert_eq!(reported(&[stray], false), gap);
    let echo = r#"{"type":"user","uuid":"e3","message":{"content":"<command-name>/clear</command-name>"}}"#;
    let run = r#"{"type":"system","subtype":"local_command","uuid":"e4","parentUuid":"e3","commandRun":{"command":"clear","args":""}}"#;
    let of_echo = r#"{"type":"system","subtype":"local_command","uuid":"e5","parentUuid":"e3","content":"<local-command-stdout>OUT</local-command-stdout>"}"#;
    assert!(reported(&[echo, run], false).is_empty());
    assert_eq!(reported(&[echo, run, of_echo], false), gap);
    let typed = r#"{"type":"user","uuid":"t1","origin":{"kind":"human"},"message":{"content":"<command-name>/y</command-name>"}}"#;
    let of_typed = r#"{"type":"system","subtype":"local_command","uuid":"t2","parentUuid":"t1","content":"<local-command-stdout>OUT</local-command-stdout>"}"#;
    assert_eq!(reported(&[typed, of_typed], false), gap);
    let of_dispatch = r#"{"type":"system","subtype":"local_command","uuid":"m9","parentUuid":"m1","content":"<local-command-stdout>OUT</local-command-stdout>"}"#;
    assert_eq!(reported(&[COMPACT, of_dispatch], true), gap);
    assert_eq!(reported(&[RESTART], true), gap);
}

const PARENT: &str =
    r#"{"type":"user","uuid":"p1","origin":{"kind":"human"},"message":{"content":"hi"}}"#;
const CHAIN: &str = r#"{"type":"assistant","uuid":"f1","timestamp":"2026-01-01T00:00:00Z","message":{"content":[]}}"#;

fn fork_text(head: &str) -> Option<String> {
    let parent = file(&[PARENT, PARENT.replace("p1", "p2").as_str()]);
    let later = CHAIN.replace("2026-01-01", "2026-01-02");
    fork_context(&file(&[head, CHAIN, later.as_str()]), &parent).map(|e| {
        assert_eq!((e.line, e.timestamp.as_str()), (1, "2026-01-01T00:00:00Z"));
        e.text
    })
}

#[test]
fn a_fork_line_names_the_parent_line_it_inherits_up_to() {
    let found = r#"{"type":"fork-context-ref","parentLastUuid":"p2","contextLength":3}"#;
    assert_eq!(
        fork_text(found).as_deref(),
        Some("a fork: it inherits its parent's context up to L2 (contextLength 3)")
    );
    let missing = r#"{"type":"fork-context-ref","parentLastUuid":"zz"}"#;
    assert_eq!(
        fork_text(missing).as_deref(),
        Some("a fork: it inherits its parent's context up to the line \"zz\", which the parent's file does not hold")
    );
    let empty = r#"{"type":"fork-context-ref","parentLastUuid":"","contextLength":3}"#;
    assert_eq!(
        fork_text(empty),
        fork_text(r#"{"type":"fork-context-ref","contextLength":3}"#)
    );
    let unnamed = r#"{"type":"fork-context-ref","contextLength":3}"#;
    assert_eq!(
        fork_text(unnamed).as_deref(),
        Some("a fork: it inherits its parent's context up to a line it does not name (contextLength 3)")
    );
    assert!(fork_context(&file(&[CHAIN]), &file(&[PARENT])).is_none());
}

/// The claim: a `system` line of subtype `api_error` raises no note in the survey, where a
/// subtype outside the list does. Mutation checked: `"api_error",` removed from
/// `KNOWN_SYSTEM_SUBTYPES`, caught.
#[test]
fn the_survey_notes_no_api_error_system_line() {
    let retried = r#"{"type":"system","subtype":"api_error","uuid":"x1","level":"error","error":{},"retryAttempt":1,"maxRetries":10,"retryInMs":500}"#;
    let mut inventory = Inventory::default();
    inventory.survey(&file(&[retried]), "t", false);
    assert!(inventory.unknown.is_empty(), "{:?}", inventory.unknown);
    let other = retried.replace("api_error", "api_other");
    inventory.survey(&file(&[other.as_str()]), "t", false);
    assert_eq!(
        inventory.unknown.keys().cloned().collect::<Vec<_>>(),
        [("system subtype".to_string(), "api_other".to_string())]
    );
}

#[test]
fn the_survey_reports_a_fork_line_with_no_parent_line_or_outside_a_subagent_file() {
    let line = r#"{"type":"fork-context-ref","contextLength":3}"#;
    let mut sub = Inventory::default();
    sub.survey(&file(&[line]), "s", true);
    let mut top = Inventory::default();
    top.survey(&file(&[line]), "t", false);
    let keys = |i: &Inventory| i.unknown.keys().cloned().collect::<Vec<_>>();
    let good = r#"{"type":"fork-context-ref","parentLastUuid":"p","contextLength":3}"#;
    let empty = r#"{"type":"fork-context-ref","parentLastUuid":"","contextLength":3}"#;
    let odd = r#"{"type":"fork-context-ref","parentLastUuid":"p","contextLength":"3"}"#;
    let mut more = Inventory::default();
    more.survey(&file(&[good, good]), "a", true);
    more.survey(&file(&[empty]), "b", true);
    more.survey(&file(&[odd]), "c", true);
    assert_eq!(
        keys(&more),
        [
            (
                "fork-context-ref place".to_string(),
                "not the first in its file".to_string()
            ),
            (
                "fork-context-ref shape".to_string(),
                "contextLength not a count".to_string()
            ),
            (
                "fork-context-ref shape".to_string(),
                "no parentLastUuid".to_string()
            ),
        ]
    );
    assert_eq!(
        keys(&sub),
        [(
            "fork-context-ref shape".to_string(),
            "no parentLastUuid".to_string()
        )]
    );
    assert_eq!(
        keys(&top),
        [(
            "fork-context-ref place".to_string(),
            "outside a subagent file".to_string()
        )]
    );
}

/// The claim: a line of the owner's, the agent's or a dispatch's, and a line no row placed, is
/// never cut, and an injected or a tool text is. Mutations checked in `Label::never_cut`: each
/// of `Label::Owner`, `Label::OwnerQueued`, `Label::OwnerCommand` and `Label::OwnerInterrupt`
/// removed from its list; each caught.
#[test]
fn only_an_injected_or_a_tool_text_is_cut() {
    for label in [
        Label::Owner,
        Label::OwnerAnswer,
        Label::OwnerQueued,
        Label::OwnerCommand,
        Label::OwnerInterrupt,
        Label::OwnerShell,
        Label::Agent,
        Label::Dispatch,
        Label::Unlabelled,
    ] {
        assert!(label.never_cut(), "{label:?}");
    }
    for label in [
        Label::Injected("meta".to_string()),
        Label::Tool("Bash".to_string(), ToolEvent::Call),
    ] {
        assert!(!label.never_cut(), "{label:?}");
    }
}

/// A scratch directory of its own under the system's temporary directory, removed when dropped.
fn scratch_dir(tag: &str) -> tempfile::TempDir {
    tempfile::TempDir::with_prefix(format!("klarch-reader-{tag}-")).expect("a scratch directory")
}

/// The claim: a root handed in through a symbolic link names the sessions that ran in the
/// directory it reaches, since the roots are canonicalised as the `cwd` is, per
/// `design@transcript@transcript-directory-resolution`. `klarch` hands in a root found from its
/// working directory, which the system gives with its links resolved, so a caller of the
/// library's `transcript` alone reaches the case, which hands its roots to `project_files`.
/// This test calls `project_files`, since `transcript` reads the transcript directory from the
/// environment. Mutation
/// checked in `project_files`: `.map(|r| r.canonicalize().unwrap_or_else(|_| r.clone()))` made
/// `.map(|r| r.clone())`; caught.
#[test]
fn a_root_through_a_symlink_names_the_sessions_of_the_directory_it_reaches() {
    let scratch = scratch_dir("root-link");
    let real = scratch.path().join("real");
    std::fs::create_dir_all(&real).expect("the project's directory");
    let link = scratch.path().join("link");
    link_dir(&real, &link);
    let projects = scratch.path().join("projects");
    std::fs::create_dir_all(projects.join("-real")).expect("a project directory");
    let line = json!({
        "type": "user",
        "uuid": "r1",
        "sessionId": "r1",
        "cwd": real.display().to_string(),
        "message": {"content": "hi"},
    });
    let session = projects.join("-real/r1.jsonl");
    std::fs::write(&session, format!("{line}\n")).expect("a transcript");
    let found = project_files(&projects, Some(&[link])).expect("the directory reads");
    assert_eq!(found.files, [session]);
}

/// The claim: a `projects` under the configuration directory that is no directory is refused
/// as such, a missing one as unreadable, and a directory is taken. Mutation checked in
/// `projects_dir`: `Ok(meta) if meta.is_dir() => Ok(dir),` made `Ok(_meta) if true => Ok(dir),`;
/// caught.
#[test]
fn a_projects_that_is_no_directory_is_refused_as_such() {
    let scratch = scratch_dir("projects-file");
    let file = scratch.path().join("file");
    std::fs::create_dir_all(&file).expect("a configuration directory");
    std::fs::write(file.join("projects"), "").expect("a file named projects");
    let err = projects_dir(&file).expect_err("a file is refused");
    assert!(err.ends_with("projects is not a directory"), "{err}");
    let missing = scratch.path().join("missing");
    let err = projects_dir(&missing).expect_err("a missing directory is refused");
    assert!(
        err.starts_with("cannot read the transcript directory"),
        "{err}"
    );
    let dir = scratch.path().join("dir");
    std::fs::create_dir_all(dir.join("projects")).expect("a projects directory");
    assert_eq!(projects_dir(&dir), Ok(dir.join("projects")));
}

/// The claim: a nested agent whose file sorts before that of the agent that dispatched it goes
/// to the session that holds its dispatcher's call, where its `sessionId` holds several
/// sessions: a later pass places it once its dispatcher is placed, per
/// `design@transcript@subagent-file-attached-to-its-dispatcher`. Mutation checked in
/// `attach_subagents`: `if pending.is_empty() || !progress {` made `if true {`; caught.
#[test]
fn a_nested_agent_placed_after_its_dispatcher_goes_to_its_dispatcher_s_session() {
    let scratch = scratch_dir("nested-agent");
    let id = "abcd0000-0000-0000-0000-000000000001";
    let top = scratch.path().join(format!("{id}.jsonl"));
    let subagents = scratch.path().join(id).join("subagents");
    std::fs::create_dir_all(&subagents).expect("a subagents directory");
    let lines = |lines: &[Value]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    let owner = |uuid: &str, time: &str, text: &str| {
        json!({"type": "user", "uuid": uuid, "parentUuid": null, "sessionId": id,
            "timestamp": time, "message": {"content": text}, "origin": {"kind": "human"}})
    };
    let call = |uuid: &str, parent: &str, time: &str, call: &str| {
        json!({"type": "assistant", "uuid": uuid, "parentUuid": parent, "sessionId": id,
            "timestamp": time, "message": {"content": [
                {"type": "tool_use", "id": call, "name": "Agent", "input": {}}]}})
    };
    let brief = |uuid: &str, time: &str| {
        json!({"type": "user", "uuid": uuid, "parentUuid": null, "sessionId": id,
            "timestamp": time, "message": {"content": "a brief"}})
    };
    // Two roots under one `sessionId` cut two sessions; the first dispatches `b` by `T1`, and
    // `b` dispatches `a` by `T3`; `agent-a` sorts before `agent-b`, so the first pass finds no
    // owner of `T3`.
    let files = [
        (
            top.clone(),
            lines(&[
                owner("u1", "2026-03-01T10:00:00.000Z", "first root"),
                call("u2", "u1", "2026-03-01T10:00:01.000Z", "T1"),
                owner("u3", "2026-03-01T11:00:00.000Z", "second root"),
                call("u4", "u3", "2026-03-01T11:00:01.000Z", "T2"),
            ]),
        ),
        (
            subagents.join("agent-b.jsonl"),
            lines(&[
                brief("b1", "2026-03-01T10:00:02.000Z"),
                call("b2", "b1", "2026-03-01T10:00:03.000Z", "T3"),
            ]),
        ),
        (
            subagents.join("agent-b.meta.json"),
            r#"{"toolUseId":"T1"}"#.to_string(),
        ),
        (
            subagents.join("agent-a.jsonl"),
            lines(&[brief("a1", "2026-03-01T10:00:04.000Z")]),
        ),
        (
            subagents.join("agent-a.meta.json"),
            r#"{"toolUseId":"T3"}"#.to_string(),
        ),
    ];
    for (path, text) in files {
        std::fs::write(path, text).expect("a transcript file");
    }
    let corpus = Corpus::read(scratch.path(), &[top], true).expect("the files read");
    let placed: Vec<Vec<&str>> = corpus
        .sessions
        .iter()
        .map(|s| {
            let mut ids: Vec<&str> = s.subagents.iter().map(|a| a.agent_id.as_str()).collect();
            ids.sort_unstable();
            ids
        })
        .collect();
    assert_eq!(placed, [vec!["a", "b"], vec![]]);
}

/// The claim: every value the reader knows, of each set it reads against, is surveyed without a
/// note, so a classed value no fixture holds is never reported as unrecognised, per
/// `design@transcript@transcript-format-tolerated-and-reported`. The values are written here
/// rather than read from the constants, so a value removed from a set fails. Mutations checked:
/// `"api-request",` removed from `KNOWN_METADATA_TYPES`, `"scheduled_task_fire",` from
/// `KNOWN_SYSTEM_SUBTYPES`, `"total_tokens_reminder",` from `KNOWN_ATTACHMENT_TYPES`,
/// `"coordinator"` from `KNOWN_ORIGIN_KINDS`, `"thinking"` from `KNOWN_ASSISTANT_ITEMS`, and each
/// of `"agent-name"`, `"custom-title"`, `"data-flow-records"`, `"derived-from"`,
/// `"plan_mode_exit"`, `"pdf_reference"`, `"api-request-route"`, `"data-flow-incomplete"`,
/// `"relocated"`, `"worktree-state"`, `"dynamic_skill"`, `"workflow_size_guideline_change"` and
/// `"session_cron_carry"` from its set; each caught.
#[test]
fn every_known_value_is_surveyed_without_a_note() {
    let mut lines: Vec<String> = Vec::new();
    for kind in [
        "api-request",
        "api-request-blob",
        "api-request-shape",
        "last-prompt",
        "atis-latch",
        "mode",
        "permission-mode",
        "ai-title",
        "queue-operation",
        "call-started",
        "pr-link",
        "file-history-delta",
        "file-history-snapshot",
        "cost-state",
        "artifact-autoreact-ledger",
        "artifact-comment-monitor",
        "frame-link",
        "bridge-session",
        "tools-used",
        "session-owner",
        "agent-name",
        "custom-title",
        "data-flow-records",
        "derived-from",
        "api-request-route",
        "data-flow-incomplete",
        "relocated",
        "worktree-state",
    ] {
        lines.push(json!({ "type": kind }).to_string());
    }
    for subtype in [
        "turn_duration",
        "compact_boundary",
        "scheduled_task_fire",
        "informational",
        "local_command",
        "model_refusal_no_fallback",
        "bridge_status",
        "stop_hook_summary",
        "api_error",
    ] {
        lines.push(json!({ "type": "system", "subtype": subtype }).to_string());
    }
    for attachment in [
        "total_tokens_reminder",
        "deferred_tools_record",
        "prompt_snapshot",
        "environment",
        "date",
        "instructions",
        "model",
        "session_context",
        "credential_org",
        "mcp_instructions_delta",
        "remote_session_change",
        "skill_listing",
        "auto_mode",
        "silent_turn_reminder",
        "deferred_tools_delta",
        "agent_listing_delta",
        "edited_text_file",
        "nested_memory",
        "command_permissions",
        "read_truncation_notice",
        "structured_output",
        "hook_success",
        "hook_additional_context",
        "file",
        "task_status",
        "compact_file_reference",
        "invoked_skills",
        "hook_system_message",
        "thinking_drop",
        "task_reminder",
        "plan_mode_exit",
        "pdf_reference",
        "dynamic_skill",
        "workflow_size_guideline_change",
        "session_cron_carry",
        "agent_ask_notice",
        "critical_system_reminder",
    ] {
        lines.push(
            json!({ "type": "attachment", "attachment": { "type": attachment } }).to_string(),
        );
    }
    // `queued_command` is read, so it holds the prompt and the origin it is read for.
    lines.push(
        json!({
            "type": "attachment",
            "attachment": {
                "type": "queued_command",
                "prompt": "typed while busy",
                "origin": { "kind": "human" },
            },
        })
        .to_string(),
    );
    for kind in ["human", "peer", "task-notification", "coordinator"] {
        lines.push(
            json!({ "type": "user", "origin": { "kind": kind }, "message": { "content": "x" } })
                .to_string(),
        );
    }
    lines.push(
        json!({
            "type": "user",
            "message": { "content": [
                { "type": "text", "text": "x" },
                { "type": "tool_result", "tool_use_id": "t1", "content": "y" },
                { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "iVBO" } },
            ] },
        })
        .to_string(),
    );
    lines.push(
        json!({
            "type": "assistant",
            "message": { "content": [
                { "type": "text", "text": "x" },
                { "type": "tool_use", "id": "t1", "name": "Bash", "input": {} },
                { "type": "thinking", "thinking": "z" },
            ] },
        })
        .to_string(),
    );
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut inventory = Inventory::default();
    inventory.survey(&file(&lines), "t", false);
    assert!(inventory.unknown.is_empty(), "{:?}", inventory.unknown);
}

/// The claim: a queued command that carries no `origin` and no `isMeta` is a task's notification
/// where its `commandMode` says so, and stays unlabelled otherwise. Mutation checked: the row's
/// `Some("task-notification")` made `Some("prompt")`; caught.
#[test]
fn a_queued_command_with_no_origin_is_placed_by_its_command_mode() {
    let queued = |mode: &str| {
        json!({
            "type": "attachment",
            "attachment": {
                "type": "queued_command",
                "prompt": "<task-notification>done</task-notification>",
                "commandMode": mode,
            },
        })
        .to_string()
    };
    let (notification, prompt) = (queued("task-notification"), queued("prompt"));
    assert_eq!(
        labels(&[&notification, &prompt], false),
        ["injected task-notification", "unlabelled"]
    );
}

/// Replace the selected file after handle resolution. Its original
/// ordinal still names the same text. Mutation probe reads the changed
/// file again while focusing.
#[test]
fn focus_preserves_the_resolved_bytes() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("two.jsonl");
    let row = |id: &str| {
        json!({"type":"user","uuid":id,"sessionId":id,"parentUuid":null,
        "message":{"content":id},"origin":{"kind":"human"}})
        .to_string()
    };
    std::fs::write(&path, format!("{}\n{}", row("one"), row("two"))).unwrap();
    let index = Corpus::read(scratch.path(), std::slice::from_ref(&path), false).unwrap();
    let ordinal = index.sessions[1].ordinal;
    std::fs::write(&path, row("replacement")).unwrap();
    let focused = index.focus(1, false).unwrap();
    assert_eq!(focused.sessions[ordinal].entries[0].text, "two");
}

/// A headless SDK prompt stays attributable only to its channel, even
/// when it mimics owner input. A partial marker remains a finding.
/// Mutation probe accepts either field as a complete SDK identification.
#[test]
fn sdk_input_does_not_grant_authority() {
    let prompt =
        json!({"type":"user","uuid":"p","sessionId":"s","turnOrigin":"sdk","promptSource":"sdk",
        "message":{"content":"[Request interrupted by user]"}})
        .to_string();
    let partial =
        json!({"type":"user","uuid":"q","sessionId":"s","parentUuid":"p","turnOrigin":"sdk",
        "message":{"content":"<bash-input>quoted</bash-input>"}})
        .to_string();
    let corpus = Corpus::of_files(Path::new("."), vec![file(&[&prompt, &partial])]);
    let entries = &corpus.sessions[0].entries;
    assert_eq!(entries[0].label, Label::Unattributed);
    assert_eq!(entries[1].label, Label::Unlabelled);
    assert!(entries.iter().all(|e| !e.label.owner_typed()));
    assert_eq!(corpus.inventory.unlabelled, 1);
}
