//! `klarch worklist --verify` and `--check`, run as a caller runs it: the reports judged, per
//! `design@query@worklist-writes-and-verifies-the-reports` and
//! `design@query@worklist-check-judges-one-report`.
//!
//! Each test writes a work list with `--out` over a copy of the worklist project,
//! `support::worklist_project`, or of the audit project, fills its reports, and judges them. The
//! tests of `--out` alone are `path@testing@tests/worklist_out.rs`.

mod support;

use std::path::{Path, PathBuf};
use support::{
    worklist_audit_project, worklist_commit, worklist_issue, worklist_marks, worklist_out,
    worklist_project, worklist_snapshot, worklist_whole, WORKLIST_DESIGN,
};

/// The first eight words of `text`, its whitespace collapsed, or all of them where it has fewer.
fn first_words(text: &str) -> String {
    text.split_whitespace()
        .take(8)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A quotation `--verify` accepts for each entry of a work list: the first eight words of its own
/// body, below the `<reference>  <site>` line of its own text, or the whole of a shorter body.
fn worklist_quotes(out: &Path) -> std::collections::BTreeMap<String, String> {
    worklist_snapshot(out)
        .into_iter()
        .map(|(reference, own, _)| {
            let body = own.split_once('\n').map(|(_, b)| b).unwrap_or("");
            (reference, first_words(body))
        })
        .collect()
}

/// Fill every verdict line of every report of a work list as `fields(reference, quotation)`
/// says, the reference and its seed field kept.
fn fill_reports(out: &Path, fields: impl Fn(&str, &str) -> String) {
    let quotes = worklist_quotes(out);
    for entry in std::fs::read_dir(out).expect("the work list").flatten() {
        let report = entry.path().join("report.md");
        let Ok(text) = std::fs::read_to_string(&report) else {
            continue;
        };
        let mut filled = String::new();
        for line in text.lines() {
            match line.split_once(" | verdict: ") {
                Some((head, _)) if line.starts_with("- ") => {
                    let reference = head[2..].split(" | ").next().expect("a reference");
                    filled.push_str(&format!(
                        "{head} | {}\n",
                        fields(reference, &quotes[reference])
                    ));
                }
                _ => filled.push_str(&format!("{line}\n")),
            }
        }
        std::fs::write(&report, filled).expect("a filled report");
    }
}

/// Fill every report of a work list with `unrelated`, `-`, `none`, a quotation of each entry's own
/// body and a reason.
fn fill_unrelated(out: &Path) {
    fill_reports(out, |_, quote| {
        format!(
            "verdict: unrelated | against: - | action: none | owner-question: | quote: {quote} | \
             reason: none"
        )
    });
}

/// The report holding `reference`, and its text.
fn report_with(out: &Path, reference: &str) -> (PathBuf, String) {
    for entry in std::fs::read_dir(out).expect("the work list").flatten() {
        let report = entry.path().join("report.md");
        if let Ok(text) = std::fs::read_to_string(&report) {
            if text.contains(&format!("- {reference} |")) {
                return (report, text);
            }
        }
    }
    panic!("no report lists {reference}");
}

/// The line of `reference` in `text`, a report.
fn report_line(text: &str, reference: &str) -> String {
    text.lines()
        .find(|l| l.starts_with(&format!("- {reference} |")))
        .expect("its line")
        .to_string()
}

/// `worklist --verify` exits 0 on complete reports; 1 naming the entry for an entry with no
/// verdict, one given two, a verdict outside its register's set and an entry not in the agent's
/// list, and 1 for a report missing `## Decided` or `## Met outside the task`; and 2 on a line it
/// cannot parse, its fields out of order among them. The skeleton closes each report with both
/// sections, in that order, and lists on each line the verdicts its register admits. Mutations
/// checked, in `path@query@src/worklist/`: in `judge_report`,
/// `for section in [DECIDED, MET_OUTSIDE] {`
/// made `for section in [MET_OUTSIDE] {`, which passes a report missing `## Decided`; the line
/// `let Some(parsed) = parse_fields(fields) else {` made
/// `let Some(parsed) = parse_fields(fields) else { continue; }; let Some(()) = Some(()) else {`,
/// which skips a line out of order and reads it as no verdict, exit 1; in `render`,
/// `verdicts(entry.role).join(", ")` made `verdicts(Role::Issue).join(", ")`, and the closing
/// `"\n{DECIDED}\n\n{MET_OUTSIDE}\n\n"` made `"\n{MET_OUTSIDE}\n\n"`; each caught.
#[test]
fn worklist_verify_names_each_gap_of_a_report() {
    let (sandbox, out) = worklist_project("worklist-verify");
    let out_text = out.to_string_lossy().into_owned();
    let (_, _, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0);
    let target = "design@core-mock@first-head";
    let (_, skeleton) = report_with(&out, target);
    assert!(
        skeleton.contains(&format!(
            "- {target} | verdict: constrains, conflicts, unrelated | against: | action: | \
             owner-question: | quote: | reason:\n"
        )) && skeleton.ends_with("\n## Decided\n\n## Met outside the task\n\n"),
        "{skeleton}"
    );
    fill_unrelated(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");

    let (path, text) = report_with(&out, target);
    let line = report_line(&text, target);
    let fields = line.split_once(" | ").expect("fields").1;
    let cases: Vec<(String, &str, i32)> = vec![
        (text.replace(&format!("{line}\n"), ""), "has no verdict", 1),
        (
            text.replace(&line, &format!("{line}\n{line}")),
            "is given 2 verdicts",
            1,
        ),
        (
            text.replace(&line, &line.replace("verdict: unrelated", "verdict: maybe")),
            "is no verdict",
            1,
        ),
        (
            text.replace(
                &line,
                &format!("{line}\n- design@core-mock@not-given | {fields}"),
            ),
            "is not an entry of",
            1,
        ),
        (
            text.replace("## Met outside the task", "## Something else"),
            "no section `## Met outside the task`",
            1,
        ),
        (
            text.replace("## Decided", "## Something else"),
            "no section `## Decided`",
            1,
        ),
        (
            text.replace(&line, &format!("- {target} | nonsense")),
            "not a line",
            2,
        ),
        (
            text.replace(
                &line,
                &line.replace(
                    " | against: - | action: none",
                    " | action: none | against: -",
                ),
            ),
            "not a line",
            2,
        ),
    ];
    for (edited, expected, want) in cases {
        std::fs::write(&path, &edited).expect("an edited report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, want, "{expected}: {stdout}{stderr}");
        assert!(
            stdout.contains(expected) || stderr.contains(expected),
            "{expected}: {stdout}{stderr}"
        );
        // A finding names the entry it is about, so the reader of the verdict finds its line.
        if want == 1 && !expected.starts_with("no section") && expected != "is not an entry of" {
            assert!(
                stdout
                    .lines()
                    .any(|l| l.contains(expected) && l.contains(target)),
                "{expected} does not name {target}: {stdout}"
            );
        }
    }
}

/// Every case of a verdict line `--verify` judges over a work list `--out` wrote with two
/// subjects: a quotation running from the entry's first line into its body, or from its body into
/// its inbound list, one absent from its body, or none; a verdict outside its register's set; an
/// action outside its verdict's; an `against` that `work.txt` does not list; and a missing
/// reason, each refused, and a line that meets every rule passed. Then the refusals of a
/// `work.txt` listing a subject twice and of a list it cannot read. Mutations checked, in
/// `path@query@src/worklist/`: `own_body` made to return the whole own text, `own` for
/// `own.split_once('\n').map(|(_, body)| body).unwrap_or("")`, which finds the quotation of the
/// first line; in `parse_snapshot`, the own text read with the inbound list after it,
/// `Shown { own, inbound }` made `Shown { own: format!("{own}\n\n{inbound}"), inbound }`, which
/// finds the quotation of the inbound list; in `judge`,
/// `} else if !body.windows(words).any(|run| run == quote.as_slice()) {` made
/// `} else if false {`; `.filter(|s| !subjects.contains(s))` made `.filter(|_| false)`; and
/// `if fields.reason.is_empty() {` made `if false {`; in `render`, the subjects of the
/// skeleton's header, `named.join(", ")`, made `String::new()`; and in `parse_work`,
/// `Some(s) if work.subjects.iter().any(|t| t == s) => {` made `Some(s) if false => {`; each
/// caught.
#[test]
fn worklist_verify_judges_every_case_of_a_verdict_line() {
    let (sandbox, out) = worklist_project("worklist-cases");
    let out_text = out.to_string_lossy().into_owned();
    let (_, _, code) = worklist_whole(
        &sandbox,
        &[
            "worklist",
            "--out",
            &out_text,
            "--subject",
            "one-thread",
            "--subject",
            "two-thread",
        ],
    );
    assert_eq!(code, 0);
    let target = "design@core-mock@first-head";
    let (_, skeleton) = report_with(&out, target);
    assert!(
        skeleton.contains("The subjects of the work: `one-thread`, `two-thread`."),
        "{skeleton}"
    );
    fill_unrelated(&out);
    let (_, own, inbound) = worklist_snapshot(&out)
        .into_iter()
        .find(|(r, _, _)| r == target)
        .expect("the target's snapshot");
    let quote = worklist_quotes(&out)[target].clone();
    // Eight words that begin on the first line, `<reference>  <site>`, and run into the body.
    let from_first_line = first_words(&own);
    // Eight words that end the body and run into the inbound list, as `show` prints both.
    let body_words: Vec<&str> = own.split_whitespace().collect();
    let from_inbound = first_words(&format!(
        "{} {inbound}",
        body_words[body_words.len() - 2..].join(" ")
    ));
    assert_eq!(from_inbound.split(' ').count(), 8, "{inbound}");
    let (path, text) = report_with(&out, target);
    let line = report_line(&text, target);
    let with = |verdict: &str, against: &str, action: &str, quote: &str, reason: &str| {
        text.replace(
            &line,
            &format!(
                "- {target} | verdict: {verdict} | against: {against} | action: {action} | \
                 owner-question: | quote: {quote} | reason: {reason}"
            ),
        )
    };
    let not_in = "the quotation is not in the entry's own text";
    let cases: Vec<(String, Option<&str>)> = vec![
        (
            with(
                "constrains",
                "one-thread, two-thread",
                "respect",
                &quote,
                "r",
            ),
            None,
        ),
        (
            with("unrelated", "-", "none", &from_first_line, "r"),
            Some(not_in),
        ),
        (
            with("unrelated", "-", "none", &from_inbound, "r"),
            Some(not_in),
        ),
        (
            with(
                "unrelated",
                "-",
                "none",
                "these eight words are in no entry at all",
                "r",
            ),
            Some(not_in),
        ),
        (
            with("unrelated", "-", "none", "", "r"),
            Some("has no quotation"),
        ),
        (
            with("fires", "one-thread", "rule-before-work", &quote, "r"),
            Some("`fires` is no verdict for the role `unit`"),
        ),
        (
            with("constrains", "one-thread", "check-reversal", &quote, "r"),
            Some("`check-reversal` is no action for the verdict `constrains`"),
        ),
        (
            with("constrains", "three-thread", "respect", &quote, "r"),
            Some("`three-thread` is no subject of the work"),
        ),
        (
            with("unrelated", "-", "none", &quote, ""),
            Some("has no reason"),
        ),
    ];
    for (edited, expected) in cases {
        std::fs::write(&path, &edited).expect("an edited report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        match expected {
            None => assert_eq!(code, 0, "{stdout}{stderr}"),
            Some(expected) => {
                assert_eq!(code, 1, "{expected}: {stdout}{stderr}");
                assert!(
                    stdout
                        .lines()
                        .any(|l| l.contains(expected) && l.contains(target)),
                    "{expected}: {stdout}"
                );
            }
        }
    }
    std::fs::write(&path, &text).expect("the report restored");
    // A `work.txt` listing a subject twice, which would write that subject's file twice.
    let work = out.join("work.txt");
    let listed_work = std::fs::read_to_string(&work).expect("work.txt");
    std::fs::write(&work, format!("{listed_work}subject one-thread\n"))
        .expect("a repeated subject");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.contains("work.txt:3: the subject one-thread is listed twice"),
        "{stderr}"
    );
    std::fs::write(&work, &listed_work).expect("work.txt restored");
    let list = out.join("agents.txt");
    let listed = std::fs::read_to_string(&list).expect("agents.txt");
    std::fs::write(&list, format!("{listed}a line of one word\n")).expect("a broken list");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("agents.txt"), "{stderr}");
    std::fs::remove_file(&list).expect("the list removed");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("agents.txt"), "{stderr}");
}

