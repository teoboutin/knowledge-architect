use super::*;

/// The claim: a verdict line parses its six fields in their order, after an optional seed
/// field, with a quotation and a reason that hold ` | `, and `-` as no subject; a line with a
/// field missing or out of order, ` | quote:` or ` | reason:` twice, or a reason holding
/// ` | quote:`, does not parse. Mutations checked: in `parse_fields`, the test of the
/// owner-question and the quotation, `owner_question.contains(" | quote:")
/// || quote.contains(" | reason:")`, made `false`; `rest.rsplit_once(" | reason:")?` made `rest.split_once(" | reason:")?`;
/// `"-" => None,` made `"-!" => None,`; the clause `|| reason.contains(" | quote:")` removed;
/// each caught.
#[test]
fn a_verdict_line_parses_its_fields_in_order_and_refuses_an_ambiguous_one() {
    let full = "is a seed | verdict: constrains | against: one-thread, two-thread | action: \
                respect | owner-question: which one? | quote: | a | b | table row | reason: it \
                limits a | b";
    assert_eq!(
        parse_fields(full),
        Some(Verdict {
            verdict: "constrains".into(),
            against: Some(vec!["one-thread".into(), "two-thread".into()]),
            action: "respect".into(),
            owner_question: "which one?".into(),
            quote: "| a | b | table row".into(),
            reason: "it limits a | b".into(),
        })
    );
    let empty = parse_fields(
        "verdict: unrelated | against: - | action: none | owner-question: | quote: q | reason:",
    )
    .expect("a line with empty fields");
    assert_eq!((empty.against, empty.owner_question.as_str()), (None, ""));
    for refused in [
        // The reason missing.
        "verdict: unrelated | against: - | action: none | owner-question: | quote: q",
        // The quotation before the owner-question.
        "verdict: unrelated | against: - | action: none | quote: q | owner-question: | reason: r",
        // The action before `against`.
        "verdict: unrelated | action: none | against: - | owner-question: | quote: q | reason: r",
        "verdict: unrelated | against: - | action: none | owner-question: a | quote: b | \
         quote: c | reason: r",
        "verdict: unrelated | against: - | action: none | owner-question: | quote: a | \
         reason: b | reason: r",
        // A reason holding the quotation's mark.
        "verdict: unrelated | against: - | action: none | owner-question: | quote: a | \
         reason: r | quote: b",
    ] {
        assert_eq!(parse_fields(refused), None, "{refused}");
    }
}

/// The claim: `judge` refuses an empty verdict, a verdict outside its register's set and an
/// action outside its verdict's, `conflicts` taking `goal-setting` on a goal and
/// `check-reversal` elsewhere. Mutations checked: in `verdicts`, `Role::Rejected => &["brings-back", ...`
/// made to admit `conflicts` too; in `actions`, `"conflicts" if role == Role::Goal` made
/// `"conflicts" if false`; in `judge`, `if !admitted.contains(&fields.action.as_str()) {` made
/// `if false {`, and `if verdict.is_empty() {` made `if false {`, which names the empty verdict
/// as no verdict of the role; each caught.
#[test]
fn judge_refuses_a_verdict_outside_its_register_and_an_action_outside_its_verdict() {
    let ok = |role, verdict, action| {
        findings(role, &line(verdict, "one-thread", action, QUOTE, "r")).is_empty()
    };
    assert!(ok(Role::Unit, "conflicts", "check-reversal"));
    assert!(ok(Role::Goal, "conflicts", "goal-setting"));
    assert!(!ok(Role::Goal, "conflicts", "check-reversal"));
    assert!(!ok(Role::Unit, "conflicts", "goal-setting"));
    assert!(ok(Role::Rejected, "brings-back", "new-argument-needed"));
    assert!(!ok(Role::Rejected, "conflicts", "check-reversal"));
    assert!(!ok(Role::Unit, "fires", "rule-before-work"));
    assert!(ok(Role::Tripwire, "fires", "rule-before-work"));
    assert!(!ok(Role::Tripwire, "fires", "respect"));
    assert!(ok(Role::Issue, "trigger-met", "rule-before-work"));
    assert!(ok(Role::Issue, "touches", "none"));
    assert!(!ok(Role::Issue, "closes", "respect"));
    let refused = findings(Role::Unit, &line("fires", "one-thread", "none", QUOTE, "r"));
    assert!(
        refused[0].contains("`fires` is no verdict for the role `unit`"),
        "{refused:?}"
    );
    let refused = findings(
        Role::Issue,
        &line("closes", "one-thread", "none", QUOTE, "r"),
    );
    assert!(
        refused[0].contains("`none` is no action for the verdict `closes`"),
        "{refused:?}"
    );
    let refused = findings(Role::Unit, &line("", "one-thread", "none", QUOTE, "r"));
    assert_eq!(
        refused,
        ["r:1  x@a@b has no verdict: give one of constrains, conflicts, unrelated"]
    );
}

