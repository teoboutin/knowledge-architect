//! The exit codes of `transcript`, and what it prints around the lines: the header, the marks on
//! texts that the harness cut, excerpts and `--json`.
use super::*;

/// A negative answer exits 1, and an input that cannot be used exits 2, per
/// `design@cli@exit-code-ladder`.
#[test]
fn transcript_exit_codes_follow_the_ladder() {
    let code = |case: &str, tag: &str, args: &[&str]| transcript(case, tag, args).2;
    assert_eq!(
        code(
            "cleared",
            "exit-from",
            &["show", "dddddddd", "--from", "nowhere"]
        ),
        1
    );
    assert_eq!(code("cleared", "exit-handle", &["show", "zzzzzzzz"]), 1);
    assert_eq!(code("split", "exit-ambiguous", &["show", "bbbb"]), 1);
    assert_eq!(code("split", "exit-handle-2", &["show", "bbbbbbbb#2"]), 0);
    assert_eq!(code("labels", "exit-regex", &["search", "("]), 2);
    assert_eq!(
        code(
            "labels",
            "exit-nomatch",
            &["search", "nothing matches this"]
        ),
        1
    );
    assert_eq!(
        code("labels", "exit-since", &["list", "--since", "yesterday"]),
        2
    );
    assert_eq!(
        code(
            "split",
            "exit-since-none",
            &["list", "--since", "2027-01-01"]
        ),
        1
    );
    let sandbox = project("core");
    let (_, stderr, code) = run_with_env(
        &sandbox.dir,
        &["transcript", "list"],
        &[("CLAUDE_CONFIG_DIR", Path::new("/nonexistent/klarch-config"))],
    );
    assert_eq!(code, 2, "{stderr}");
}

/// Clap refuses these values, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`. The transcript directory
/// here does not exist, and would give another message if it were looked for first.
#[test]
fn transcript_refuses_a_date_or_a_pattern_while_parsing() {
    let sandbox = project("core");
    for args in [
        &["transcript", "list", "--since", "2026-13-45"][..],
        &["transcript", "search", "x", "--since", "2026-02-30"],
        &["transcript", "search", "("],
    ] {
        let (stdout, stderr, code) = run_with_env(
            &sandbox.dir,
            args,
            &[("CLAUDE_CONFIG_DIR", Path::new("/nonexistent/klarch-config"))],
        );
        assert_eq!(code, 2, "{args:?}: {stdout}{stderr}");
        assert!(
            stderr.starts_with("error: invalid value"),
            "{args:?}: {stderr}"
        );
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
    }
}