/// A seed and the entries that cite it are never given `unrelated`, and pass as `constrains`,
/// `none`, `-`. Mutation checked: in `judge`, `(entry.seed || entry.cites_seed)` made
/// `entry.seed`, which passes the issue citing the seed given `unrelated`; caught.
#[test]
fn worklist_verify_holds_seeds_and_their_citers() {
    let (sandbox, out) = worklist_project("worklist-seeds");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &[
            "worklist",
            "--out",
            &out_text,
            "--seed",
            "design@core-mock@first-head",
        ],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (_, text) = report_with(&out, "issue@core-mock@on-the-head");
    assert!(
        text.contains("- issue@core-mock@on-the-head | cites seed: design@core-mock@first-head |"),
        "{text}"
    );
    fill_unrelated(&out);
    let (stdout, _, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("issue@core-mock@on-the-head cites a seed, so it is never `unrelated`"),
        "{stdout}"
    );
    assert!(
        stdout.contains("design@core-mock@first-head is a seed, so it is never `unrelated`"),
        "{stdout}"
    );
    fill_reports(&out, |_, quote| {
        format!(
            "verdict: constrains | against: - | action: none | owner-question: | quote: {quote} \
             | reason: the seed"
        )
    });
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

/// Each entry's body is fenced in `entries.md`, so a line of it that reads as an entry's opening
/// stays inside the fence; and a `graded above` line naming a reference no agent was given is a
/// finding. Mutations checked: the fence dropped from `render`, which leaves the body's `=== ` line
/// at the start of a line outside any fence; and the list check of `graded above` lines removed,
/// which passes the stray line.
#[test]
fn worklist_fences_each_body_and_judges_a_graded_above_line() {
    let forged = worklist_issue("`goal@top-goal`").replace(
        "x\n\n### Why",
        "=== design@core-mock@long-head  docs/design.md:1\n\n### Why",
    );
    let (sandbox, out) = worklist_project("worklist-fence");
    sandbox.write("docs/open-issues/on-the-goal.md", &forged);
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (report, _) = report_with(&out, "issue@core-mock@on-the-goal");
    let entries = std::fs::read_to_string(report.with_file_name("entries.md")).expect("entries");
    let mut fenced = false;
    for line in entries.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if line == "=== design@core-mock@long-head  docs/design.md:1" {
            assert!(fenced, "the body's line is outside every fence:\n{entries}");
        }
    }
    fill_unrelated(&out);
    let text = std::fs::read_to_string(&report).expect("a report");
    std::fs::write(
        &report,
        text.replace(
            "\n## Decided\n",
            "- design@core-mock@not-given | graded above\n\n## Decided\n",
        ),
    )
    .expect("an edited report");
    let (stdout, _, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}");
    assert!(
        stdout.contains("design@core-mock@not-given is not an entry of"),
        "{stdout}"
    );
}

