use super::*;

/// The claim: the listing gives each entry's title; an issue's trigger, a wrapped line opening
/// `#<id>` kept in it, and its re-entry point from either subsection, in any case, or else from
/// a paragraph: one that opens with a label, `Re-entry point:`, `The re-entry point:` or
/// `**The re-entry point**:`, the label dropped, or else the first that names one in any case, as
/// `Its Re-entry point is` within a paragraph does, each paragraph ending
/// at a heading; a heading in a fenced block read as none; and a tripwire's firing clause up to its
/// next bold label, each its lines joined. Mutations checked, each caught: in `marked`,
/// `} else if is_atx_heading(l) {` made `} else if l.starts_with('#') {`, which cuts the trigger at
/// `#a-thread`, and `let kind = if fenced {` made `let kind = if false {`, which reads the fenced
/// heading as the re-entry point; in `line`, `.or_else(|| re_entry_paragraph(body))` removed;
/// `const RE_ENTRY: [&str; 2] = ["Re-entry", "Re-entry point"];` made
/// `const RE_ENTRY: [&str; 1] = ["Re-entry point"];`, which misses the short subsection; in
/// `re_entry_paragraph`, `p.replace("**", "").to_lowercase()` made `p.clone()`, which misses
/// the phrase in another case; in `label_dropped`, `.or_else(|| after.strip_prefix("**:"))`
/// removed, which keeps `**The re-entry point**:`; `RE_ENTRY_LABELS` made
/// `[&str; 1] = ["Re-entry point"]`, which keeps `The re-entry point:`; in `paragraphs`,
/// `if kind == Kind::Prose && !l.trim().is_empty() {` made
/// `if kind != Kind::Fenced && !l.trim().is_empty() {`, which runs a paragraph on past its
/// heading; and in `firing_clause`, `|| (n > 0 && opens_a_bold_label(l))` removed, which takes the
/// response and the horizon into the firing clause.
#[test]
fn the_title_listing_gives_each_issue_s_trigger_and_re_entry_point_and_each_firing_clause() {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-subsection"),
        "- issue@a-project@by-subsection  By subsection\n  Trigger: The trigger #a-thread whole.\n  \
         Re-entry point: The point.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-short-subsection"),
        "- issue@a-project@by-short-subsection  By short subsection\n  Re-entry point: The \
         short one.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-paragraph"),
        "- issue@a-project@by-paragraph  By paragraph\n  Re-entry point: the next change.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-the-point"),
        "- issue@a-project@by-the-point  By the point\n  Re-entry point: a discussion.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-bold-point"),
        "- issue@a-project@by-a-bold-point  By a bold point\n  Re-entry point: the next audit.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-its-point"),
        "- issue@a-project@by-its-point  By its point\n  Re-entry point: The issue waits. Its \
         Re-entry point is the next change of the parser.\n"
    );
    assert_eq!(
        listed("tripwire@a-project@a-wire"),
        "- tripwire@a-project@a-wire  Guarding the head\n  Fires when: a first line and a \
         second.\n"
    );
    assert_eq!(
        listed("design@a-project@a-head"),
        "- design@a-project@a-head  A head\n"
    );
}

/// The claim: where an issue states its re-entry point in a paragraph that opens with its label,
/// the listing gives that paragraph, though an earlier paragraph names a re-entry point in
/// passing; and it drops the label bold too, `**Re-entry point:**`. Mutations checked, each caught:
/// in `re_entry_paragraph`, `.find_map(|(n, p)| label_dropped(p).map(|rest| (n, rest.trim())));`
/// made `.find_map(|_| None::<(usize, &str)>);`, which takes the summary that names the phrase in
/// passing; and in `label_dropped`,
/// `.strip_prefix(":**")` made `.strip_prefix(":**X")`, which keeps the bold label.
#[test]
fn the_title_listing_prefers_a_labelled_re_entry_paragraph_and_drops_a_bold_label() {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-a-later-label"),
        "- issue@a-project@by-a-later-label  By a later label\n  Re-entry point: the next \
         release.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-bold-label"),
        "- issue@a-project@by-a-bold-label  By a bold label\n  Re-entry point: the next pass.\n"
    );
}

