use super::*;

/// The claim: a report's verdict lines end at the first of its two closing sections, in either
/// order, a list item under `## Met outside the task` ahead of `## Decided` read as no verdict;
/// both sections are owed; each entry given owes one verdict; a `graded above` line names an
/// entry given; and the first line that cannot be parsed is the `Err`, by its line. Mutations
/// checked: in `closing_heading`, which `judge_report` asks, `[DECIDED, MET_OUTSIDE]` made
/// `[DECIDED]`, which parses the list item and stops; in `judge_report`,
/// `for section in [DECIDED, MET_OUTSIDE] {` made `for section in [MET_OUTSIDE] {`, and
/// `closing_heading(l) == Some(section)` made `closing_heading(l).is_some()`, which takes either
/// section for the one owed; each caught.
#[test]
fn a_report_s_verdict_lines_end_at_either_closing_section_and_owe_both() {
    let listed: BTreeMap<String, Listed> = ["a@x@one", "a@x@two"]
        .map(|r| (r.to_string(), plain(Role::Unit)))
        .into_iter()
        .collect();
    let subjects = ["one-thread".to_string()];
    let judged = |text: &str| {
        judge_report(
            "agent-1/report.md",
            "agent-1",
            text,
            &listed,
            &subjects,
            &shown_ab(),
        )
    };
    let both = format!("{}{}", passing("a@x@one"), passing("a@x@two"));
    for closing in [
        "## Decided\n\n- a decision\n\n## Met outside the task\n\n- a thing met\n",
        "## Met outside the task\n\n- a thing met\n\n## Decided\n\n- a decision\n",
    ] {
        let (found, verdicts) = judged(&report(&both, closing)).expect("a report");
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(verdicts.len(), 2);
    }
    let (found, _) = judged(&report(&both, "## Met outside the task\n")).expect("a report");
    assert_eq!(
        found,
        [
            "agent-1/report.md  no section `## Decided`: close the report with `## Decided` then \
          `## Met outside the task`, each empty where there is nothing"
        ]
    );
    let lines = format!(
        "{}{}- a@x@two | graded above\n- a@x@three | graded above\n",
        passing("a@x@one"),
        passing("a@x@one")
    );
    let closing = "## Decided\n\n## Met outside the task\n";
    let (found, _) = judged(&report(&lines, closing)).expect("a report");
    assert_eq!(
        found,
        [
            "agent-1/report.md:8  a@x@three is not an entry of agent-1",
            "agent-1/report.md  a@x@one is given 2 verdicts",
            "agent-1/report.md  a@x@two is given to agent-1 and has no verdict",
        ]
    );
    let broken = format!("{}- a@x@two | nonsense\n", passing("a@x@one"));
    assert_eq!(
        judged(&report(&broken, closing)).err(),
        Some("agent-1/report.md:6".to_string())
    );
}