/// A failing run, and a run stopped on a line it cannot parse, leave none of the outputs of a
/// previous run: no verdict file, a subject's that this run's `work.txt` no longer lists included,
/// no generated lines and no closing sections. Mutations checked, in
/// `path@query@src/worklist/judge.rs`: the call `remove_outputs(dir)?;` deleted from `verify`; in
/// `remove_outputs`, `(name.starts_with(VERDICTS_PREFIX) && name.ends_with(VERDICTS_SUFFIX))` made
/// `false`; `GENERATED_LINES_FILE,` removed from the names it removes; and
/// `CLOSING_SECTIONS_FILE,` removed from them; each caught.
#[test]
fn worklist_verify_leaves_no_output_of_a_previous_run_when_it_fails() {
    let (sandbox, out) = worklist_project("worklist-verify-removes");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    fill_unrelated(&out);
    let head = "design@core-mock@first-head";
    let (report, passing) = report_with(&out, head);
    let line = report_line(&passing, head);
    let outputs = || {
        let mut names: Vec<String> = std::fs::read_dir(&out)
            .expect("the work list")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                n.starts_with("verdicts-")
                    || n == "generated-lines.md"
                    || n == "closing-sections.md"
            })
            .collect();
        names.sort();
        names
    };
    for (failing, want) in [
        (passing.replace(&format!("{line}\n"), ""), 1),
        (passing.replace(&line, &format!("- {head} | nonsense")), 2),
    ] {
        std::fs::write(&report, &passing).expect("a passing report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        assert_eq!(
            outputs(),
            [
                "closing-sections.md",
                "generated-lines.md",
                "verdicts-whole-work.md"
            ]
        );
        std::fs::write(out.join("verdicts-old-thread.md"), "# an earlier subject\n")
            .expect("an earlier subject's file");
        std::fs::write(&report, &failing).expect("a failing report");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, want, "{stdout}{stderr}");
        assert!(outputs().is_empty(), "{:?}", outputs());
    }
}