/// The claim: `against` names subjects of the work, or is `-` on `unrelated` and on
/// `constrains` with `none` alone. Mutations checked: in `judge`, the subject test
/// `.filter(|s| !subjects.contains(s))` made `.filter(|_| false)`; in the test of `-`,
/// `(verdict == "constrains" && fields.action == "none")` made `(verdict == "constrains")`,
/// which admits `-` on `constrains` with `respect`; and the guard of the empty arm,
/// `Some(named) if named.is_empty()`, made `Some(named) if false`; each caught.
#[test]
fn judge_holds_against_to_the_subjects_of_the_work() {
    let at = |verdict, against, action| {
        findings(Role::Unit, &line(verdict, against, action, QUOTE, "r"))
    };
    assert!(at("constrains", "one-thread", "respect").is_empty());
    assert!(at("constrains", "-", "none").is_empty());
    assert!(at("unrelated", "-", "none").is_empty());
    assert!(at("constrains", "-", "respect")[0].contains("`against: -` goes with"));
    assert!(at("conflicts", "-", "check-reversal")[0].contains("`against: -` goes with"));
    assert!(at("constrains", "two-thread", "respect")[0]
        .contains("`two-thread` is no subject of the work: give one of one-thread"));
    assert!(at("constrains", "", "respect")[0].contains("names no subject"));
}

