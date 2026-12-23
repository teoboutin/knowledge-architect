use super::*;

/// The exit codes: a negative answer is 1, an input that cannot be used is 2.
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

/// The claim: a `--since` date that is no day of the calendar and a pattern that does not parse are
/// refused while parsing, per `design@knowledge-architect@a-value-alone-is-checked-while-parsing`:
/// exit 2 with clap's refusal of the value, before the transcript directory is looked for, which
/// would refuse with its own reason.
/// Mutation checked: each `value_parser` removed from the declaration in `path@cli@src/cli/transcript.rs`;
/// each caught.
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

/// What the second adversarial review found untested: the shapes counted, the rows it mutated, the
/// cuts and excerpts, the header's gap and scope, `search`'s scopes and `--json`.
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

    // The header: the gap on an unknown value alone and on a line that is no JSON alone; `show`
    // reads no subagent file without `--subagents`; a `--from` miss prints the header.
    let (stdout, _, _) = transcript("twofiles", "adv-gap-type", &["list"]);
    assert!(
        stdout.contains("# unrecognised type \"brand-new-type\"")
            && stdout.contains("is a gap of this command"),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("places", "adv-gap-json", &["show", "ffffffff"]);
    assert!(
        stdout.contains("# not JSON") && stdout.contains("is a gap of this command"),
        "{stdout}"
    );
    let (stdout, _, _) = transcript("labels", "adv-files", &["show", "eeeeeeee"]);
    assert!(stdout.contains("# files read: 1;"), "{stdout}");
    let (stdout, _, _) = transcript(
        "labels",
        "adv-from-miss",
        &["show", "eeeeeeee", "--from", "nowhere"],
    );
    assert!(stdout.contains("# files read:"), "{stdout}");

    // A project's file is the one whose first chain line ran in its root.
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

/// The request to report a gap names what it covers, and a log with no field, whose lines no row
/// places, asks for it.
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

/// The claim: each text the harness cut, in a line its fields label injected or tool, is named in
/// the header with its line, its count and its pointer, or with no file named where the marker
/// names none; a marker in the agent's text, and a quotation of one, are no cut; and a cut is no
/// gap of the command.
#[test]
fn transcript_a_text_the_harness_cut_is_named_in_the_header() {
    let (stdout, _, code) = transcript("gaps", "gaps-cuts", &["show", GAPS_SESSION]);
    assert_eq!(code, 0, "{stdout}");
    let file = in_transcripts("-proj/9a9a9a9a-0000-0000-0000-000000000020.jsonl");
    assert!(
        stdout.contains(&format!(
            "# cut by the harness: {file}:3, 31934 chars not in the transcript, the whole in \
             /cache/tasks/w1.output\n"
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!(
            "# cut by the harness: {file}:6, 742 chars not in the transcript, and no file named\n"
        )),
        "{stdout}"
    );
    assert!(!stdout.contains(&format!("{file}:7,")), "{stdout}");
    assert_eq!(
        stdout.matches("# cut by the harness").count(),
        2,
        "{stdout}"
    );
    let (stdout, _, _) = transcript(
        "gaps",
        "gaps-cuts-sub",
        &["show", GAPS_SESSION, "--subagents", "--json"],
    );
    let subagent = in_transcripts(
        "-proj/9a9a9a9a-0000-0000-0000-000000000020/subagents/agent-c0ffee000001.jsonl",
    );
    assert!(
        stdout.contains(&format!(r#""at":"{}:3""#, json_path(Path::new(&subagent)))),
        "{stdout}"
    );
    assert!(
        stdout.contains(r#""header":"possible-cut""#) && !stdout.contains("/cache/tasks/w2.output"),
        "{stdout}"
    );
}

/// The claim: `list` and `search` count the cuts in one line, so the rows stay near the top, and
/// `--json` still names each.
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
            out.contains("`show` names each") && !out.contains("# possible cut"),
            "{out}"
        );
        let json = [args, &["--json"]].concat();
        let (out, _, _) = transcript("gaps", &format!("{tag}-json"), &json);
        assert!(out.matches(r#""header":"cut""#).count() > 1, "{out}");
    }
}

/// A filter removes cut notices even when the input still had to be
/// surveyed. Mutation probe supplies every session to the list header.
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
            code < 2 && out.contains("# files read") && !out.contains("# cut by the harness"),
            "{out}"
        );
    }
}

/// The claim: a matching line prints from the start of the text's line where the match starts,
/// never from an earlier line break, in either form. Mutations checked in `search` of
/// `path@transcript@src/command.rs`: `.map_or(0, |i| i + 1)` made `.map_or(0, |i| i)`, and
/// `.rfind('\n')` made `.find('\n')`; each caught.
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

/// The claim: `transcript`, whose crate holds a copy of the writer, ends the same way, per
/// `design@cli@exit-code-ladder`. Mutation checked: exit 0 in that copy.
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