/// The claim: a passing `--verify` writes `closing-sections.md`, every agent of `agents.txt` once,
/// in its order, with the closing sections of its report, both sections and their items, and an
/// agent whose sections are empty listed with them empty; and prints the count of the reports it
/// holds. Mutations checked, in `path@query@src/worklist/judge.rs`: in `judge_reports`, the closing text
/// inserted as `closing_text("")`, which writes every agent's sections empty; and in `verify`, the
/// printed count `reports` made `0`, and the push of `closing-sections.md` into the files written
/// deleted; each caught.
#[test]
fn worklist_verify_writes_the_closing_sections_of_every_report() {
    let (sandbox, out, _) = worklist_out("worklist-closing-sections", &["--bound", "120"]);
    let out_text = out.to_string_lossy().into_owned();
    fill_unrelated(&out);
    let mut agents: Vec<String> = Vec::new();
    for line in std::fs::read_to_string(out.join("agents.txt"))
        .expect("agents.txt")
        .lines()
    {
        let agent = line.split(' ').next().expect("an agent").to_string();
        if !agents.contains(&agent) {
            agents.push(agent);
        }
    }
    assert!(agents.len() > 2, "{agents:?}");
    let skeleton = "## Decided\n\n## Met outside the task\n";
    // The first agent keeps its sections empty; every other fills both.
    for agent in &agents[1..] {
        let report = out.join(agent).join("report.md");
        let text = std::fs::read_to_string(&report).expect("a report");
        assert!(text.contains(skeleton), "{text}");
        let filled = text.replace(
            skeleton,
            &format!(
                "## Decided\n\n- decided by {agent}\n\n## Met outside the task\n\n- met by {agent}\n"
            ),
        );
        std::fs::write(&report, filled).expect("a filled report");
    }
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let path = out.join("closing-sections.md");
    assert!(
        stdout.contains(&format!("{} reports in {}", agents.len(), path.display())),
        "{stdout}"
    );
    let sections = std::fs::read_to_string(&path).expect("closing-sections.md");
    let headed: Vec<&str> = sections
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(headed, agents, "{sections}");
    assert!(
        sections.contains(&format!("=== {}\n\n```text\n{skeleton}```\n", agents[0])),
        "{sections}"
    );
    for agent in &agents[1..] {
        assert!(
            sections.contains(&format!(
                "=== {agent}\n\n```text\n## Decided\n\n- decided by {agent}\n\n\
                 ## Met outside the task\n\n- met by {agent}\n```\n"
            )),
            "{agent}: {sections}"
        );
    }
}