/// The claim: the quotation is owed on every line, `unrelated` included; its words are a run
/// of the body's whole words, whatever whitespace separates them, so a quotation that starts or
/// ends inside a word is not found; it holds at least eight words, or all of a shorter body's;
/// and the reason is owed on every line. Mutations checked: in `judge`,
/// `} else if !body.windows(words).any(|run| run == quote.as_slice()) {` made
/// `} else if false {`; `if words == 0 {` made `if false {`, which names the empty quotation
/// by the count of its words instead; `words < owed` made `words < 1`; `QUOTE_WORDS.min(` made
/// `QUOTE_WORDS.max(`, which refuses all of a short body; the whole-word match made the
/// substring match of before, `body.join(" ").contains(&quote.join(" "))`, which finds the
/// fragments; and `if fields.reason.is_empty() {` made `if false {`; each caught. In
/// `quotation_miss`: `!body.contains(w)` made `body.contains(w)`, and the arm naming the body
/// word holding a cut word made the arm of a word not in the text, and the search for the
/// missing word made to start from the end, each caught.
#[test]
fn judge_owes_a_quotation_of_the_body_and_a_reason_on_every_line() {
    let with = |quote, reason| findings(Role::Unit, &line("unrelated", "-", "none", quote, reason));
    assert!(with(QUOTE, "r").is_empty());
    // Across the body's line break, whatever whitespace the quotation puts between words.
    assert!(with("`##a-head` It serves the work of the   project.", "r").is_empty());
    assert!(with("", "r")[0].contains("has no quotation"));
    let not_in = "the quotation is not in the entry's own text";
    assert!(with("A head `##a-head` It serves the work of the world", "r")[0].contains(not_in));
    // Eight words that start inside `head` and end inside `project.`.
    assert!(with("ead `##a-head` It serves the work of the proj", "r")[0].contains(not_in));
    assert!(with("A head `##a-head` It serves the work", "r")[0]
        .contains("the quotation holds 7 words"));
    assert!(with(QUOTE, "")[0].contains("has no reason"));
    // The refusal says what keeps the words from being found, and from which line not to copy.
    let cut = &with("A head `##a-head` It serves the work of the project", "r")[0];
    assert!(
        cut.contains("its word `project` is part of the word `project.` there"),
        "{cut}"
    );
    assert!(cut.contains("its heading included, never from the line naming the entry"));
    assert!(
        with("A head `##a-head` It serves the work of the world", "r")[0]
            .contains("its word `world` is not in the text")
    );
    // Two words missing: the first is named.
    assert!(
        with("A head `##a-head` It serves the earth of the world", "r")[0]
            .contains("its word `earth` is not in the text")
    );
    assert!(with("head A `##a-head` It serves the work of the", "r")[0]
        .contains("each of its words is in the text, but not in this order"));
    let short = |quote| {
        judge(
            "r:1",
            "x@a@b",
            &plain(Role::Unit),
            &line("unrelated", "-", "none", quote, "r"),
            &["one-thread".to_string()],
            "### A head `##a-head`\n",
        )
    };
    assert!(short("### A head `##a-head`").is_empty());
    // As many words as the short body, the first a fragment of its first word.
    assert!(short("# A head `##a-head`")[0].contains(not_in));
    assert!(short("A head `##a-head`")[0].contains("the quotation holds 3 words"));
}

/// The claim: a seed, and an entry citing one, are never `unrelated`. Mutation checked: in
/// `judge`, `if verdict == "unrelated" && (entry.seed || entry.cites_seed) {` made
/// `if verdict == "unrelated" && entry.seed {`, which passes the citer; caught.
#[test]
fn judge_refuses_a_seed_or_its_citer_given_unrelated() {
    for (seed, cites_seed, what) in [(true, false, "is a seed"), (false, true, "cites a seed")] {
        let entry = Listed {
            role: Role::Issue,
            seed,
            cites_seed,
            changed: false,
        };
        let at = |verdict, action| {
            judge(
                "r:1",
                "x@a@b",
                &entry,
                &line(verdict, "-", action, QUOTE, "r"),
                &["one-thread".to_string()],
                BODY,
            )
        };
        assert!(at("unrelated", "none")[0].contains(&format!("x@a@b {what}, so it is never")));
        assert!(at("constrains", "none").is_empty());
    }
}

/// The claim: a line of `agents.txt` takes a seed mark, then a changed-since mark, each where it
/// applies, and no other word. Mutation checked: in `listed`, the arm
/// `[mark, CHANGED_MARK] => (Some(*mark), true),` removed, which refuses a seed that changed;
/// caught.
#[test]
fn a_listed_entry_takes_a_seed_mark_then_a_changed_since_mark() {
    let marked = |seed, cites_seed, changed| {
        Some(Listed {
            role: Role::Unit,
            seed,
            cites_seed,
            changed,
        })
    };
    assert_eq!(listed(Role::Unit, &[]), marked(false, false, false));
    assert_eq!(listed(Role::Unit, &["seed"]), marked(true, false, false));
    assert_eq!(
        listed(Role::Unit, &["cites-seed", "changed-since"]),
        marked(false, true, true)
    );
    assert_eq!(
        listed(Role::Unit, &["changed-since"]),
        marked(false, false, true)
    );
    assert_eq!(listed(Role::Unit, &["changed-since", "seed"]), None);
    assert_eq!(listed(Role::Unit, &["seed", "cites-seed"]), None);
    assert_eq!(listed(Role::Unit, &["other"]), None);
}