/// The claim: a label is read in any case, and only with its colon, so a paragraph that opens with
/// the label's words and no colon falls to the fallback, whole; the first labelled paragraph wins
/// over a later one; and a label that stands alone gives the paragraph after it, or no re-entry
/// point where none follows. Mutations checked, each caught: in `label_dropped`,
/// `.filter(|words| words.eq_ignore_ascii_case(label))` made
/// `.filter(|words| *words == *label)`, which misses the lower-case label, and
/// `after.strip_prefix(':')` made `Some(after.strip_prefix(':').unwrap_or(after))`, which reads
/// the label's words with no colon as a label; and in `re_entry_paragraph`, `.rev()` added after
/// `.enumerate()`, which takes the second label, and
/// `Some((n, "")) => found.get(n + 1)?.clone(),` made `Some((_, "")) => return None,`, which
/// lists no point for the label alone.
#[test]
fn the_title_listing_reads_a_label_in_any_case_with_its_colon_the_first_and_one_alone_before_its_text(
) {
    let g = titled_graph();
    let listed = |reference: &str| title_line(&g, reference);
    assert_eq!(
        listed("issue@a-project@by-a-lower-case-label"),
        "- issue@a-project@by-a-lower-case-label  By a lower-case label\n  Re-entry point: the \
         next tag.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-label-words-with-no-colon"),
        "- issue@a-project@by-label-words-with-no-colon  By label words with no colon\n  \
         Re-entry point: The re-entry point is met by later work.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-two-labels"),
        "- issue@a-project@by-two-labels  By two labels\n  Re-entry point: the first.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-label-alone"),
        "- issue@a-project@by-a-label-alone  By a label alone\n  Re-entry point: - the next \
         release.\n"
    );
    assert_eq!(
        listed("issue@a-project@by-a-label-alone-at-the-end"),
        "- issue@a-project@by-a-label-alone-at-the-end  By a label alone at the end\n"
    );
}

/// The claim: over the project of `crate::selection::tests`, the listing numbers the seeds; it
/// gives each entry the search reads its title and the numbers of the seeds that select it, two
/// where two do, and `in scope` for a principle the Components select; it lists every other entry
/// apart; a goal is listed as a seed alone; and within a search unit the heads come first, then
/// the principles, the `rejected` entries, the issues and the tripwires. Mutations checked, each
/// caught: in `listing`, `.filter(|&&seed| seed != i)` made `.filter(|_| true)`, which marks a seed
/// by its own number; `&|i| !read(i),` made `&|_| true,`, which lists a read entry twice; and the
/// push of `in scope` removed; in `section`, `graph.entries[i].role != Role::Goal && held(i)` made
/// `held(i)`, which lists the goal, and `order.sort_by_key(|&i| graph.entries[i].role);` made
/// `order.sort_by_key(|&i| i);`; and in `select` of `path@query@src/selection.rs`,
/// `through.entry(i).or_default().insert(seed);` made
/// `through.entry(i).or_insert_with(|| [seed].into());`, which names the first seed alone.
#[test]
fn the_title_listing_marks_what_each_seed_selects() {
    let g = crate::selection::tests::project();
    let seeds = [
        "goal@a-goal",
        "design@a-project@head-a",
        "design@a-project@head-b",
    ];
    let selected = crate::selection::tests::selected(&g, &seeds, &[], &[]);
    let scope = Scope {
        seeds: (0..g.entries.len())
            .filter(|&i| seeds.contains(&g.entries[i].reference().as_str()))
            .collect(),
        pull_ins: BTreeSet::new(),
        planned: vec![PathBuf::from("docs/design.md")],
        touched: ["a-project".to_string()].into(),
        audit: None,
        selected,
    };
    let text = super::super::titles::listing(&g, &scope);
    let (opening, lists) = text.split_once("## The seeds\n\n").expect("the seeds");
    assert!(
        opening.starts_with(
            "# The titles of the record\n\nThe planned files:\n\n- docs/design.md\n\n\
             The Components the work touches: a-project.\n\n"
        ),
        "{opening}"
    );
    assert_eq!(
        lists,
        "1. design@a-project@head-a  Head a  [2]\n\
         2. design@a-project@head-b  Head b  [1]\n\
         3. goal@a-goal  A goal  [in scope]\n\n\
         ## The entries the search reads\n\n\
         ### a-project\n\n\
         - design@a-project@head-c  Head c  [2]\n\
         - principle@every-component  Everywhere  [in scope]\n\
         - rejected@a-project@lost-shape  A lost shape  [1, 2]\n\
         - tripwire@a-project@on-a  Guarding `design@a-project@head-a`  [1, 2]\n\n\
         ### outer\n\n\
         - issue@outer@on-b  An issue  [1, 2]\n\n\
         ## The entries the search does not read\n\n\
         ### a-project\n\n\
         - design@a-project@head-d  Head d\n\
         - principle@of-inner  Of inner\n\
         - principle@of-other  Of other\n\
         - issue@a-project@on-d  An issue\n\n\
         ### notes\n\n\
         - rule@notes@a-rule  A rule\n\
         - rule@notes@another-rule  Another rule\n\n"
    );
    // A goal that is no seed is listed nowhere, though every search reads it.
    let no_goal = Scope {
        seeds: scope
            .seeds
            .iter()
            .copied()
            .filter(|&i| g.entries[i].role != Role::Goal)
            .collect(),
        selected: crate::selection::tests::selected(&g, &seeds[1..], &[], &[]),
        ..scope
    };
    let text = super::super::titles::listing(&g, &no_goal);
    assert!(!text.contains("goal@"), "{text}");
}

