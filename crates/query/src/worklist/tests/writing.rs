use super::*;

/// The claim: a group is named only where its own words exceed the bound, each kind by its own
/// notice. Mutation checked: `if own <= bound {` made `if false {`, which names a group at the
/// bound; caught.
#[test]
fn a_notice_names_a_group_whose_own_words_exceed_the_bound() {
    assert_eq!(notice(&group(graph::GroupKind::Cluster), 10, 10), None);
    assert_eq!(
        notice(&group(graph::GroupKind::Cluster), 11, 10).as_deref(),
        Some(
            "notice: the cluster \"a-unit :: A subject\" holds 11 words, above the 10-word \
             bound: split its subject into subjects read apart"
        )
    );
    assert!(notice(&group(graph::GroupKind::Remainder), 11, 10)
        .is_some_and(|n| n.starts_with("notice: the remainder of a-unit holds 11 words")));
    assert!(notice(&group(graph::GroupKind::Goals), 11, 10).is_some_and(
        |n| n.starts_with("notice: the goals of \"a-unit :: A subject\" hold 11 words")
    ));
}

/// The claim: a file of the work given twice is listed and counted once, the files listed in
/// the order first given, its words those of every file kept; and the bound left is the bound
/// less those words, none where the work holds more. Mutations checked, in `work_load`:
/// `if paths.contains(real) {` made `if false {`, which lists `a.md` twice and counts 8 words;
/// `paths.push(real.clone());` made `paths.insert(0, real.clone());`, which lists `b.md` first;
/// `words += text.split_whitespace().count();` made
/// `words = text.split_whitespace().count();`, which counts 2 words; and
/// `(paths, words, bound.saturating_sub(words))` made `(paths, words, bound + 0 * words)`,
/// which leaves the whole bound; each caught.
#[test]
fn the_work_counts_each_file_once_and_comes_out_of_the_bound() {
    let a = PathBuf::from("/w/a.md");
    let b = PathBuf::from("/w/b.md");
    let files = [
        (a.clone(), "one two three".to_string()),
        (b.clone(), "four five".to_string()),
        (a.clone(), "one two three".to_string()),
    ];
    assert_eq!(work_load(&files, 10), (vec![a.clone(), b.clone()], 5, 5));
    assert_eq!(work_load(&files, 4), (vec![a, b], 5, 0));
    assert_eq!(work_load(&[], 10), (Vec::new(), 0, 10));
}

/// The claim: `work.txt` lists each file of the work, then each subject once, in the order
/// given, and `whole-work` where no subject is given. Mutations checked: in `work_subjects`, the
/// filter `.filter(|s| seen.insert(s))` made `.filter(|_| true)`, which lists a subject twice;
/// and `if named.is_empty() {` made `if false {`, which lists no subject; each caught.
#[test]
fn the_work_file_lists_the_work_then_each_subject_once() {
    let work = [PathBuf::from("/a/draft.md")];
    let subjects = ["second-thread", "first-thread", "second-thread"].map(String::from);
    assert_eq!(
        work_text(&work, &subjects, None, None),
        "work /a/draft.md\nsubject second-thread\nsubject first-thread\n"
    );
    assert_eq!(work_text(&[], &[], None, None), "subject whole-work\n");
}

/// The claim: at a design audit, `work.txt` gives the plan document's citation and its path,
/// then the `--since` commit's subject, after the subjects, and `parse_work` reads them back,
/// the path and the subject holding spaces. Mutations checked: in `work_text`,
/// `if let Some((citation, path)) = plan {` made `... = plan.filter(|_| false) {`, which
/// writes no `spec` line, and `if let Some(subject) = since {` made
/// `... = since.filter(|_| false) {`, which writes no `since` line; in `parse_work`,
/// `work.spec = Some(citation.to_string());` made `work.spec = None;`, and
/// `work.since = Some(subject.to_string());` made `work.since = None;`; each caught.
#[test]
fn the_work_file_names_the_audit_s_plan_document_and_commit() {
    let text = work_text(
        &[PathBuf::from("/a/x.md")],
        &["spec-audit".to_string()],
        Some((
            "spec@plans@x",
            Path::new("/a b/docs/plans/specs/x/README.md"),
        )),
        Some("[query] A subject | with a bar"),
    );
    assert_eq!(
        text,
        "work /a/x.md\nsubject spec-audit\nspec spec@plans@x /a b/docs/plans/specs/x/README.md\n\
         since [query] A subject | with a bar\n"
    );
    assert_eq!(
        parse_work(&text),
        Ok(Work {
            subjects: vec!["spec-audit".to_string()],
            spec: Some("spec@plans@x".to_string()),
            since: Some("[query] A subject | with a bar".to_string()),
        })
    );
}

/// The claim: a commit's subject is its message's first paragraph, its lines joined by one
/// space, as git's `%s` gives it. Mutation checked: in `subject_of`,
/// `.take_while(|l| !l.is_empty())` made `.take(1)`; caught.
#[test]
fn a_commit_s_subject_is_its_first_paragraph() {
    assert_eq!(subject_of("One line\n\nA body.\n"), "One line");
    assert_eq!(subject_of("Two\nlines\n\nA body."), "Two lines");
    assert_eq!(subject_of(""), "");
}