/// The claim: `work.txt` gives its subjects in its order, its `work` lines skipped, and refuses
/// any other line, a subject that is no id, a subject listed twice, a second `spec` line, a
/// second `since` line, and a `spec` line that is not a citation of three non-empty parts then
/// a path. Mutations checked, in `parse_work`: `if work.spec.is_some() {` made `if false {`;
/// `if work.since.is_some() {` made `if false {`; `c.split('@').count() == 3` made `true`;
/// `c.split('@').all(|part| !part.is_empty())` made `true`; `!path.is_empty()` made `true`;
/// each caught. Mutations checked earlier, in
/// `parse_work`: the arm `Some(s) if work.subjects.iter().any(|t| t == s) => {` made
/// `Some(s) if false => {`, which lists the subject twice; `Some(s) if
/// crate::model::table::is_entry_id(s) =>` made `Some(s) if true =>`; and
/// `if line.starts_with("work ") {` made `if line.starts_with("work") {`, which skips a line
/// `workers`; each caught.
#[test]
fn the_work_file_gives_each_subject_once_and_refuses_any_other_line() {
    assert_eq!(
        parse_work("work /a/draft.md\nsubject one-thread\nsubject two-thread\n")
            .map(|w| w.subjects),
        Ok(vec!["one-thread".to_string(), "two-thread".to_string()])
    );
    assert_eq!(
        parse_work("spec spec@plans@x /a.md\nspec spec@plans@y /b.md\n").err(),
        Some(":2: a second `spec` line".to_string())
    );
    assert_eq!(
        parse_work("since one\nsince two\n").err(),
        Some(":2: a second `since` line".to_string())
    );
    for malformed in [
        "spec x.md\n",
        "spec \n",
        "spec a@b /p.md\n",
        "spec a@@c /p.md\n",
        "spec a@b@c \n",
    ] {
        assert_eq!(
            parse_work(malformed).err(),
            Some(":1: not a line `spec <citation> <path>`".to_string()),
            "{malformed}"
        );
    }
    assert_eq!(
        parse_work("subject one-thread\nsubject one-thread\n").err(),
        Some(":2: the subject one-thread is listed twice".to_string())
    );
    for refused in [
        "subject Not_an_id\n",
        "subject one\n",
        "workers\n",
        "specs x.md\n",
    ] {
        assert_eq!(
            parse_work(refused).err(),
            Some(
                ":1: not a line `work <path>`, `subject <id>`, `spec <citation> <path>` or \
                 `since <subject>`"
                    .to_string()
            ),
            "{refused}"
        );
    }
}

/// The claim: the snapshot gives each entry its own text and its inbound list, read up to a
/// closing fence of the length that opened it, three backticks included, and refuses an entry
/// with one block or one cut short. Mutations checked, in `parse_snapshot`: `f.len() >= 3` made
/// `f.len() >= 4`, which refuses a fence of three; and `for _ in 0..2 {` made `for _ in 0..1 {`;
/// each caught.
#[test]
fn the_snapshot_gives_each_entry_its_two_blocks() {
    let text = "=== x@a@b\n\n```text\nx@a@b  docs/x.md:1\n\n````\nbody\n```\n\n```text\n\
                referenced by nothing\n```\n\n";
    let shown = parse_snapshot(text).expect("a snapshot");
    assert_eq!(
        (shown["x@a@b"].own.as_str(), shown["x@a@b"].inbound.as_str()),
        ("x@a@b  docs/x.md:1\n\n````\nbody", "referenced by nothing")
    );
    let one_block = "=== x@a@b\n\n```text\nown\n```\n\n=== y@a@b\n\n```text\nown\n```\n";
    assert!(parse_snapshot(one_block)
        .is_err_and(|e| e.contains("x@a@b does not open its two fenced blocks")));
    assert!(parse_snapshot("=== x@a@b\n\n```text\nown\n")
        .is_err_and(|e| e.contains("x@a@b is cut short")));
}
