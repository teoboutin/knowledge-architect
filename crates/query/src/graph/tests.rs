use super::*;
use crate::model::Manifest;
use std::path::PathBuf;

// Every fixture is inline: the checker reads no string literal of its own source, per
// `design@check@checker-source-literals-are-data`.

/// A project with the root Component `a-project`, a Component `widget` whose design home is a
/// directory, and a location `notes` carrying a declared file register `reading` with groups,
/// a declared heading register `rule` at level 2, and one `law` at level 4. It keeps the legacy
/// records, so the root's `rejected` and `tripwire` homes are registers where its paths hold them.
fn manifest() -> Manifest {
    let text = "[project]\nlegacy-records = true\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
         components = [\"widget\"]\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"issue\", \"reading\", \"rule\", \"law\", \"topic\"]\n\n\
         [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\
         sections = [\"Reading\"]\n\n\
         [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
         [registers.law]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"laws\"\nlevel = 4\n\n\
         [registers.topic]\nscope = \"opt-in\"\nshape = \"directory\"\ndir = \"topics\"\n\
         carries = [\"rule\"]\n\n\
         [agents]\nharness = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\n\n";
    Manifest::parse(Path::new("/nowhere"), text).expect("a declaration")
}

fn graph_of(docs: &[(&str, &str)]) -> Graph {
    graph_with(&manifest(), docs)
}

fn graph_with(manifest: &Manifest, docs: &[(&str, &str)]) -> Graph {
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    // A model built from text has no listing, so the anchors read the documents' paths, which
    // is where a Directory register's entries are placed.
    let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
    let anchors = Anchors::of(manifest, &paths);
    let entities = Entities::build(&model, &anchors);
    graph(&model, &anchors, &entities, "cargo klarch")
}

/// The index of the group named `name`.
fn at(graph: &Graph, name: &str) -> usize {
    graph
        .groups
        .iter()
        .position(|grp| grp.name == name)
        .unwrap_or_else(|| panic!("no group {name}"))
}

fn names(graph: &Graph, group: &Group) -> Vec<String> {
    group
        .entries
        .iter()
        .map(|&i| graph.entries[i].reference())
        .collect()
}

fn group<'a>(graph: &'a Graph, name: &str) -> &'a Group {
    graph
        .groups
        .iter()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("no group {name}: {:?}", graph.groups))
}

// The root's design home, one file: a head before any subject, then two subjects.
const ROOT_DESIGN: &str = "# Design\n\n\
    ### A head before any subject `##early-head`\n\nText.\n\n\
    ## First subject\n\nProse that cites `design@a-project@other-head`, outside every entry.\n\n\
    ### A first head `##first-head`\n\nIt serves `goal@fine-goal` and covers \
    `rejected@a-project@lost-shape`.\n\n\
    ## Second subject\n\n\
    ### Another head `##other-head`\n\nIt cites `design@a-project@first-head`.\n";

const ROOT_GOALS: &str = "# Goals\n\nThe root's prose.\n\n\
    ### A fine goal `##fine-goal`\n\nIt refines `goal@middle-goal`.\n\n\
    ### A middle goal `##middle-goal`\n\nIt refines `goal@top-goal`.\n\n\
    ### A top goal `##top-goal`\n\nThe top.\n\n\
    ### An unserved goal `##unserved-goal`\n\nNothing serves it.\n";

const ROOT_REJECTED: &str = "# Rejected\n\n### A lost shape `##lost-shape`\n\n`live`. It lost.\n";

const ROOT_TRIPWIRES: &str = "# Tripwires\n\n\
    ## Guarding `design@a-project@first-head`: a premise `##first-premise`\n\nIt fires.\n";

const ISSUE_ON_HEAD: &str = "---\nkind: todo\n---\n# On the head\n\n## Summary\n\n\
    It strains `design@a-project@other-head`.\n\n## Details\n\n### What\n\nx\n\n\
    ### Why it matters\n\nx\n\n### What would close it\n\nx\n";

const ISSUE_ON_GOAL: &str = "---\nkind: todo\n---\n# On the goal\n\n## Summary\n\n\
    It threatens `goal@fine-goal`.\n\n## Details\n\n### What\n\nx\n\n\
    ### Why it matters\n\nx\n\n### What would close it\n\nx\n";