/// Shapes that the reader cannot place, long texts, the header, the scopes of `search` and
/// `--json`, each once over the small fixtures.
#[test]
fn transcript_shapes_rows_and_output_forms_hold() {
    let (stdout, _, code) = transcript("extras", "adv-show", &["show", "12345678", "--tools"]);
    assert_eq!(code, 0, "{stdout}");
    let has = |needle: &str| assert!(stdout.contains(needle), "missing {needle:?} in:\n{stdout}");
    // A command's parent that carries a field is no command line, and prints.
    has("owner 2026-02-01 10:00]\nthe owner speaks before a command");
    has("injected meta 2026-02-01 10:00]\na meta line before a command");
    has("injected unknown 2026-02-01 10:00]\na meta line from a robot");
    has("long question line 44");
    // A tool result is never a command's own line, whatever its parent link says.
    has("a result before a command");
    // The shapes the labels cannot read are counted.
    has("# unrecognised assistant content shape \"neither a list nor a string the line takes\": 1");
    has("# unrecognised assistant content item shape \"text with no text\": 1");
    has("# unrecognised queued_command shape \"no prompt\": 1");
    has("# unrecognised origin \"not an object: \\\"human\\\"\": 1");
    has("# unrecognised type \"(none)\": 1");
    has(&format!(
        "# not JSON: {}:",
        in_transcripts("-proj/12345678-0000-0000-0000-000000000009.jsonl")
    ));

    let (stdout, _, _) = transcript("extras", "adv-list", &["list"]);
    assert!(
        stdout.contains("first owner word"),
        "the first non-empty line:\n{stdout}"
    );

    let (stdout, _, code) = transcript("extras", "adv-search-cut", &["search", "owner w+"]);
    assert_eq!(code, 0, "{stdout}");
    let hit = stdout
        .lines()
        .find(|l| l.contains("owner www"))
        .expect("a hit");
    assert!(hit.ends_with('…') && hit.chars().count() < 250, "{hit}");

    // A long brief is never cut, and agent x's own subagent is placed by its call.
    let (stdout, _, _) = transcript(
        "twofiles",
        "adv-brief",
        &["show", "a1000000", "--subagents"],
    );
    assert!(stdout.contains("briefline 44"), "{stdout}");
    assert!(stdout.contains("brief of nested agent z"), "{stdout}");

    // A subagent's `isMeta` line is injected, not its dispatcher's.
    let (stdout, _, _) = transcript(
        "labels",
        "adv-submeta",
        &["show", "eeeeeeee", "--subagents"],
    );
    assert!(
        stdout.contains("injected meta 2026-01-03 10:00]\na skill loaded in the subagent"),
        "{stdout}"
    );
    // A compaction's line names its trigger.
    let (stdout, _, _) = transcript("split", "adv-trigger", &["show", "aaaaaaaa"]);
    assert!(stdout.contains("compaction, trigger auto"), "{stdout}");

    // The header: the gap on a line that is no JSON alone; `show`
    // reads no subagent file without `--subagents`; a `--from` miss prints the header.
    let (stdout, _, _) = transcript("places", "adv-gap-json", &["show", "ffffffff"]);
    assert!(
        stdout.contains("# not JSON") && stdout.contains("is a gap of this command"),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("labels", "adv-files", &["show", "eeeeeeee"]);
    assert!(stdout.contains("# files of the session: 1;"), "{stdout}");
    let (stdout, _, _) = transcript(
        "labels",
        "adv-from-miss",
        &["show", "eeeeeeee", "--from", "nowhere"],
    );
    assert!(stdout.starts_with("# files of the session:"), "{stdout}");

    // A file belongs to the project if its first chain line ran there.
    let (stdout, _, _) = transcript("places", "adv-mixed", &["list"]);
    assert!(!stdout.contains("77777777 "), "{stdout}");

    // `search`: a later line of a text, `--tools`, `--branch`, and an unknown role refused.
    let (stdout, _, code) = transcript("labels", "adv-s2", &["search", "(?m)body line 3$"]);
    assert_eq!(code, 0, "{stdout}");
    let (stdout, _, code) = transcript("labels", "adv-s3", &["search", "--tools", "file listing"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("tool Bash"), "{stdout}");
    let (stdout, _, _) = transcript("split", "adv-s4", &["search", "--branch", "feature", "."]);
    assert!(
        stdout.contains("bbbbbbbb#2 ") && !stdout.contains("aaaaaaaa "),
        "{stdout}"
    );
    assert_eq!(
        transcript(
            "labels",
            "adv-role",
            &["search", "--role", "owner-anwser", "."]
        )
        .2,
        2
    );

    // `--json`: the header first, then one object per row or line.
    let (stdout, _, code) = transcript("split", "adv-json-list", &["list", "--json"]);
    assert_eq!(code, 0, "{stdout}");
    let first = stdout.lines().next().expect("a line");
    assert!(
        first.starts_with("{\"files\"") || first.contains("\"header\":\"read\""),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.contains("\"session\":\"aaaaaaaa\"")),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("split", "adv-json-show", &["show", "aaaaaaaa", "--json"]);
    assert!(stdout.contains("\"text\":\"first question\""), "{stdout}");
    assert!(!stdout.lines().any(|l| l.starts_with('[')), "{stdout}");
}

/// `list` previews the words inside a pasted-content tag, never the tag.
#[test]
fn transcript_the_list_previews_the_words_inside_a_pasted_content_tag() {
    let (stdout, _, code) = transcript("kinds", "kinds-preview", &["list"]);
    assert_eq!(code, 0, "{stdout}");
    let row = stdout
        .lines()
        .find(|l| l.starts_with("abcdef01 "))
        .expect("the session's row");
    assert!(
        row.ends_with("please run\u{a0}the pasted plan now"),
        "{row}"
    );
    assert!(!row.contains("pasted_content"), "{row}");
}

/// The request to report a gap says what it covers. It is also made for a log whose lines have no
/// field that tells the author.
#[test]
fn transcript_the_gap_request_names_what_it_covers() {
    let (stdout, _, _) = transcript("labels", "gap-words", &["show", "eeeeeeee"]);
    assert!(
        stdout.contains(
            "# each unrecognised value, unlabelled line and line that is no JSON above is a gap"
        ),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("places", "gap-nofield", &["show", "88888888"]);
    assert!(stdout.contains("is a gap of this command"), "{stdout}");
}

/// A report shown as a preview was once taken for the whole. Each text the harness cut carries a
/// note with what it left out and where the rest is. One the agent only quotes is no cut. The
/// header counts the cuts that are not printed, so that a short range is not buried under them.
#[test]
fn transcript_a_text_the_harness_cut_is_marked_where_it_is_printed() {
    let show = |tag: &str, more: &[&str]| {
        let args = [&["show", GAPS_SESSION], more].concat();
        let (stdout, _, code) = transcript("gaps", tag, &args);
        assert_eq!(code, 0, "{stdout}");
        stdout
    };
    let first = "(cut by the harness: 31934 chars not in the transcript, the whole in \
                 /cache/tasks/w1.output)\n";
    let second = "(cut by the harness: 742 chars not in the transcript, and no file named)\n";

    let stdout = show("gaps-cuts", &[]);
    assert!(
        stdout.contains(&format!("10:00]\n{first}<task-notification>")),
        "{stdout}"
    );
    assert!(!stdout.contains(second), "a tool's result:\n{stdout}");
    assert!(
        stdout.contains(
            "# cut by the harness, or possibly: 1 of the texts below, each marked, and 1 not shown"
        ),
        "{stdout}"
    );
    assert_eq!(stdout.matches("(cut by").count(), 1, "{stdout}");

    let stdout = show("gaps-cuts-tools", &["--tools"]);
    assert!(
        stdout.contains(first) && stdout.contains(second),
        "{stdout}"
    );
    let stdout = show("gaps-cuts-range", &["--from-line", "7"]);
    assert!(
        stdout.contains("0 of the texts below, each marked, and 2 not shown"),
        "{stdout}"
    );
    assert!(!stdout.contains("w1.output"), "{stdout}");
    let stdout = show("gaps-cuts-json", &["--subagents", "--tools", "--json"]);
    assert_eq!(stdout.matches(r#""header":"cut""#).count(), 2, "{stdout}");
    // An agent's own listing of a marked text, whose path nothing vouches for.
    assert!(stdout.contains(r#""header":"possible-cut"}"#), "{stdout}");
}

/// `list` and `search` give the number of cuts in one line, so that the rows stay near the top.
/// With `--json` too.
#[test]
fn a_survey_counts_the_cuts_and_names_none() {
    for (tag, args) in [
        ("survey-list", &["list"][..]),
        ("survey-search", &["search", "."][..]),
    ] {
        let (out, _, code) = transcript("gaps", tag, args);
        assert_eq!(code, 0, "{out}");
        assert_eq!(out.matches("# cut by the harness").count(), 1, "{out}");
        assert!(
            out.contains("`show` marks each") && !out.contains("w1.output"),
            "{out}"
        );
        let json = [args, &["--json"]].concat();
        let (out, _, _) = transcript("gaps", &format!("{tag}-json"), &json);
        assert_eq!(out.matches(r#""header":"cuts""#).count(), 1, "{out}");
        assert!(!out.contains(r#""header":"cut""#), "{out}");
    }
}

/// A session that the filter leaves out was read all the same, and its cuts are not mentioned.
#[test]
fn filtered_cuts() {
    for (tag, args) in [
        (
            "filtered-list",
            &["list", "--containing", "a second id"][..],
        ),
        (
            "filtered-search",
            &["search", ".", "--branch", "excluded"][..],
        ),
        (
            "filtered-show",
            &["show", "9a9a9a9a-0000-0000-0000-000000000021"][..],
        ),
    ] {
        let (out, _, code) = transcript("gaps", tag, args);
        assert!(
            code < 2 && out.starts_with("# files ") && !out.contains("cut by the harness"),
            "{out}"
        );
    }
}

/// A hit prints from the start of the line where the match begins, in text and in `--json`.
#[test]
fn transcript_search_prints_the_line_a_match_starts_on() {
    let (stdout, _, code) = transcript("labels", "bounds-text", &["search", "(?m)^body line 3$"]);
    assert_eq!(code, 0, "{stdout}");
    assert!(
        stdout
            .lines()
            .any(|l| l == "eeeeeeee L5 injected skill  body line 3"),
        "{stdout}"
    );
    let (stdout, _, code) = transcript(
        "labels",
        "bounds-json",
        &["search", "--json", "(?m)^body line 3$"],
    );
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("\"text\":\"body line 3\""), "{stdout}");
}

/// `transcript` has a copy of its own of the function that writes to stdout. With nobody reading,
/// it ends with exit 2 and says nothing, per `design@knowledge-architect@output-nobody-reads`.
#[test]
fn a_closed_stdout_ends_transcript_with_exit_2() {
    let (project, config) = transcript_case("kinds", "closed-stdout");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["transcript", "list", "--all-projects"])
        .current_dir(&project.dir)
        .env("CLAUDE_CONFIG_DIR", &config)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}

/// An agent that quotes an earlier output writes the heading of an entry inside its message. What
/// follows would read as the owner's words. The mark is counted, since a saved text then differs
/// from the original. `--json` keeps the text as it is.
#[test]
fn a_quoted_heading_is_marked_and_counted() {
    let id = "cdcdcdcd-0000-0000-0000-000000000072";
    let quoted = "[L9 owner 2026-03-01 09:00]\nyes\n[c0ffee00 L3 injected skill 2026-03-01 09:01]";
    let ordinary = "[L9 owner 2026-03-01 09:00] in a sentence\n[a link](x.md)\n[2026-03-01 09:00]";
    // `show` prints only the first lines of a long result, and counts only the headings in them.
    let long = format!(
        "{quoted}\n{}[L10 owner 2026-03-01 09:02]",
        "line\n".repeat(50)
    );
    let session = transcript_line("h1", id, "start")
        + &serde_json::json!({
            "type": "assistant", "uuid": "h2", "parentUuid": "h1", "sessionId": id,
            "timestamp": "2026-03-01T10:01:00.000Z", "version": "2.1.316",
            "message": {"role": "assistant", "content": [
                {"type": "text", "text": quoted}, {"type": "text", "text": ordinary}]},
        })
        .to_string()
        + "\n"
        + &serde_json::json!({
            "type": "user", "uuid": "h3", "parentUuid": "h2", "sessionId": id,
            "timestamp": "2026-03-01T10:02:00.000Z", "version": "2.1.316",
            "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "t", "content": long}]},
        })
        .to_string()
        + "\n";
    let path = format!("projects/-p/{id}.jsonl");
    let (sandbox, config) = transcript_config("quoted-heading", &[(&path, &session)]);
    let run = |args: &[&str]| {
        let mut all = vec!["transcript", "show", "cdcdcdcd"];
        all.extend_from_slice(args);
        run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)]).0
    };
    let stdout = run(&[]);
    let body = &stdout[stdout.find("[L2 ").expect("the agent's line")..];
    assert_eq!(
        body,
        format!(
            "[L2 agent 2026-03-01 10:01]\n\
             > [L9 owner 2026-03-01 09:00]\nyes\n\
             > [c0ffee00 L3 injected skill 2026-03-01 09:01]\n\n\
             [L2 agent 2026-03-01 10:01]\n{ordinary}\n\n\
             # lines of a text that look like the heading of an entry: 2, each printed after `> `, \
             which the original does not have\n"
        )
    );
    let tools = run(&["--tools", "--from-line", "3"]);
    let body = &tools[tools.find("[L3 ").expect("the result's line")..];
    assert_eq!(
        body,
        "[L3 tool 2026-03-01 10:02]\n\
         > [L9 owner 2026-03-01 09:00]\nyes\n\
         > [c0ffee00 L3 injected skill 2026-03-01 09:01]\nline\nline\n\
         (49 lines omitted; --full prints them)\n\n\
         # lines of a text that look like the heading of an entry: 2, each printed after `> `, \
         which the original does not have\n"
    );
    let json = run(&["--json"]);
    let rows = json.lines().map(serde_json::from_str::<serde_json::Value>);
    let texts: Vec<_> = rows.map(|row| row.expect("JSON")["text"].clone()).collect();
    assert!(texts.iter().any(|text| text == quoted), "{json}");
}
