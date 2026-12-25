use super::*;
use serde_json::json;

// Each package that makes a link in its tests has a copy of this helper, per
// `design@knowledge-architect@platform-skips`. This one is inside the module, since the maintenance
// tool compiles this file too.
/// Make `link` a symbolic link to the directory `target`, which need not exist yet. The target is
/// put together again from its components, since Windows follows no relative link that holds a `/`.
#[track_caller]
pub(crate) fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.expect("a symbolic link");
}

fn file(lines: &[&str]) -> File {
    File {
        path: PathBuf::from("t.jsonl"),
        lines: lines
            .iter()
            .map(|l| Raw::Json(serde_json::from_str(l).expect("a fixture line is JSON")))
            .collect(),
    }
}

/// The labels of these lines, in a main file or in an agent's.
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

/// Agents quote the mark in their sentences, and that is no cut.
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

/// The label and the text of these lines, in a main file.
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

/// Without `commandRun` the tags tell a command and its output, or `submitUuid` the command. An output tag on a line that
/// follows no command may have been pasted.
#[test]
fn a_command_with_no_command_run_is_named_by_its_tags() {
    let refused = r#"{"type":"system","subtype":"local_command","uuid":"x1","submitUuid":"s","content":"/exit"}"#;
    let refusal = r#"{"type":"system","subtype":"local_command","uuid":"x2","parentUuid":"x1","content":"<local-command-stdout>no /exit here</local-command-stdout>"}"#;
    let stray = r#"{"type":"user","uuid":"m3","parentUuid":"zz","message":{"content":"<local-command-stdout>pasted</local-command-stdout>"}}"#;
    let stray_system = r#"{"type":"system","subtype":"local_command","uuid":"r3","parentUuid":"zz","content":"<local-command-stdout>x</local-command-stdout>"}"#;
    let owned = |l: &str, t: &str| (l.to_string(), t.to_string());
    assert_eq!(
        labelled(&[
            COMPACT,
            COMPACTED,
            RESTART,
            RESTARTED,
            refused,
            refusal,
            stray,
            stray_system
        ]),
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
            owned("owner-command", "/exit"),
            owned(
                "injected command-output",
                "<local-command-stdout>no /exit here</local-command-stdout>"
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

/// Some commands are written twice, as an echo and with `commandRun`. Printed twice, they would
/// look like two.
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

/// The owner's own command can print any text, so its output is not looked at. The second result
/// names no known tool, so its cut stays uncertain.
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

/// Two sessions with one handle could not be told apart. Ids that begin alike lead there, and so
/// does a file that is cut in two.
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
    // An id that holds `#` can take the handle that another session would get.
    let hashed = file(&[&line("c1", "null", "ab#2")]);
    let plain = file(&[&line("d1", "null", "ab"), &line("d2", "null", "ab")]);
    let corpus = Corpus::of_files(Path::new("."), vec![hashed, plain]);
    let handles: Vec<&str> = corpus.sessions.iter().map(|s| s.handle.as_str()).collect();
    assert_eq!(handles, ["ab#2", "ab", "ab#3"]);
}

/// What the labelling of these lines reports, in a main file or in an agent's.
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

/// The survey knows this subtype, so a line of it that prints nothing would be lost in silence.
/// Each line reported here lacks a known tag, a parent that is such a command, or a place where the
/// owner types.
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
    // `submitUuid` and the slash together mark a refused command. Either alone does not.
    let unsent = r#"{"type":"system","subtype":"local_command","uuid":"u3","content":"/exit"}"#;
    let no_slash = r#"{"type":"system","subtype":"local_command","uuid":"u4","submitUuid":"s","content":"exit"}"#;
    assert_eq!(reported(&[unsent], false), gap);
    assert_eq!(reported(&[no_slash], false), gap);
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

/// What a person or an agent said must never be shortened.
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

/// A scratch directory, removed when dropped.
fn scratch_dir(tag: &str) -> tempfile::TempDir {
    tempfile::TempDir::with_prefix(format!("klarch-reader-{tag}-")).expect("a scratch directory")
}

/// The sessions of a project have to be found if the root or the recorded `cwd` goes through a link,
/// and also once the directory of the session is gone, as a worktree is after its merge.
#[test]
fn a_session_of_a_removed_directory_is_found_through_a_link() {
    let scratch = scratch_dir("root-link");
    let real = scratch.path().join("real");
    for dir in [&real, &scratch.path().join("real-other")] {
        std::fs::create_dir_all(dir).expect("a project's directory");
    }
    let link = scratch.path().join("link");
    link_dir(&real, &link);
    let projects = scratch.path().join("projects/-p");
    std::fs::create_dir_all(&projects).expect("a project directory");
    let session = |name: &str, cwd: PathBuf| {
        let line = json!({"type": "user", "uuid": name, "sessionId": name, "cwd": cwd});
        let path = projects.join(format!("{name}.jsonl"));
        std::fs::write(&path, format!("{line}\n")).expect("a transcript");
        path
    };
    let inside = [
        session("a", real.clone()),
        session("b", real.join("gone")),
        session("c", link.join("gone")),
        session("d", scratch.path().join("real-other/../real")),
    ];
    session("e", scratch.path().join("real-other/gone"));
    session("f", real.join("../real-other"));
    session("g", real.join("gone/../../real-other"));
    for root in [real, link] {
        let found = project_files(&scratch.path().join("projects"), Some(&[root]));
        assert_eq!(found.expect("the directory reads").files, inside);
    }
}

/// The message has to tell a `projects` that is a file from a missing one.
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

/// `agent-b` started `agent-a`, whose file sorts first. Placed in a single pass, `a` would go to
/// the last session, which is the wrong one.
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
    // Both sessions have the same id. The first started `b` by the call `T1`, and `b` started `a`
    // by `T3`.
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
    let corpus = Corpus::read(scratch.path(), &[top], Children::All);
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

/// Some notifications have no `origin`. Any other queued command without one stays unlabelled,
/// since the owner may have typed it.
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

/// The file can change between choosing a session and printing it. What was chosen has to be
/// printed.
#[test]
fn focus_preserves_the_resolved_bytes() {
    let scratch = tempfile::TempDir::with_prefix("klarch-transcript-").unwrap();
    let path = scratch.path().join("two.jsonl");
    let row = |id: &str| {
        json!({"type":"user","uuid":id,"sessionId":id,"parentUuid":null,
        "message":{"content":id},"origin":{"kind":"human"}})
        .to_string()
    };
    std::fs::write(&path, format!("{}\n{}", row("one"), row("two"))).unwrap();
    let index = Corpus::read(scratch.path(), std::slice::from_ref(&path), Children::Skip);
    let ordinal = index.sessions[1].ordinal;
    std::fs::write(&path, row("replacement")).unwrap();
    let focused = index.focus(1, Children::Skip).unwrap();
    assert_eq!(focused.sessions[ordinal].entries[0].text, "two");
}

/// A program can send the exact words of an interrupt or a shell command. They must not pass for
/// the owner's.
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

/// Errors of the API and other notices come from the harness, in the shape of the agent's words.
/// The reader once quoted the agent as saying that it had hit a limit.
#[test]
fn a_notice_of_the_harness_is_not_the_agent_s_word() {
    let line = |model: &str, error: bool| {
        json!({"type":"assistant","uuid":format!("{model}{error}"),"isApiErrorMessage":error,
        "message":{"model":model,"content":[{"type":"text","text":"words"}]}})
        .to_string()
    };
    assert_eq!(
        labels(
            &[
                &line("<synthetic>", true),
                &line("<synthetic>", false),
                &line("claude-x", false)
            ],
            false
        ),
        ["injected api-error", "injected harness-notice", "agent"]
    );
}

/// The harness copies the owner's messages to agents under an origin it calls unclassified. Only
/// the mark of a copy tells such a line from one of unknown author.
#[test]
fn a_message_copied_to_an_agent_is_no_unknown_author() {
    let queued = |copied: bool| {
        let mut line = json!({"type":"attachment","attachment":{"type":"queued_command",
            "prompt":"hello","isMeta":true,"origin":{"kind":"unclassified"}}});
        if copied {
            line["attachment"]["forwardedIntent"] = json!({"source":"typed","lineage":"l"});
        }
        line.to_string()
    };
    let (copy, other) = (queued(true), queued(false));
    assert_eq!(
        labels(&[&copy, &other], true),
        ["injected copied-message", "injected unknown"]
    );
    let survey = |line: &str| {
        let mut inventory = Inventory::default();
        inventory.survey(&file(&[line]), "t", true);
        inventory.unknown.len()
    };
    assert_eq!((survey(&copy), survey(&other)), (0, 1));
}

/// The request to report goes with what could hide a message. New counters and flags arrive with
/// most releases of the harness, and a warning that always fires stops being read.
#[test]
fn only_a_new_kind_that_could_hold_a_message_asks_for_a_report() {
    let asks = |line: Value| {
        let mut inventory = Inventory::default();
        inventory.survey(&file(&[&line.to_string()]), "t", false);
        let header = inventory.header_lines("files read");
        assert!(header.iter().any(|(_, text)| text.contains("brand-new")));
        header.iter().any(|(object, _)| object["header"] == "gap")
    };
    assert!(!asks(
        json!({"type":"brand-new","sessionId":"s","used":3,"on":true})
    ));
    assert!(!asks(
        json!({"type":"attachment","cwd":"/a b/c","attachment":{"type":"brand-new","total":3}})
    ));
    // One word under a name the harness gives to messages, or several words anywhere.
    assert!(asks(json!({"type":"brand-new","prompt":"yes"})));
    assert!(asks(json!({"type":"brand-new","note":["stop here"]})));
    assert!(asks(
        json!({"type":"system","subtype":"brand-new","content":"x"})
    ));
    assert!(asks(json!({"type":"attachment",
        "attachment":{"type":"brand-new","more":{"text":"yes"}}})));
}

/// A session still running can end in half a line. Damage in the middle of a file is another thing.
#[test]
fn a_half_written_last_line_is_no_damage() {
    let scratch = scratch_dir("unfinished");
    let path = scratch.path().join("t.jsonl");
    let read = |text: &str| {
        std::fs::write(&path, text).unwrap();
        let corpus = Corpus::read(scratch.path(), std::slice::from_ref(&path), Children::Skip);
        (
            corpus.inventory.malformed.len(),
            corpus.inventory.unknown.len(),
        )
    };
    assert_eq!(read(&format!("{PARENT}\n{{\"type\":\"us")), (0, 1));
    assert_eq!(read(&format!("{{\"type\":\"us\n{PARENT}")), (1, 0));
}

/// A file can vanish or refuse to open between the listing and the reading. It once took every
/// session of the harness with it, and nothing named it.
#[test]
fn a_file_that_cannot_be_read_is_named_and_hides_no_other() {
    let scratch = scratch_dir("unreadable");
    let paths = ["a", "gone", "z"].map(|name| scratch.path().join(format!("{name}.jsonl")));
    for path in [&paths[0], &paths[2]] {
        std::fs::write(path, PARENT).unwrap();
    }
    let corpus = Corpus::read(scratch.path(), &paths, Children::All);
    assert_eq!(corpus.sessions.len(), 2);
    let named: Vec<&str> = corpus
        .inventory
        .unreadable
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(named, ["gone.jsonl"]);
}

/// A list only counts the agents, whose files hold most of the bytes. The damaged line would be
/// reported if the file were read.
#[test]
fn counting_agents_does_not_read_them() {
    let scratch = scratch_dir("count");
    let top = scratch.path().join("s.jsonl");
    std::fs::write(&top, PARENT).unwrap();
    let dir = scratch.path().join("s/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("agent-1.jsonl"), "no JSON\n").unwrap();
    let corpus = Corpus::read(scratch.path(), &[top], Children::Count);
    assert_eq!(corpus.sessions[0].counted_subagents, 1);
    assert!(corpus.inventory.malformed.is_empty());
}