/// The claim: an entry a seed selects that the search also reads whatever the seeds, as a rule of a
/// register read whole for a touched Component is, shows the seed's number and `in scope` both, so
/// the reviewer does not take it for an entry the search loses with that seed. Mutation checked,
/// caught: in `listing`, `if causes.in_scope.is_some() {` made
/// `if causes.in_scope.is_some() && by.is_empty() {`.
#[test]
fn the_title_listing_marks_in_scope_beside_a_seed_s_number() {
    let g = crate::selection::tests::project();
    let seeds = ["design@a-project@head-a", "design@a-project@head-d"];
    let selected = crate::selection::tests::selected(&g, &seeds, &[], &["inner"]);
    let scope = Scope {
        seeds: (0..g.entries.len())
            .filter(|&i| seeds.contains(&g.entries[i].reference().as_str()))
            .collect(),
        pull_ins: BTreeSet::new(),
        planned: Vec::new(),
        touched: ["inner".to_string()].into(),
        audit: None,
        selected,
    };
    let text = super::super::titles::listing(&g, &scope);
    assert!(
        text.contains("\n- rule@notes@a-rule  A rule  [2, in scope]\n"),
        "{text}"
    );
}

/// The claim: a listing with no seed and no entry beside the goals holds no section heading: the
/// seeds' section and each list are left out where they hold nothing. Mutations checked, each
/// caught: in `listing`, `if !numbers.is_empty() {` made `if true {`; and in `section`, the
/// `return` where `units.is_empty()` removed.
#[test]
fn the_title_listing_leaves_out_a_section_with_nothing_to_hold() {
    let g = crate::selection::tests::graph_over(&[(
        "docs/goals.md",
        "# Goals\n\n### A goal `##a-goal`\n\nx\n".to_string(),
    )]);
    let scope = Scope {
        seeds: BTreeSet::new(),
        pull_ins: BTreeSet::new(),
        planned: Vec::new(),
        touched: BTreeSet::new(),
        audit: None,
        selected: crate::selection::tests::selected(&g, &[], &[], &[]),
    };
    let text = super::super::titles::listing(&g, &scope);
    assert!(text.starts_with("# The titles of the record\n\n"), "{text}");
    assert!(!text.contains("\n## "), "{text}");
}