/// Every file under `dir` with its bytes, by its path relative to `dir`.
fn tree_of(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).expect("a directory").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path.strip_prefix(dir).expect("under dir").to_path_buf();
                files.insert(rel, std::fs::read(&path).expect("a file"));
            }
        }
    }
    files
}

/// `worklist --check <agent-dir>` judges one agent's report by `--verify`'s rules: on a passing
/// report it exits 0 with its `PASSED` line, and on a failing one 1, printing exactly the findings
/// `--verify` prints for that report and none of another agent's, though that one fails too. In
/// both cases it writes and removes no file of the work list, the outputs of an earlier `--verify`
/// included. An agent `agents.txt` does not name is refused, exit 2. Mutations checked, in
/// `path@query@src/worklist/judge.rs`: in `judge_reports`, `if only.is_some_and(|o| o != agent) {` made
/// `if false {`, which prints the other agent's findings; and in `check`,
/// `if !list.agents.contains_key(&agent) {` made `if false {`, which passes an unknown agent; each
/// caught.
#[test]
fn worklist_check_judges_one_report_and_writes_nothing() {
    let (sandbox, out, _) = worklist_out("worklist-check", &["--bound", "120"]);
    let out_text = out.to_string_lossy().into_owned();
    fill_unrelated(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");

    let target = "design@core-mock@first-head";
    let (report, passing) = report_with(&out, target);
    let agent_dir = report.parent().expect("its agent directory").to_path_buf();
    let agent = agent_dir
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let agent_text = agent_dir.to_string_lossy().into_owned();
    let before = tree_of(&out);
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--check", &agent_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("PASSED: the report of {agent}")),
        "{stdout}"
    );
    assert_eq!(
        tree_of(&out),
        before,
        "a passing check changed the work list"
    );

    // The target's line removed, and a line of another agent's report removed too.
    let line = report_line(&passing, target);
    std::fs::write(&report, passing.replace(&format!("{line}\n"), "")).expect("a failing report");
    let other = std::fs::read_dir(&out)
        .expect("the work list")
        .flatten()
        .map(|e| e.path().join("report.md"))
        .find(|r| r.exists() && r != &report)
        .expect("a second agent");
    let other_text = std::fs::read_to_string(&other).expect("its report");
    let other_line = other_text
        .lines()
        .find(|l| l.starts_with("- ") && l.contains(" | verdict: "))
        .expect("a verdict line")
        .to_string();
    std::fs::write(&other, other_text.replace(&format!("{other_line}\n"), ""))
        .expect("a second failing report");
    let before = tree_of(&out);
    let (checked, stderr, code) = sandbox.run(&["worklist", "--check", &agent_text]);
    assert_eq!(code, 1, "{checked}{stderr}");
    assert_eq!(
        tree_of(&out),
        before,
        "a failing check changed the work list"
    );
    let (verified, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{verified}{stderr}");
    let findings = |text: &str, prefix: &str| -> Vec<String> {
        text.lines()
            .filter(|l| l.starts_with(prefix))
            .map(str::to_string)
            .collect()
    };
    // The report is named as the system writes its path under the work list's directory.
    let own = format!("{agent}{}", std::path::MAIN_SEPARATOR);
    assert!(!findings(&verified, &own).is_empty(), "{verified}");
    assert_eq!(findings(&checked, &own), findings(&verified, &own));
    assert_eq!(
        findings(&checked, "agent-").len(),
        findings(&checked, &own).len(),
        "the check printed another agent's findings: {checked}"
    );
    assert!(
        findings(&verified, "agent-").len() > findings(&verified, &own).len(),
        "the second agent's report does not fail: {verified}"
    );

    let unknown = out.join("agent-999").to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--check", &unknown]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("names no agent `agent-999`"), "{stderr}");
}

/// The outputs are the snapshot's text, not the tree's: an entry edited after `--out`, given an
/// act verdict so that its verdict file holds its text, beside a light verdict, is written as `--out` saw it, since
/// `--verify` reads no model; and a passing run prints the count of each subject's verdicts and
/// of its act verdicts, and of the generated lines. A snapshot that lacks an entry `agents.txt`
/// lists, as one an older `--out` wrote, stops the run before any report is judged, with exit 2,
/// no `PASSED` line, and none of the outputs of the passing run before it; one cut short, or one
/// whose entry lacks its second block, as an older `--out` wrote it, is refused the same way, and
/// so is one that opens with no account of the search, as an `--out` before the selection wrote
/// it. Mutations checked, in `verify` of `path@query@src/worklist/judge.rs`: `if !missing.is_empty() {` made
/// `if false {`, which reaches the lookup of the missing entry; and, in the count line of each
/// subject, `{count}` made `0`, `{acts}` made `0`, `{acts}` made `{count}`, and `{count}` made
/// `{acts}`; each caught.
#[test]
fn worklist_verify_writes_from_the_snapshot_and_refuses_one_that_lacks_an_entry() {
    let (sandbox, out) = worklist_project("worklist-snapshot-gap");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(&sandbox, &["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    fill_unrelated(&out);
    let head = "design@core-mock@first-head";
    let (report, text) = report_with(&out, head);
    let quote = worklist_quotes(&out)[head].clone();
    std::fs::write(
        &report,
        text.replace(
            &report_line(&text, head),
            &format!(
                "- {head} | verdict: conflicts | against: whole-work | action: check-reversal | \
                 owner-question: | quote: {quote} | reason: it bears"
            ),
        ),
    )
    .expect("a report on the head");
    // A light verdict beside it, so the count of verdicts and that of act verdicts differ.
    let issue = "issue@core-mock@on-the-head";
    let (report, text) = report_with(&out, issue);
    let quote = worklist_quotes(&out)[issue].clone();
    std::fs::write(
        &report,
        text.replace(
            &report_line(&text, issue),
            &format!(
                "- {issue} | verdict: touches | against: whole-work | action: respect | \
                 owner-question: | quote: {quote} | reason: it bears too"
            ),
        ),
    )
    .expect("a report on the issue");
    sandbox.write(
        "docs/design.md",
        &WORKLIST_DESIGN.replace("It serves", "EDITED AFTER THE WORK LIST. It serves"),
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "2 verdicts against whole-work, 1 of them act verdicts, in {}",
            out.join("verdicts-whole-work.md").display()
        )) && stdout.contains(&format!(
            "2 lines in {}",
            out.join("generated-lines.md").display()
        )),
        "{stdout}"
    );
    let verdicts = std::fs::read_to_string(out.join("verdicts-whole-work.md")).expect("verdicts");
    assert!(
        verdicts.contains("It serves `goal@fine-goal`"),
        "{verdicts}"
    );
    assert!(
        !verdicts.contains("EDITED AFTER THE WORK LIST"),
        "{verdicts}"
    );

    let shown = std::fs::read_to_string(out.join("shown.md")).expect("shown.md");
    let start = shown
        .find(&format!("=== {head}\n"))
        .expect("the head's entry");
    let end = shown[start + 4..]
        .find("\n=== ")
        .map(|i| start + 4 + i + 1)
        .unwrap_or(shown.len());
    let lacking = format!("{}{}", &shown[..start], &shown[end..]);
    // Cut short: its last fence never closed.
    let cut = shown[..shown.trim_end().rfind('\n').expect("a last line")].to_string();
    // One block per entry, as an older `--out` wrote it, under the account of the search.
    let account = &shown[..shown.find("=== ").expect("an entry")];
    let one_block: String =
        std::iter::once(account.to_string())
            .chain(worklist_snapshot(&out).iter().map(|(r, own, inbound)| {
                format!("=== {r}\n\n````text\n{own}\n\n{inbound}\n````\n\n")
            }))
            .collect();
    // No account of the search, as an `--out` before the selection wrote it.
    let no_account = shown[shown.find("=== ").expect("an entry")..].to_string();
    for (snapshot, expected) in [
        (lacking, format!("lacks {head}")),
        (cut, "cut short".to_string()),
        (one_block, "does not open its two fenced blocks".to_string()),
        (no_account, "holds no account of the search".to_string()),
    ] {
        // Each refusal follows a passing run, whose outputs it must not leave.
        std::fs::write(out.join("shown.md"), &shown).expect("the snapshot restored");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 0, "{stdout}{stderr}");
        std::fs::write(out.join("shown.md"), &snapshot).expect("a refused snapshot");
        let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
        assert_eq!(code, 2, "{expected}: {stdout}{stderr}");
        assert!(!stdout.contains("PASSED"), "{stdout}");
        assert!(
            stderr.contains(&expected) && stderr.contains("--out"),
            "{expected}: {stderr}"
        );
        assert!(
            !out.join("verdicts-whole-work.md").exists()
                && !out.join("generated-lines.md").exists(),
            "{expected}"
        );
    }
}