/// The claim: each subject's verdict file holds exactly the verdicts but `unrelated` whose
/// `against` names it, once where it names it twice, the act verdicts first, each with its
/// `===` line, carrying the changed-since mark, its agent's verdict line, and, for an act
/// verdict, its entry's own text and its inbound list fenced; a subject no verdict names gets
/// its heading and its two part headings alone; `generated-lines.md` holds exactly the entries
/// given a verdict other than `unrelated`, `-` included, in the order of `agents.txt`; and the
/// counts, of verdicts and of act verdicts, are those of the files. Mutations checked, in
/// `outputs`: `if verdict.verdict == "unrelated" {` made `if false {`;
/// `files.iter_mut().find(|f| &f.subject == subject)` made `files.iter_mut().find(|_| true)`;
/// `for (agent, reference) in order {` made `for (agent, reference) in given.keys() {`, which
/// sorts `agent-10` before `agent-2`; `if changed {` made `if false {`;
/// `if named.contains(&subject.as_str()) {` made `if false {`; `file.count += 1;` made
/// `file.count += 0;`; and `file.acts += 1;` made `file.acts += 0;`; each caught.
#[test]
fn the_outputs_hold_each_subject_s_verdicts_and_the_generated_lines() {
    let entries = [
        ("agent-2", "d@x@one", "constrains", "a-thread", "respect"),
        (
            "agent-2",
            "d@x@two",
            "conflicts",
            "a-thread, b-thread",
            "check-reversal",
        ),
        ("agent-2", "t@x@wire", "constrains", "-", "none"),
        ("agent-10", "d@x@three", "unrelated", "a-thread", "none"),
        (
            "agent-10",
            "i@x@issue",
            "closes",
            "b-thread, b-thread",
            "close-with-the-work",
        ),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(a, r, ..)| (a.to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (agent, reference, verdict, against, action) in entries {
        let mut entry = plain(Role::Unit);
        entry.changed = reference == "i@x@issue";
        agents
            .entry(agent.to_string())
            .or_default()
            .insert(reference.to_string(), entry);
        given.insert(
            (agent.to_string(), reference.to_string()),
            line(verdict, against, action, QUOTE, "r"),
        );
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\n## A HEADING OF {reference}"),
                inbound: format!("referenced at:\n  docs/{reference}.md:3"),
            },
        );
    }
    let work = Work {
        subjects: ["a-thread", "b-thread", "c-thread"]
            .map(String::from)
            .to_vec(),
        ..Work::default()
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let file = |name: &str| {
        out.files
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("no {name}"))
    };
    let headed = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("=== "))
            .map(String::from)
            .collect()
    };
    let a = file("verdicts-a-thread.md");
    // The act verdict `d@x@two` first, then the light `d@x@one`.
    assert_eq!(headed(a), ["d@x@two", "d@x@one"], "{a}");
    let b = file("verdicts-b-thread.md");
    assert_eq!(headed(b), ["d@x@two", "i@x@issue  changed-since"], "{b}");
    assert_eq!(
        file("verdicts-c-thread.md"),
        "# The verdicts against `c-thread`\n\n## Act verdicts\n\n## Light verdicts\n"
    );
    assert!(
        b.contains(&format!(
            "agent-2: verdict: conflicts | against: a-thread, b-thread | action: \
             check-reversal | owner-question: | quote: {QUOTE} | reason: r\n\n```text\n\
             d@x@two  docs/x.md:1\n\n## A HEADING OF d@x@two\n```\n\n```text\n\
             referenced at:\n  docs/d@x@two.md:3\n```\n"
        )),
        "{b}"
    );
    assert_eq!(
        file("generated-lines.md"),
        "- `d@x@one`: constrains, respect.\n- `d@x@two`: conflicts, check-reversal.\n\
         - `t@x@wire`: constrains, none.\n- `i@x@issue`: closes, close-with-the-work.\n"
    );
    assert_eq!(
        out.counts,
        [
            ("a-thread".to_string(), 2, 1),
            ("b-thread".to_string(), 2, 2),
            ("c-thread".to_string(), 0, 0)
        ]
    );
    assert_eq!((out.lines, out.files.len(), out.gaps), (4, 4, None));
}

/// The claim: a report's closing text starts at the first line that is a closing heading once
/// its trailing whitespace is trimmed, `## Decided  ` and a CRLF line end included, and never
/// at an indented one, which is no heading; it runs to the report's end, its trailing
/// whitespace trimmed; and a report with no closing heading has none. Mutations checked, in
/// `closing_heading`: `line.trim_end()` made `line.trim_end_matches('\n')`, which misses
/// both the trailing spaces and the CRLF, and made `line.trim()`, which takes the indented
/// line; each caught.
#[test]
fn the_closing_text_starts_at_the_first_closing_heading_its_trailing_spaces_trimmed() {
    assert_eq!(
        closing_text("- a | b\n   ## Decided\n## Decided  \n\n- d\n## Met outside the task\n\n"),
        "## Decided  \n\n- d\n## Met outside the task"
    );
    assert_eq!(
        closing_text("- a | b\r\n## Met outside the task\r\n\r\n- m\r\n## Decided\r\n"),
        "## Met outside the task\r\n\r\n- m\r\n## Decided"
    );
    assert_eq!(closing_text("- a | b\n## Decided later\n"), "");
}