fn project() -> Vec<(&'static str, &'static str)> {
    vec![
        ("docs/design.md", ROOT_DESIGN),
        ("docs/goals.md", ROOT_GOALS),
        ("docs/rejected.md", ROOT_REJECTED),
        ("docs/tripwires.md", ROOT_TRIPWIRES),
        ("docs/open-issues/on-the-head.md", ISSUE_ON_HEAD),
        ("docs/open-issues/on-the-goal.md", ISSUE_ON_GOAL),
        ("widget/docs/design/README.md", "# Widget design\n\n- [Parts](parts.md)\n"),
        (
            "widget/docs/design/parts.md",
            "# Parts\n\n## The gears\n\n### Gears turn `##gears-turn`\n\nThey do.\n\n\
             ## The springs\n\n### Springs coil `##springs-coil`\n\nThey do.\n",
        ),
        ("notes/readings/top-reading.md", "# Top\n\n## Reading\n\nx\n"),
        ("notes/readings/loops/loop-reading.md", "# Loop\n\n## Reading\n\nx\n"),
        ("notes/readings/loops/other-loop.md", "# Other\n\n## Reading\n\nx\n"),
        ("notes/topics/README.md", "# Topics\n"),
        (
            "notes/topics/alpha-topic/README.md",
            "# Alpha\n\n- [Rules](rules.md)\n",
        ),
        ("notes/topics/beta-topic/README.md", "# Beta\n\nx\n"),
        // A rule of the entry anchor `alpha-topic`, which the tool constructs.
        (
            "notes/topics/alpha-topic/rules.md",
            "# Alpha rules\n\n## An alpha rule `##alpha-rule`\n\nx\n",
        ),
        (
            "widget/docs/open-issues/on-a-root-head.md",
            "---\nkind: todo\n---\n# On a root head\n\n## Summary\n\n\
             It strains `design@a-project@other-head` and `rejected@a-project@lost-shape`.\n",
        ),
        (
            "notes/rules.md",
            "# Rules\n\n## A first rule `##first-rule`\n\nx\n\n## A second rule `##second-rule`\n\nx\n",
        ),
        (
            "notes/laws.md",
            "# Laws\n\n## Old laws\n\n### Of the old\n\n#### An old law `##old-law`\n\nx\n\n\
             ### Of the new\n\n#### A new law `##new-law`\n\nx\n",
        ),
    ]
}