/// The claim: at a design audit, `--verify` writes `gaps.md`, every verdict but `constrains` and
/// `unrelated` with its entry's text, and `fit-lines.md`, the line of each entry given a verdict
/// other than `unrelated` under the spec cited whole and the `--since` commit named by its
/// subject, in place of `generated-lines.md`, and prints the count of each; and a later run that
/// fails leaves neither. Mutations checked, in `path@query@src/worklist/`: in `outputs`,
/// `match &work.spec {` made to take the arm of a run outside an audit; in `parse_work`,
/// `work.spec = Some(citation.to_string());` made `work.spec = None;`; in `remove_outputs`,
/// `[GENERATED_LINES_FILE, GAPS_FILE, FIT_LINES_FILE]` made `[GENERATED_LINES_FILE]`; and in
/// `verify`, the printed count of gaps made 0; each caught.
#[test]
fn worklist_verify_at_an_audit_writes_the_gaps_and_the_fit_lines() {
    let (sandbox, out) = worklist_audit_project("worklist-audit");
    worklist_commit(&sandbox, "[plans] The spec of the audit");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = worklist_whole(
        &sandbox,
        &[
            "worklist",
            "--out",
            &out_text,
            "--work",
            "docs/plans/an-audit/README.md",
            "--subject",
            "spec-audit",
            "--seeds-from",
            "docs/plans/an-audit/README.md",
            "--since",
            "HEAD",
        ],
    );
    assert_eq!(code, 0, "{stdout}{stderr}");
    let marks = worklist_marks(&out);
    fill_reports(&out, |reference, quote| {
        let (verdict, against, action) = match reference {
            // Cited nowhere in the plan document, so the whole-record run pulls it in.
            "design@core-mock@one-decision" => ("conflicts", "spec-audit", "check-reversal"),
            "issue@core-mock@on-the-goal" => ("touches", "spec-audit", "none"),
            _ if !marks[reference].is_empty() => ("constrains", "spec-audit", "respect"),
            _ => ("unrelated", "-", "none"),
        };
        format!(
            "verdict: {verdict} | against: {against} | action: {action} | owner-question: | \
             quote: {quote} | reason: r"
        )
    });
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        !out.join("generated-lines.md").exists(),
        "no generated lines at an audit"
    );
    let gaps = std::fs::read_to_string(out.join("gaps.md")).expect("gaps.md");
    let headed: Vec<&str> = gaps
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(
        headed,
        [
            "design@core-mock@one-decision",
            "issue@core-mock@on-the-goal"
        ],
        "{gaps}"
    );
    let fit = std::fs::read_to_string(out.join("fit-lines.md")).expect("fit-lines.md");
    assert!(
        fit.starts_with(
            "The fit of `plan@plans@an-audit` to the record, since the commit \
             \"[plans] The spec of the audit\":\n\n"
        ),
        "{fit}"
    );
    assert!(
        fit.contains("- `design@core-mock@first-head` (seed): constrains, respect.\n"),
        "{fit}"
    );
    assert!(
        fit.contains("- `design@core-mock@one-decision` (pull-in): conflicts, check-reversal.\n"),
        "{fit}"
    );
    assert!(
        fit.contains("- `design@core-mock@long-head` (seed): constrains, respect.\n"),
        "every reference of the plan document seeds the audit: {fit}"
    );
    assert!(stdout.contains("2 gaps in "), "{stdout}");
    assert!(
        stdout.contains(" lines in ") && stdout.contains("fit-lines.md"),
        "{stdout}"
    );
    let (report, passing) = report_with(&out, "design@core-mock@one-decision");
    let line = report_line(&passing, "design@core-mock@one-decision");
    std::fs::write(&report, passing.replace(&format!("{line}\n"), "")).expect("a failing report");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!out.join("gaps.md").exists() && !out.join("fit-lines.md").exists());
}