/// The claim: `closing-sections.md` holds, under its title, every agent of `agents.txt` once,
/// in its order, `agent-2` before `agent-10`, each at its first line there, its lines apart, with its report's
/// text from its first closing section, whichever comes first, to its end, fenced longer than
/// any fence it holds; and an agent whose sections are empty is listed with them empty.
/// Mutations checked, in `closing_sections`:
/// `for (agent, _) in order {` made `for (agent, _) in &order[..order.len() - 1] {`, which
/// skips the last agent; and made `for (agent, _) in closing.iter() {`, which sorts `agent-10`
/// before `agent-2`; and `if reports.contains(&agent.as_str()) {` made
/// `if reports.last() == Some(&agent.as_str()) {`, which lists an agent twice where its lines
/// are apart; each caught.
#[test]
fn the_closing_sections_hold_every_report_s_sections_in_the_order_of_the_list() {
    let names: Vec<String> = (1..=11).map(|n| format!("agent-{n}")).collect();
    // agent-2 grades two entries, so it has two lines in `agents.txt`, apart.
    let mut order: Vec<(String, String)> = names
        .iter()
        .map(|a| (a.clone(), format!("d@x@{a}")))
        .collect();
    // Its second line after agent-3's, so its two lines are not adjacent.
    order.insert(3, ("agent-2".to_string(), "d@x@second".to_string()));
    let empty = "## Decided\n\n## Met outside the task\n";
    let closing: BTreeMap<String, String> = names
        .iter()
        .map(|a| {
            let sections = match a.as_str() {
                "agent-3" => empty.to_string(),
                "agent-5" => format!(
                    "## Met outside the task\n\n- met, run as\n\n```sh\nklarch check\n```\n\n\
                     ## Decided\n\n- decided by {a}\n"
                ),
                _ => format!(
                    "## Decided\n\n- decided by {a}\n\n## Met outside the task\n\n- met by {a}\n"
                ),
            };
            let text = report(&passing(&format!("d@x@{a}")), &sections);
            (a.clone(), closing_text(&text).to_string())
        })
        .collect();
    let (text, reports) = closing_sections(&order, &closing);
    assert_eq!(reports, 11);
    let headed: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(headed, names, "{text}");
    assert!(
        text.starts_with(
            "# The closing sections of the searchers' reports\n\n=== agent-1\n\n```text\n\
             ## Decided\n\n- decided by agent-1\n\n## Met outside the task\n\n\
             - met by agent-1\n```\n\n=== agent-2\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n=== agent-3\n\n```text\n## Decided\n\n## Met outside the task\n```\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "\n=== agent-5\n\n````text\n## Met outside the task\n\n- met, run as\n\n\
             ```sh\nklarch check\n```\n\n## Decided\n\n- decided by agent-5\n````\n"
        ),
        "{text}"
    );
    assert!(text.ends_with("- met by agent-11\n```\n"), "{text}");
}