/// The claim: `edges` reads a reference inside the citing entry's section only, so prose
/// under a subject before its first head yields no edge, and an entry's own slug is no edge.
/// Mutation checked: the section range in `table::edges` widened to the whole document,
/// which gives `first-head` an edge to `other-head` from the subject's prose.
#[test]
fn an_edge_is_read_inside_the_citing_entry_only() {
    let manifest = manifest();
    let model = Model::from_documents(
        project()
            .iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let anchors = Anchors::of(&manifest, model.listing());
    let entities = Entities::build(&model, &anchors);
    let kinds = record_kinds(anchors.registers());
    let edges = table::edges(&model, &anchors, &entities, &kinds);
    let pair = |a: &str, b: &str| {
        let k = |r: &str| {
            let mut parts = r.split('@');
            let kind = Kind::new(parts.next().expect("a kind"));
            (
                kind,
                parts.next().expect("an anchor").to_string(),
                parts.next().expect("an id").to_string(),
            )
        };
        (k(a), k(b))
    };
    assert!(edges.contains(&pair(
        "design@a-project@other-head",
        "design@a-project@first-head"
    )));
    assert!(!edges.contains(&pair(
        "design@a-project@first-head",
        "design@a-project@other-head"
    )));
    assert!(!edges.contains(&pair(
        "design@a-project@early-head",
        "design@a-project@other-head"
    )));
}

/// The claim: every entry of a unit register is in exactly one unit, by the rule of its
/// register's shape and level. Mutations checked: `subject_of` returning the nearest shallower
/// heading whatever its level, which puts `early-head` under the title rather than alone; and
/// a Directory register's unit keyed by the entry's file, which gives each topic a unit.
#[test]
fn each_unit_entry_is_in_one_unit_by_its_register_s_rule() {
    let g = graph_of(&project());
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for grp in g.groups.iter().filter(|grp| grp.kind == GroupKind::Cluster) {
        for &i in &grp.entries {
            if g.entries[i].role == Role::Unit {
                *seen.entry(g.entries[i].reference()).or_default() += 1;
            }
        }
    }
    for e in g.entries.iter().filter(|e| e.role == Role::Unit) {
        assert_eq!(seen.get(&e.reference()), Some(&1), "{}", e.reference());
    }
    let unit = |name: &str| -> Vec<String> {
        names(&g, group(&g, name))
            .into_iter()
            .filter(|r| {
                !r.starts_with("goal@")
                    && !r.starts_with("rejected@")
                    && !r.starts_with("issue@")
                    && !r.starts_with("tripwire@")
            })
            .collect()
    };
    assert_eq!(
        unit("a-project :: docs/design.md"),
        ["design@a-project@early-head"]
    );
    assert_eq!(
        unit("a-project :: First subject"),
        ["design@a-project@first-head"]
    );
    assert_eq!(unit("widget :: The gears"), ["design@widget@gears-turn"]);
    assert_eq!(
        unit("widget :: The springs"),
        ["design@widget@springs-coil"]
    );
    assert_eq!(
        unit("notes :: notes/readings"),
        ["reading@notes@top-reading"]
    );
    assert_eq!(
        unit("notes :: notes/readings/loops"),
        ["reading@notes@loop-reading", "reading@notes@other-loop"]
    );
    assert_eq!(
        unit("notes :: notes/rules.md"),
        ["rule@notes@first-rule", "rule@notes@second-rule"]
    );
    assert_eq!(unit("notes :: Of the old"), ["law@notes@old-law"]);
    assert_eq!(unit("notes :: Of the new"), ["law@notes@new-law"]);
    assert_eq!(
        unit("notes :: notes/topics"),
        ["topic@notes@alpha-topic", "topic@notes@beta-topic"]
    );
}

/// The claim: a cluster holds the `rejected` entries of its search unit its unit cites and the
/// standing entries of its search unit that cite it, and no goal; an entry of another search
/// unit that cites the unit joins no cluster of it. Mutation checked: the test of the search
/// unit removed from the filter of `gathered` in `graph`, which puts widget's issue in the
/// root's `Second subject`.
#[test]
fn a_cluster_gathers_its_search_unit_s_rejected_entries_and_citers_and_no_goal() {
    let g = graph_of(&project());
    assert_eq!(
        names(&g, group(&g, "a-project :: First subject")),
        [
            "design@a-project@first-head",
            "rejected@a-project@lost-shape",
            "tripwire@a-project@first-premise",
        ]
    );
    assert_eq!(
        names(&g, group(&g, "a-project :: Second subject")),
        ["design@a-project@other-head", "issue@a-project@on-the-head"]
    );
}

/// The claim: every entry is graded in a group of its own search unit; an entry no cluster
/// holds is in its search unit's remainder, goals apart, which are in the group of their
/// goals file, after the file's prose; and an entry of an anchor the tool constructs belongs to
/// the search unit holding its home. Mutation checked: `search_unit` returning the anchor's own
/// name, which makes `alpha-topic` a search unit of its own.
#[test]
fn every_entry_is_in_a_group_of_its_search_unit() {
    let g = graph_of(&project());
    let mut covered: BTreeSet<usize> = BTreeSet::new();
    for grp in &g.groups {
        for &i in &grp.entries {
            assert_eq!(g.entries[i].unit, grp.unit, "{}", g.entries[i].reference());
        }
        covered.extend(grp.entries.iter().copied());
    }
    assert_eq!(covered.len(), g.entries.len());
    assert_eq!(
        names(&g, group(&g, "a-project :: (remainder)")),
        ["issue@a-project@on-the-goal"]
    );
    assert_eq!(
        names(&g, group(&g, "widget :: (remainder)")),
        ["issue@widget@on-a-root-head"]
    );
    let alpha = group(&g, "alpha-topic :: notes/topics/alpha-topic/rules.md");
    assert_eq!(names(&g, alpha), ["rule@alpha-topic@alpha-rule"]);
    assert_eq!(alpha.unit, "notes");
    let goals = group(&g, "a-project :: docs/goals.md");
    assert_eq!(goals.kind, GroupKind::Goals);
    assert_eq!(
        names(&g, goals),
        [
            "goal@fine-goal",
            "goal@middle-goal",
            "goal@top-goal",
            "goal@unserved-goal",
        ]
    );
    assert_eq!(goals.prose, "# Goals\n\nThe root's prose.\n");
}

/// The claim: the title lines of every search unit are the root's goals, the root alone
/// carrying the register `goal`; a goal agent holds none. Mutation checked: the root's goals
/// filtered by a unit no anchor names, which leaves every search unit with no title line.
#[test]
fn the_title_lines_of_every_search_unit_are_the_root_s_goals() {
    let g = graph_of(&project());
    let refs = |unit: &str| -> Vec<String> {
        g.titles[unit]
            .iter()
            .map(|&i| g.entries[i].reference())
            .collect()
    };
    let root = [
        "goal@fine-goal",
        "goal@middle-goal",
        "goal@top-goal",
        "goal@unserved-goal",
    ];
    assert_eq!(refs("a-project"), root);
    assert_eq!(refs("notes"), root);
    assert_eq!(refs("widget"), root);
    let goals = g
        .groups
        .iter()
        .position(|grp| grp.kind == GroupKind::Goals)
        .expect("a goals group");
    assert!(g.title_lines(&[goals]).is_empty());
}

/// The claim: an agent's context entries are the heads and `rejected` entries its graded
/// entries cite that it does not grade, and its load counts its graded entries, its context
/// entries and its title lines each once. Mutation checked: the test of the graded set
/// removed from `context`, which lists the root's head beside the root's own cluster.
#[test]
fn the_context_is_what_the_agent_cites_and_does_not_grade() {
    let g = graph_of(&project());
    let at = |name: &str| {
        g.groups
            .iter()
            .position(|grp| grp.name == name)
            .expect("the group")
    };
    let widget = at("widget :: (remainder)");
    let refs = |list: Vec<usize>| -> Vec<String> {
        list.iter().map(|&i| g.entries[i].reference()).collect()
    };
    assert_eq!(
        refs(g.context(&[widget])),
        [
            "design@a-project@other-head",
            "rejected@a-project@lost-shape"
        ]
    );
    let second = at("a-project :: Second subject");
    let first = at("a-project :: First subject");
    assert_eq!(
        refs(g.context(&[widget, second, first])),
        Vec::<String>::new()
    );
    let words = |list: &[usize]| -> usize { list.iter().map(|&i| g.entries[i].words).sum() };
    let titles: usize = g.titles["widget"]
        .iter()
        .map(|&i| g.entries[i].title_words())
        .sum();
    assert_eq!(
        g.load(&[widget]),
        words(&g.groups[widget].entries) + words(&g.context(&[widget])) + titles
    );
}

/// The claim: in a split search unit, an issue that cites heads of several clusters stays in
/// the one holding most of them, and a `rejected` entry that heads of several clusters cite
/// stays in the one holding most of its citers, the first on a tie, so each is in one cluster.
/// Mutations checked: `ties` made to return 0 for every cluster, `.max_by_key(|&c| ties(c))`
/// made `.max_by_key(|&c| ties(c) * 0)`, which keeps the first holder whatever the counts; the
/// count of a `rejected` entry's citers alone made 0, `Role::Rejected => heads[c]` made
/// `Role::Rejected => 0 * heads[c]`, which keeps the second shape in One; and the `.rev()`
/// before `max_by_key` removed, which keeps the last holder on a tie.
#[test]
fn a_split_unit_s_shared_entry_stays_in_the_cluster_it_is_most_tied_to() {
    let design = "# Design\n\n## One\n\n### Head a `##head-a`\n\nIt covers \
        `rejected@a-project@lost-shape`, `rejected@a-project@tied-shape` and \
        `rejected@a-project@second-shape`.\n\n\
        ### Head b `##head-b`\n\nIt covers `rejected@a-project@lost-shape`.\n\n\
        ## Two\n\n### Head c `##head-c`\n\nIt covers `rejected@a-project@lost-shape` and \
        `rejected@a-project@tied-shape` and `rejected@a-project@second-shape`.\n\n\
        ### Head d `##head-d`\n\nIt covers `rejected@a-project@second-shape`.\n";
    let rejected = "# Rejected\n\n### A lost shape `##lost-shape`\n\n`live`. x\n\n\
        ### A tied shape `##tied-shape`\n\n`live`. x\n\n\
        ### A second shape `##second-shape`\n\n`live`. x\n";
    let issue = "---\nkind: todo\n---\n# Two\n\n## Summary\n\nIt strains \
        `design@a-project@head-a`, `design@a-project@head-c`, `design@a-project@head-d`.\n";
    let mut docs = project();
    docs.retain(|(p, _)| {
        !matches!(
            *p,
            "docs/design.md" | "docs/rejected.md" | "docs/tripwires.md"
        ) && !p.starts_with("docs/open-issues/")
    });
    docs.push(("docs/design.md", design));
    docs.push(("docs/rejected.md", rejected));
    docs.push(("docs/open-issues/on-two.md", issue));
    docs.push(("docs/tripwires.md", "# Tripwires\n"));
    let mut g = graph_of(&docs);
    let root: Vec<usize> = (0..g.groups.len())
        .filter(|&i| g.groups[i].unit == "a-project" && g.groups[i].kind != GroupKind::Goals)
        .collect();
    let one = root
        .iter()
        .copied()
        .find(|&i| g.groups[i].name == "a-project :: One")
        .expect("One");
    let two = root
        .iter()
        .copied()
        .find(|&i| g.groups[i].name == "a-project :: Two")
        .expect("Two");
    assign(&mut g, &root);
    // The lost shape is cited by two heads of One and one of Two, so One keeps it; the tied
    // shape by one head of each, so the first, One, keeps it; the second shape by one head of
    // One and two of Two, and the issue cites one head of One and two of Two, so Two keeps
    // both.
    assert_eq!(
        names(&g, &g.groups[one]),
        [
            "design@a-project@head-a",
            "design@a-project@head-b",
            "rejected@a-project@lost-shape",
            "rejected@a-project@tied-shape",
        ]
    );
    assert_eq!(
        names(&g, &g.groups[two]),
        [
            "design@a-project@head-c",
            "design@a-project@head-d",
            "rejected@a-project@second-shape",
            "issue@a-project@on-two",
        ]
    );
    let shape = g
        .entries
        .iter()
        .position(|e| e.reference() == "rejected@a-project@lost-shape")
        .expect("the lost shape");
    assert!(g.context(&[two]).contains(&shape));
}

/// The claim: two subjects of one text in one file are two units, and an entry under a
/// heading shallower than the subjects, after them, is a unit of its own, named by the file
/// and that heading, not a member of the file's first unit. Mutation checked: the heading's
/// line dropped from the unit's key, which merges the two `Commands` subjects.
#[test]
fn subjects_of_one_text_stay_apart_and_a_later_shallower_heading_is_its_own_unit() {
    let design = "# Design\n\n### Early `##early`\n\nx\n\n\
        ## Commands\n\n### Head a `##head-a`\n\nx\n\n\
        ## Storage\n\n### Head b `##head-b`\n\nx\n\n\
        ## Commands\n\n### Head c `##head-c`\n\nx\n\n\
        # Part two\n\n### Head e `##head-e`\n\nx\n";
    let mut docs = project();
    docs.retain(|(p, _)| *p != "docs/design.md");
    docs.push(("docs/design.md", design));
    let g = graph_of(&docs);
    let commands: Vec<Vec<String>> = g
        .groups
        .iter()
        .filter(|grp| grp.name == "a-project :: Commands")
        .map(|grp| names(&g, grp))
        .collect();
    assert_eq!(
        commands,
        [["design@a-project@head-a"], ["design@a-project@head-c"]]
    );
    assert_eq!(
        names(&g, group(&g, "a-project :: docs/design.md :: Part two")),
        ["design@a-project@head-e"]
    );
    assert_eq!(
        names(&g, group(&g, "a-project :: docs/design.md")),
        ["design@a-project@early"]
    );
}

/// The claim: an agent's load counts an entry, a context entry and a title line its groups
/// share once, and a goals file's prose. Mutations checked: in `title_lines`,
/// `if seen.insert(goal) {` made `if seen.insert(goal) || true {`, which counts the root's title
/// lines twice for an agent holding two search units; and in `load`, the prose term made
/// `0 * self.groups[g].prose.split_whitespace().count()`; each caught.
#[test]
fn an_agent_s_load_counts_what_its_groups_share_once_and_a_goals_file_s_prose() {
    let g = graph_of(&project());
    let first = at(&g, "a-project :: First subject");
    let widget = at(&g, "widget :: (remainder)");
    let refs = |list: Vec<usize>| -> Vec<String> {
        list.iter().map(|&i| g.entries[i].reference()).collect()
    };
    assert_eq!(
        refs(g.title_lines(&[first, widget])),
        [
            "goal@fine-goal",
            "goal@middle-goal",
            "goal@top-goal",
            "goal@unserved-goal",
        ]
    );
    // Apart, both groups count the root's title lines, and `widget`'s count the lost shape as
    // a context entry, which `First subject` grades.
    let root_titles: usize = g.titles["a-project"]
        .iter()
        .map(|&i| g.entries[i].title_words())
        .sum();
    let shape = g
        .entries
        .iter()
        .find(|e| e.reference() == "rejected@a-project@lost-shape")
        .expect("the lost shape")
        .words;
    assert_eq!(
        g.load(&[first, widget]),
        g.load(&[first]) + g.load(&[widget]) - root_titles - shape
    );
    let goals = at(&g, "a-project :: docs/goals.md");
    let goal_words: usize = g.groups[goals]
        .entries
        .iter()
        .map(|&i| g.entries[i].words)
        .sum();
    // "# Goals\n\nThe root's prose." holds 5 words.
    assert_eq!(g.load(&[goals]), goal_words + 5);
}

/// The claim: where the goals home is a directory, each goals file's group carries the home's
/// `README.md`, which an agent's load counts once whatever the number of its goals groups.
/// Mutation checked: in `load`, the README term counted per group,
/// `distinct.iter().map(|&g| self.groups[g].home_prose.split_whitespace().count()).sum()`;
/// caught.
#[test]
fn a_directory_goals_home_s_readme_is_counted_once_per_agent() {
    const README: &str = "# Goals\n\n- [Ends](ends.md)\n- [Means](means.md)\n\nA wug counts.\n";
    let mut docs: Vec<(&str, &str)> = project()
        .into_iter()
        .filter(|(p, _)| *p != "docs/goals.md")
        .collect();
    docs.push(("docs/goals/README.md", README));
    docs.push((
        "docs/goals/ends.md",
        "# Ends\n\n### A top goal `##top-goal`\n\nThe top.\n",
    ));
    docs.push((
        "docs/goals/means.md",
        "# Means\n\n### A fine goal `##fine-goal`\n\nIt refines `goal@top-goal`.\n",
    ));
    let g = graph_of(&docs);
    let ends = at(&g, "a-project :: docs/goals/ends.md");
    let means = at(&g, "a-project :: docs/goals/means.md");
    assert_eq!(g.groups[ends].home_prose, README.trim());
    let readme = README.split_whitespace().count();
    assert_eq!(
        g.load(&[ends, means]),
        g.load(&[ends]) + g.load(&[means]) - readme
    );
    let design = at(&g, "a-project :: First subject");
    assert_eq!(g.groups[design].home_prose, "");
}

/// The groups of `plan`'s agent, by search unit, each once.
fn units_of(g: &Graph, agent: &Agent) -> BTreeSet<String> {
    agent
        .groups
        .iter()
        .map(|&i| g.groups[i].unit.clone())
        .collect()
}

/// The claim: `plan` numbers the cluster agents before the goal agents, and packs a search
/// unit whose load is exactly half the bound with the others, since only one that exceeds half
/// gets agents of its own. Mutations checked: in `plan`, the first two of `families` swapped,
/// `|k| matches!(k, GroupKind::Cluster | GroupKind::Remainder),` and
/// `|k| k == GroupKind::Goals,` exchanged, which numbers the goal agents first; and
/// `load * 2 > bound` made `load * 2 >= bound`, which gives the root an agent of its own; each
/// caught.
#[test]
fn plan_numbers_cluster_agents_first_and_keeps_a_unit_at_half_the_bound_shared() {
    // A long issue of the root, so the root's load is above the others' together.
    let long = format!(
        "---\nkind: todo\n---\n# Long\n\n## Summary\n\n{}\n",
        "word ".repeat(200)
    );
    let mut docs = project();
    docs.push(("docs/open-issues/a-long-one.md", &long));
    let base = graph_of(&docs);
    let family = |unit: &str| -> Vec<usize> {
        (0..base.groups.len())
            .filter(|&i| base.groups[i].unit == unit && base.groups[i].kind != GroupKind::Goals)
            .collect()
    };
    let root = base.load(&family("a-project"));
    let others = base.load(&family("widget")) + base.load(&family("notes"));
    let bound = root * 2;
    assert!(root + others <= bound, "the units do not fit one agent");
    let mut g = base.clone();
    let plan = plan(&mut g, bound);
    let goal_agent = |a: &Agent| {
        a.groups
            .iter()
            .all(|&i| g.groups[i].kind == GroupKind::Goals)
    };
    let first_goal = plan
        .agents
        .iter()
        .position(goal_agent)
        .expect("a goal agent");
    assert!(first_goal > 0, "a goal agent comes first");
    assert!(plan.agents[first_goal..].iter().all(goal_agent));
    assert!(plan.agents[..first_goal].iter().all(|a| a
        .groups
        .iter()
        .all(|&i| g.groups[i].kind != GroupKind::Goals)));
    let holder = plan.agents[..first_goal]
        .iter()
        .find(|a| units_of(&g, a).contains("a-project"))
        .expect("the root's agent");
    assert!(
        units_of(&g, holder).len() > 1,
        "the root at half the bound is packed alone: {:?}",
        holder.items
    );
    assert!(plan.above.is_empty());
}

fn key(name: &str) -> (String, String, String) {
    (name.to_string(), String::new(), String::new())
}

/// The claim: the packing uses as many agents as first-fit-decreasing, spreads the groups
/// within the bound over them, and sends a group above the bound alone, after them.
/// Mutations checked: the spreading dropped, so the agents keep first-fit's loads of 10 and
/// 4; and the least-loaded agent replaced by the first that fits, which puts `c` with `a`.
#[test]
fn the_packing_spreads_over_the_fewest_agents_and_sends_an_oversized_group_alone() {
    let loads = vec![
        (6, key("a")),
        (4, key("b")),
        (4, key("c")),
        (12, key("d")),
        (0, key("e")),
    ];
    // First-fit-decreasing at 10: [a 6, b 4, e 0], [c 4], and d alone: 2 agents within.
    // The spread: a to agent 1, b to agent 2, c to agent 2, at 4 the less loaded though
    // agent 1 at 6 + 4 = 10 fits too, and e to agent 1, at 6 the less loaded.
    let packing = pack(&loads, 10);
    assert_eq!(packing.above, [3]);
    assert_eq!(packing.agents, vec![vec![0, 4], vec![1, 2], vec![3]]);
}

/// The claim: where the spreading cannot place a group under the bound, the
/// first-fit-decreasing assignment stands, so the number of agents never grows. Mutation
/// checked: the fallback removed, which leaves the spreading's partial assignment.
#[test]
fn the_packing_keeps_first_fit_where_the_spreading_cannot_fit() {
    // At 10: first-fit gives [a 5, b 5], [c 4, d 3, e 3]: 2 agents. The spread gives a and
    // b to the two agents, c to agent 1 (9), d to agent 2 (8), and e fits in neither (12,
    // 11): first-fit stands.
    let loads = vec![
        (5, key("a")),
        (5, key("b")),
        (4, key("c")),
        (3, key("d")),
        (3, key("e")),
    ];
    let packing = pack(&loads, 10);
    assert_eq!(packing.agents, vec![vec![0, 1], vec![2, 3, 4]]);
}

/// The claim: two groups of one load are ordered by their key, so one input gives one
/// packing whatever the order it is given in. Mutation checked: the key tie-break removed
/// from the sort, which keeps the input order.
#[test]
fn equal_loads_are_ordered_by_key() {
    let one = pack(&[(5, key("b")), (5, key("a"))], 5);
    let two = pack(&[(5, key("a")), (5, key("b"))], 5);
    assert_eq!(one.agents, vec![vec![1], vec![0]]);
    assert_eq!(two.agents, vec![vec![0], vec![1]]);
}