/// The claim: `render` writes a directory goals home's `README.md` once in a goal agent's
/// `entries.md`, under its first goals heading, though the agent grades two goals files, and gives
/// it to no principle agent. Mutations checked: in `render`, `if !home.is_empty() && !home_given {`
/// made `if !home.is_empty() {`; in `graph`, the goals group's `home_prose: if role == Role::Goal {`
/// made `home_prose: if true {`; each caught.
#[test]
fn a_goals_home_s_readme_is_written_once_for_a_goal_agent_and_never_for_a_principle_agent() {
    let (model, anchors, entities) = table_of(&[
        (
            "docs/goals/README.md",
            "# Goals\n\n- [Ends](ends.md)\n- [Means](means.md)\n\nA wug counts.\n",
        ),
        (
            "docs/goals/ends.md",
            "# Ends\n\n## A top goal `##top-goal`\n\nThe top.\n",
        ),
        (
            "docs/goals/means.md",
            "# Means\n\n## A means goal `##means-goal`\n\nThe means.\n",
        ),
        (
            "docs/principles.md",
            "# Principles\n\n### A principle `##a-principle`\n\n**Constrains:**\n\n- `*`\n",
        ),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let kind_of = |kind: graph::GroupKind| -> Vec<usize> {
        (0..graph.groups.len())
            .filter(|&g| graph.groups[g].kind == kind)
            .collect()
    };
    let goals = kind_of(graph::GroupKind::Goals);
    let principles = kind_of(graph::GroupKind::Principles);
    assert_eq!((goals.len(), principles.len()), (2, 1));
    let files = render(
        &graph,
        &[goals, principles],
        &BTreeSet::new(),
        &BTreeSet::new(),
        &["whole-work"],
    );
    let entries = |agent: &str| {
        &files
            .iter()
            .find(|(p, _)| p == &Path::new(agent).join("entries.md"))
            .expect(agent)
            .1
    };
    let goal_agent = entries("agent-1");
    assert_eq!(
        goal_agent.matches("A wug counts.").count(),
        1,
        "{goal_agent}"
    );
    let heading = goal_agent.find("## Goals: ").expect("a goals heading");
    assert!(
        heading < goal_agent.find("A wug counts.").expect("the README"),
        "{goal_agent}"
    );
    assert!(
        !entries("agent-2").contains("A wug counts."),
        "{}",
        entries("agent-2")
    );
}

/// The claim: `write_all` writes every file, or, where a write fails, leaves none of those it
/// wrote. The write is made to fail by a name under a directory that does not exist. Mutation
/// checked: in `write_all`, `for (written, _) in &files[..=n] {` made
/// `for (written, _) in &files[..0] {`, which leaves the first file; caught.
#[test]
fn write_all_writes_every_file_or_leaves_none() {
    let scratch =
        tempfile::TempDir::with_prefix("klarch-worklist-write-all-").expect("a scratch directory");
    let dir = scratch.path();
    let files = |second: &str| {
        vec![
            ("first.md".to_string(), "one".to_string()),
            (second.to_string(), "two".to_string()),
        ]
    };
    assert_eq!(write_all(dir, &files("second.md")), Ok(()));
    assert_eq!(
        std::fs::read_to_string(dir.join("second.md"))
            .as_deref()
            .ok(),
        Some("two")
    );
    std::fs::remove_file(dir.join("first.md")).expect("the first file removed");
    let failed = write_all(dir, &files("missing/second.md"));
    assert!(
        failed
            .as_ref()
            .is_err_and(|e| e.contains("missing/second.md")),
        "{failed:?}"
    );
    assert!(!dir.join("first.md").exists());
}

/// The claim, per `design@query@searcher-given-an-issue-up-to-its-supplement`: a searcher is given
/// an issue entry up to its `## Supplement`, then the line that stands for the rest, and the
/// entry's load is the words of that text; an entry with no supplement is given whole. Mutations
/// checked with `cargo x mutate`, each caught: in `entry_block`, `&entry.given` made
/// `entry.record.body.trim_end()`; in `graph`, `given.split_whitespace().count()` made
/// `record.body.split_whitespace().count()`.
#[test]
fn a_searcher_is_given_an_issue_up_to_its_supplement_and_its_load_counts_that() {
    let issue = "---\nkind: todo\n---\n# A long thing\n\n## Summary\n\nIt is long.\n\n\
                 ## Supplement\n\none two three four five six seven eight nine ten eleven twelve \
                 thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty, see \
                 `design@a-project@h-one`.\n";
    let (model, anchors, entities) = table_of(&[
        (
            "docs/design.md",
            "# Design\n\n## First\n\n### One head `##h-one`\n\nOne.\n",
        ),
        ("docs/open-issues/a-long-thing.md", issue),
    ]);
    let graph = graph::graph(&model, &anchors, &entities, "cargo klarch");
    let at = |reference: &str| {
        graph
            .entries
            .iter()
            .find(|e| e.reference() == reference)
            .expect("an entry")
    };
    let entry = at("issue@a-project@a-long-thing");
    let block = super::super::write::entry_block(entry, false);
    assert!(
        block.contains(
            "It is long.\n\n(`## Supplement` omitted: 22 words, citing `design@a-project@h-one`; \
             `cargo klarch show issue@a-project@a-long-thing` prints the entry whole)"
        ),
        "{block}"
    );
    assert!(!block.contains("twenty"), "{block}");
    assert_eq!(entry.words, entry.given.split_whitespace().count());
    assert!(entry.words < issue.split_whitespace().count());
    let head = at("design@a-project@h-one");
    assert_eq!(head.given, head.record.body.trim_end());
}