/// The claim: a verdict file holds, under `## Act verdicts`, every act verdict, in the order of
/// `agents.txt`, each with its fenced text and inbound list, then, under `## Light verdicts`,
/// every light verdict as its `===` line, its changed-since mark included, and its verdict line
/// with its quotation and its reason, with no fence; one verdict of each row of the spec's
/// mapping table, `constrains` and `touches` with `respect` and `none` light where they hold no
/// owner-question and act where they hold one. Mutations checked, in `is_act`:
/// `matches!(verdict.verdict.as_str(), "constrains" | "touches")` made
/// `matches!(verdict.verdict.as_str(), "constrains" | "touches" | "worsens")`, which classes
/// `worsens` as light; and `&& verdict.owner_question.is_empty())` made `)`, which ignores the
/// owner-question; each caught.
#[test]
fn a_verdict_file_holds_its_act_verdicts_whole_then_its_light_verdicts_as_lines() {
    // (reference, verdict, action, owner-question, act)
    let entries = [
        ("x@x@light-c", "constrains", "respect", "", false),
        ("x@x@act-w", "worsens", "none", "", true),
        ("x@x@light-t", "touches", "none", "", false),
        ("x@x@act-c", "conflicts", "check-reversal", "", true),
        ("x@x@act-q", "constrains", "none", "Which reading?", true),
        ("x@x@act-b", "brings-back", "new-argument-needed", "", true),
        ("x@x@light-n", "constrains", "none", "", false),
        ("x@x@act-x", "closes", "close-with-the-work", "", true),
        ("x@x@act-d", "depends-on", "rule-before-work", "", true),
        ("x@x@light-r", "touches", "respect", "", false),
        ("x@x@act-f", "fires", "rule-before-work", "", true),
        ("x@x@act-t", "trigger-met", "rule-before-work", "", true),
        ("x@x@act-g", "conflicts", "goal-setting", "", true),
        ("x@x@none", "unrelated", "none", "", false),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(r, ..)| ("agent-1".to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (reference, verdict, action, question, _) in entries {
        let mut entry = plain(Role::Unit);
        entry.changed = reference == "x@x@light-t";
        agents
            .entry("agent-1".to_string())
            .or_default()
            .insert(reference.to_string(), entry);
        let mut fields = line(verdict, "a-thread", action, QUOTE, "the reason");
        fields.owner_question = question.to_string();
        given.insert(("agent-1".to_string(), reference.to_string()), fields);
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\nThe text of {reference}"),
                inbound: "referenced by nothing".to_string(),
            },
        );
    }
    let work = Work {
        subjects: vec!["a-thread".to_string()],
        ..Work::default()
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let text = &out
        .files
        .iter()
        .find(|(n, _)| n == "verdicts-a-thread.md")
        .expect("the verdict file")
        .1;
    let (act, light) = text
        .split_once("\n## Light verdicts\n")
        .unwrap_or_else(|| panic!("no light part: {text}"));
    let (title, act) = act
        .split_once("\n## Act verdicts\n")
        .unwrap_or_else(|| panic!("no act part: {text}"));
    assert_eq!(title, "# The verdicts against `a-thread`\n");
    let headed = |part: &str| -> Vec<String> {
        part.lines()
            .filter_map(|l| l.strip_prefix("=== "))
            .map(String::from)
            .collect()
    };
    let want = |is_act: bool| -> Vec<String> {
        entries
            .iter()
            .filter(|e| e.4 == is_act && e.1 != "unrelated")
            .map(|e| match e.0 {
                "x@x@light-t" => format!("{}  {CHANGED_MARK}", e.0),
                r => r.to_string(),
            })
            .collect()
    };
    assert_eq!(headed(act), want(true), "{text}");
    assert_eq!(headed(light), want(false), "{text}");
    for (reference, ..) in entries.iter().filter(|e| e.4) {
        assert!(
            act.contains(&format!(
                "```text\n{reference}  docs/x.md:1\n\nThe text of {reference}\n```\n\n\
                 ```text\nreferenced by nothing\n```\n"
            )),
            "{reference}: {act}"
        );
    }
    assert!(
        !light.contains("```") && !light.contains("The text of"),
        "{light}"
    );
    assert!(
        light.contains(&format!(
            "\n=== x@x@light-t  {CHANGED_MARK}\nagent-1: verdict: touches | against: a-thread | \
             action: none | owner-question: | quote: {QUOTE} | reason: the reason\n"
        )),
        "{light}"
    );
    assert_eq!(out.counts, [("a-thread".to_string(), 13, 9)]);
}

/// The claim: at a design audit, `gaps.md` holds exactly the verdicts but `constrains` and
/// `unrelated`, whatever their `against`, `-` and a subject named twice included, each once,
/// in the order of `agents.txt`; `fit-lines.md` holds the generated lines under one line
/// citing the plan document whole and naming the commit by its subject; no
/// `generated-lines.md` is written; and the verdict files are as outside an audit. Mutations
/// checked, in `outputs`: `if verdict.verdict != "constrains" {` made `if true {`, and made
/// `if verdict.verdict == "conflicts" {`; `match &work.spec {` made to take the arm of a run
/// outside an audit; the fit lines' heading made to leave out `{since}`; and
/// `gap_count += 1;` made `gap_count += 0;`; each caught.
#[test]
fn an_audit_s_outputs_hold_its_gaps_and_its_fit_lines() {
    let entries = [
        ("agent-1", "d@x@one", "constrains", "spec-audit", "respect"),
        (
            "agent-1",
            "d@x@two",
            "conflicts",
            "spec-audit",
            "check-reversal",
        ),
        (
            "agent-1",
            "t@x@wire",
            "fires",
            "spec-audit, spec-audit",
            "rule-before-work",
        ),
        ("agent-2", "d@x@three", "unrelated", "-", "none"),
        ("agent-2", "i@x@issue", "touches", "spec-audit", "none"),
    ];
    let order: Vec<(String, String)> = entries
        .iter()
        .map(|(a, r, ..)| (a.to_string(), r.to_string()))
        .collect();
    let mut agents: BTreeMap<String, BTreeMap<String, Listed>> = BTreeMap::new();
    let mut given = BTreeMap::new();
    let mut snapshot = BTreeMap::new();
    for (agent, reference, verdict, against, action) in entries {
        agents
            .entry(agent.to_string())
            .or_default()
            .insert(reference.to_string(), plain(Role::Unit));
        given.insert(
            (agent.to_string(), reference.to_string()),
            line(verdict, against, action, QUOTE, "r"),
        );
        snapshot.insert(
            reference.to_string(),
            Shown {
                own: format!("{reference}  docs/x.md:1\n\nThe text of {reference}"),
                inbound: "referenced by nothing".to_string(),
            },
        );
    }
    let work = Work {
        subjects: vec!["spec-audit".to_string()],
        spec: Some("spec@plans@a-spec".to_string()),
        since: Some("[query] The last change".to_string()),
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &work,
        &Searched::default(),
    );
    let names: Vec<&str> = out.files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        ["verdicts-spec-audit.md", "gaps.md", "fit-lines.md"],
        "no generated-lines.md at an audit"
    );
    let file = |name: &str| &out.files.iter().find(|(n, _)| n == name).expect(name).1;
    let gaps: Vec<&str> = file("gaps.md")
        .lines()
        .filter_map(|l| l.strip_prefix("=== "))
        .collect();
    assert_eq!(gaps, ["d@x@two", "t@x@wire", "i@x@issue"]);
    assert!(file("gaps.md").contains("The text of t@x@wire"));
    // `i@x@issue`, `touches, none`, is a light verdict, whole in `gaps.md` all the same.
    assert!(file("gaps.md").contains("The text of i@x@issue"));
    assert_eq!(
        file("fit-lines.md"),
        "The fit of `spec@plans@a-spec` to the record, since the commit \
         \"[query] The last change\":\n\n\
         - `d@x@one`: constrains, respect.\n- `d@x@two`: conflicts, check-reversal.\n\
         - `t@x@wire`: fires, rule-before-work.\n- `i@x@issue`: touches, none.\n"
    );
    assert_eq!((out.lines, out.gaps), (4, Some(3)));
    let without_since = Work {
        since: None,
        ..work
    };
    let out = outputs(
        &order,
        &agents,
        &given,
        &snapshot,
        &without_since,
        &Searched::default(),
    );
    let fit = &out
        .files
        .iter()
        .find(|(n, _)| n == "fit-lines.md")
        .expect("fit lines")
        .1;
    assert!(
        fit.starts_with("The fit of `spec@plans@a-spec` to the record:\n\n"),
        "{fit}"
    );
}