/// The claim: `--left-out` prints exactly the entries of the snapshot's record that the
/// selection did not hold, in the snapshot's order, then their count, and never a pull-in, even
/// one graded `unrelated`; it reads the snapshot alone, so it answers after the reports are
/// judged. Mutation checked: in `left_out_of` of `path@query@src/worklist/left_out.rs`,
/// `.filter(|r| !selected.contains(r.as_str()))` made `.filter(|_| true)`, which lists every
/// entry; caught.
#[test]
fn worklist_left_out_lists_what_the_selection_did_not_hold_and_no_pull_in() {
    let (sandbox, out) = worklist_project("worklist-left-out");
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&[
        "worklist",
        "--out",
        &out_text,
        "--seed",
        "design@core-mock@one-decision",
        "--pull-in",
        "design@widget@gears-turn",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let marks = worklist_marks(&out);
    fill_reports(&out, |reference, quote| {
        let (verdict, against) = if marks[reference].is_empty() {
            ("unrelated", "-")
        } else {
            ("constrains", "-")
        };
        format!(
            "verdict: {verdict} | against: {against} | action: none | owner-question: | quote: \
             {quote} | reason: none"
        )
    });
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--left-out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let record: Vec<String> = worklist_snapshot(&out)
        .into_iter()
        .map(|(r, ..)| r)
        .collect();
    let graded: std::collections::BTreeSet<String> = marks.keys().cloned().collect();
    let expected: Vec<String> = record
        .iter()
        .filter(|r| !graded.contains(*r))
        .cloned()
        .collect();
    let mut lines: Vec<&str> = stdout.lines().collect();
    let count = lines.pop().expect("the count");
    assert_eq!(lines, expected);
    assert!(!lines.contains(&"design@widget@gears-turn"));
    assert!(graded.contains("design@widget@gears-turn"));
    assert_eq!(
        count,
        format!(
            "{} of the record's {} entries left out of the selection",
            expected.len(),
            record.len()
        )
    );
}

/// The claim: a report grading a principle and an assumption sharing the slug `shared-slug`
/// round-trips through `--check` of its agent and `--verify` of the whole list; each of an omitted,
/// a duplicated, a wrong-role and a wrong-action line on the assumption fails both, naming the
/// assumption and not the principle; and a conflict routes by role: on the assumption to
/// `check-reversal`, on a goal to `goal-setting`, each refusing the other's action. The graded
/// identities are compared first with the set the fixture expects, so a pass over an incomplete
/// selection is not taken for one. Plausible wrong implementations this targets, no mutation
/// recorded yet: the two `shared-slug` identities read as one, so a line on one satisfies the
/// other; an assumption given a goal's actions or a tripwire's verdicts; and a goal conflict routed
/// as a premise's.
#[test]
fn worklist_verify_judges_assumption_lines_by_their_own_role_and_route() {
    let (sandbox, out) = worklist_project("worklist-verify-assumption");
    sandbox.write(
        "docs/principles.md",
        "# Principles — core-mock\n\nProse.\n\n\
         ### A shared rule `##shared-slug`\n\nRule one two three.\n\n**Applies to:**\n\n- `*`\n",
    );
    sandbox.write(
        "docs/assumptions.md",
        "# Assumptions — core-mock\n\nProse.\n\n\
         ### A shared premise `##shared-slug`\n\nPremise one two three.\n\n\
         **Applies to:**\n\n- `*`\n",
    );
    sandbox.stage();
    let out_text = out.to_string_lossy().into_owned();
    let (stdout, stderr, code) = sandbox.run(&["worklist", "--out", &out_text]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let scoped: Vec<(String, Vec<String>)> = worklist_marks(&out)
        .into_iter()
        .filter(|(r, _)| !r.starts_with("goal@"))
        .collect();
    assert_eq!(
        scoped.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        ["assumption@shared-slug", "principle@shared-slug"]
    );
    let list = std::fs::read_to_string(out.join("agents.txt")).expect("agents.txt");
    assert!(
        list.lines()
            .any(|l| l.ends_with(" assumption assumption@shared-slug")),
        "{list}"
    );
    fill_unrelated(&out);
    let target = "assumption@shared-slug";
    let (path, text) = report_with(&out, target);
    let agent_text = path
        .parent()
        .expect("its agent")
        .to_string_lossy()
        .into_owned();
    let judge = |args: &[&str]| -> (String, i32) {
        let (stdout, stderr, code) = sandbox.run(args);
        (format!("{stdout}{stderr}"), code)
    };
    for args in [
        ["worklist", "--check", agent_text.as_str()],
        ["worklist", "--verify", out_text.as_str()],
    ] {
        let (said, code) = judge(&args);
        assert_eq!(code, 0, "{args:?}: {said}");
    }

    let line = report_line(&text, target);
    let quote = worklist_quotes(&out)[target].clone();
    // A conflict names what it is against, the whole work where no subject is given.
    let with = |verdict: &str, action: &str| {
        let against = if verdict == "conflicts" {
            "whole-work"
        } else {
            "-"
        };
        text.replace(
            &line,
            &format!(
                "- {target} | verdict: {verdict} | against: {against} | action: {action} | \
                 owner-question: | quote: {quote} | reason: r"
            ),
        )
    };
    let cases: Vec<(String, &str)> = vec![
        (text.replace(&format!("{line}\n"), ""), "has no verdict"),
        (
            text.replace(&line, &format!("{line}\n{line}")),
            "is given 2 verdicts",
        ),
        (
            with("fires", "rule-before-work"),
            "`fires` is no verdict for the role `assumption`",
        ),
        (
            with("conflicts", "goal-setting"),
            "`goal-setting` is no action for the verdict `conflicts`",
        ),
    ];
    for (edited, expected) in cases {
        std::fs::write(&path, &edited).expect("an edited report");
        for args in [
            ["worklist", "--check", agent_text.as_str()],
            ["worklist", "--verify", out_text.as_str()],
        ] {
            let (said, code) = judge(&args);
            assert_eq!(code, 1, "{expected}: {args:?}: {said}");
            assert!(
                said.lines()
                    .any(|l| l.contains(expected) && l.contains(target)),
                "{expected} does not name {target}: {said}"
            );
            assert!(
                !said.contains("principle@shared-slug"),
                "the principle is blamed: {said}"
            );
        }
    }
    std::fs::write(&path, with("conflicts", "check-reversal")).expect("a premise conflict");
    let (said, code) = judge(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{said}");

    // The goal's line: a conflict there goes to goal-setting and refuses the reversal check.
    let goal = "goal@top-goal";
    let (goal_path, goal_text) = report_with(&out, goal);
    let goal_line = report_line(&goal_text, goal);
    let goal_quote = worklist_quotes(&out)[goal].clone();
    let goal_with = |action: &str| {
        goal_text.replace(
            &goal_line,
            &format!(
                "- {goal} | verdict: conflicts | against: whole-work | action: {action} | \
                 owner-question: | quote: {goal_quote} | reason: r"
            ),
        )
    };
    std::fs::write(&goal_path, goal_with("check-reversal")).expect("a misrouted goal");
    let (said, code) = judge(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains("`check-reversal` is no action for the verdict `conflicts`"),
        "{said}"
    );
    std::fs::write(&goal_path, goal_with("goal-setting")).expect("a goal conflict");
    let (said, code) = judge(&["worklist", "--verify", &out_text]);
    assert_eq!(code, 0, "{said}");
}
