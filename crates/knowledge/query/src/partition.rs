//! Divide the entries of a register among readers. See `design@query@register-partitions`. The
//! caller names the scope, and no citation is followed.

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use crate::model::document::Observation;
use crate::model::table::{records, spelled, Anchors, Entities, Kind, RegisterInventory, Site};
use crate::model::{Document, Model};
use crate::premises::PremiseUse;

/// One reader's share of a register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    /// A line with the sizes, then one per entry with its title, citation and location. It also
    /// names the area of a subject, or the level-two heading above a level-three one.
    pub inventory: String,
    /// The entries whole, with each introduction that applies to them once. The limits of the
    /// premises that subjects declare come last.
    pub collection: String,
    /// The citation of each entry, in reading order.
    pub ids: Vec<String>,
}

impl Partition {
    /// Print the inventory and, if `bodies` is set, the collection. If stdout is closed, this ends
    /// the process with exit code 2.
    pub fn print(&self, bodies: bool) {
        crate::output::write(format_args!("{}\n", self.inventory));
        if bodies {
            crate::output::write(format_args!("{}\n", self.collection));
        }
    }
}

/// Divide the entries of `register` into at most `workers` contiguous groups of roughly even size
/// in bytes. No group is empty, and a register without entries gives none.
///
/// Run `check` first. Outside the subject registers, an entry that cannot be read can go missing
/// here, and nothing says so. Edits that are not committed are included.
///
/// `component` is the name of any anchor and keeps only its entries. In a subject register,
/// `subject` is the full path of one leaf area. Elsewhere it is the exact text of the level-two
/// heading above level-three entries.
///
/// Subjects follow the order of the maps, and headings the order in which the README of their
/// register lists its documents. Other entries follow their path and line.
///
/// # Errors
///
/// - The project cannot be read.
/// - No register is named `register`, no anchor is named `component`, or that anchor does not carry
///   the register.
/// - Two selected entries have one identifier, or a selected subject register needs repair.
/// - No entry matches `subject`.
/// - Nothing could be selected although the register holds an unreadable file or an entry without
///   an identifier.
pub fn partitions(
    manifest: &crate::Manifest,
    checker: &[&Path],
    register: &str,
    component: Option<&str>,
    subject: Option<&str>,
    workers: NonZeroU32,
) -> Result<Vec<Partition>, String> {
    let model = Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    let items = select(&model, &anchors, register, component, subject)?;
    let weights: Vec<u64> = items.iter().map(|i| i.body.len() as u64).collect();
    let ranges = split(&weights, workers);
    let count = ranges.len();
    Ok(ranges
        .into_iter()
        .enumerate()
        .map(|(n, r)| render(&items[r], n + 1, count))
        .collect())
}

/// Print that the register has no entry, for when [`partitions`] returned no group.
pub fn print_no_partition(register: &str, component: Option<&str>) {
    let under = component.map_or(String::new(), |c| format!(" under {c}"));
    crate::output::outln!("The register {register} has no entry{under} to divide.");
}

/// One selected entry.
#[derive(Clone, Debug)]
pub(crate) struct Item {
    reference: String,
    title: String,
    subject: Option<String>,
    site: Site,
    body: String,
    /// Introductions from the widest to the narrowest. [`collection`] compares them by pointer, so
    /// neighbours have to share the `Rc` or a reader receives the same text again.
    context: Vec<Rc<str>>,
    premises: Vec<PremiseUse>,
}

impl Item {
    /// A subject with its introductions and premises, or `None` for the row of an area.
    pub(crate) fn subject(
        entities: &Entities,
        anchor: &str,
        register: &str,
        row: crate::subjects::Row<'_>,
    ) -> Option<Self> {
        Some(Self {
            reference: spelled(register, anchor, row.id),
            title: row.title.into(),
            subject: Some(row.area.into()),
            site: row.site.clone(),
            body: row.body?.into(),
            premises: crate::premises::of_subject(entities, anchor, register, &row),
            context: row.context,
        })
    }
}

/// The selected entries in reading order.
fn select(
    model: &Model,
    anchors: &Anchors,
    register: &str,
    component: Option<&str>,
    subject: Option<&str>,
) -> Result<Vec<Item>, String> {
    if anchors.registers().by_name(register).is_none() {
        return Err(format!("no register is named {register}"));
    }
    if let Some(c) = component {
        if anchors.by_name(c).is_none() {
            return Err(format!(
                "no anchor is named {c}; the anchors are {}",
                anchors.listed()
            ));
        }
    }
    let kind = Kind::new(register);
    let entities = Entities::build(model, anchors);
    let items = if anchors
        .registers()
        .by_name(register)
        .is_some_and(|r| r.shape == crate::model::declared::Shape::Subject)
    {
        let mut items = Vec::new();
        let mut problems = Vec::new();
        for a in anchors
            .all()
            .iter()
            .filter(|a| component.is_none_or(|c| c == a.name))
        {
            // Collect the problems of every component, so that whoever divides the register can
            // repair them all at once.
            let rows = match crate::subjects::rows(&entities, &a.name, register) {
                Ok(rows) => rows,
                Err(problem) => {
                    problems.push(problem);
                    continue;
                }
            };
            for row in rows {
                if subject.is_none_or(|s| s == row.area) {
                    items.extend(Item::subject(&entities, &a.name, register, row));
                }
            }
        }
        if !problems.is_empty() {
            return Err(problems.join("\n"));
        }
        items
    } else {
        let twice: Vec<String> = entities
            .of_kind(&kind)
            .into_iter()
            .filter(|(anchor, _, sites)| sites.len() > 1 && component.is_none_or(|c| c == *anchor))
            .map(|(anchor, id, sites)| {
                let at: Vec<String> = sites.iter().map(Site::to_string).collect();
                format!("{} at {}", spelled(register, anchor, id), at.join(", "))
            })
            .collect();
        if !twice.is_empty() {
            return Err(format!("defined more than once: {}", twice.join("; ")));
        }
        let homes = shared_text(model, anchors, register, component);
        let mut items: Vec<Item> = records(model, anchors, &entities, &kind)
            .into_iter()
            .filter(|r| component.is_none_or(|c| r.anchor == c))
            .map(|r| {
                let subject = model
                    .documents()
                    .iter()
                    .find(|d| d.rel == r.site.file)
                    .and_then(|d| containing_subject(d, r.site.line));
                Item {
                    reference: spelled(register, &r.anchor, &r.id),
                    title: r.title,
                    subject,
                    context: homes
                        .get(&r.site)
                        .map_or_else(Vec::new, |(_, context)| context.clone()),
                    site: r.site,
                    body: r.body,
                    premises: vec![],
                }
            })
            .filter(|i| subject.is_none_or(|s| i.subject.as_deref() == Some(s)))
            .collect();
        items.sort_by(|a, b| {
            let place = |i: &Item| homes.get(&i.site).map(|(at, _)| *at);
            (place(a), &a.site.file, a.site.line).cmp(&(place(b), &b.site.file, b.site.line))
        });
        items
    };
    if items.is_empty() {
        if let Some(subject) = subject {
            return Err(format!(
                "no entry of {register}{} with subject {subject:?} to partition",
                component.map_or(String::new(), |c| format!(" under {c}")),
            ));
        }
        crate::unread::confirm_empty(model, anchors, register, component)?;
    }

    Ok(items)
}

/// The place in reading order of each entry of a heading register, and the introductions that apply
/// to it. Empty for a register of another shape. Entries share the `Rc` of a common introduction,
/// as [`Item::context`] requires.
fn shared_text(
    model: &Model,
    anchors: &Anchors,
    register: &str,
    component: Option<&str>,
) -> HashMap<Site, (usize, Vec<Rc<str>>)> {
    let mut out = HashMap::new();
    for (anchor, r, _) in anchors.instances() {
        if r.name != register
            || r.shape != crate::model::declared::Shape::Heading
            || component.is_some_and(|c| c != anchor.name)
        {
            continue;
        }
        let inventory = RegisterInventory::read(model, anchors, anchor, r);
        let mut texts: HashMap<Site, Rc<str>> = HashMap::new();
        for entry in &inventory.entries {
            let context = inventory
                .context_of(&entry.site)
                .into_iter()
                .map(|p| {
                    texts
                        .entry(p.site.clone())
                        .or_insert_with(|| crate::subjects::passage(p))
                        .clone()
                })
                .collect();
            out.insert(entry.site.clone(), (out.len(), context));
        }
    }
    out
}

/// The text of the level-two heading that contains the level-three heading at `line`. `None` for a
/// heading of another level, or if none contains it.
fn containing_subject(doc: &Document, line: u32) -> Option<String> {
    let headings: Vec<(u32, u8, &str)> = doc
        .observations
        .iter()
        .filter_map(|l| match &l.what {
            Observation::Heading { level, text } => Some((l.line, *level, text.as_str())),
            _ => None,
        })
        .collect();
    headings
        .iter()
        .find(|(at, level, _)| *at == line && *level == 3)?;
    let (_, level, text) = headings
        .iter()
        .filter(|(at, level, _)| *at < line && *level <= 2)
        .max_by_key(|(at, _, _)| *at)?;
    (*level == 2).then(|| text.trim().to_string())
}

/// At most `workers` contiguous ranges that cover `weights`, none of them empty. An item joins the
/// group in which the middle of its weight falls, so one very long item can leave fewer groups.
fn split(weights: &[u64], workers: NonZeroU32) -> Vec<Range<usize>> {
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let groups = (workers.get() as u128).min(n as u128);
    // Count an empty body as one byte, since a total of zero would divide by zero.
    let weight = |w: u64| u128::from(w.max(1));
    let total: u128 = weights.iter().map(|w| weight(*w)).sum();
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut prefix: u128 = 0;
    let mut current: Option<u128> = None;
    for (i, w) in weights.iter().enumerate() {
        let w = weight(*w);
        let group = ((2 * prefix + w) * groups / (2 * total)).min(groups - 1);
        prefix += w;
        if current == Some(group) {
            out.last_mut().expect("a group is open").end = i + 1;
        } else {
            current = Some(group);
            out.push(i..i + 1);
        }
    }
    out
}

/// The entries whole, each introduction once, then the limits of the premises they declare.
pub(crate) fn collection(items: &[Item]) -> String {
    let mut collection = String::new();
    let mut previous: &[Rc<str>] = &[];
    for item in items {
        if !collection.is_empty() {
            collection.push('\n');
        }
        // The first entry gets all its introductions, even in the middle of an area.
        let shared = previous
            .iter()
            .zip(&item.context)
            .take_while(|(a, b)| Rc::ptr_eq(a, b))
            .count();
        for intro in &item.context[shared..] {
            collection.push_str(intro);
            collection.push_str("\n\n");
        }
        previous = &item.context;
        collection.push_str(&format!(
            "{}`{}`  {}\n\n{}",
            if item.context.is_empty() { "# " } else { "" },
            item.reference,
            item.site,
            item.body
        ));
        if !item.body.ends_with('\n') {
            collection.push('\n');
        }
    }
    crate::premises::append(&mut collection, items.iter().flat_map(|i| &i.premises));
    collection
}

fn render(items: &[Item], number: usize, count: usize) -> Partition {
    let bytes: usize = items.iter().map(|i| i.body.len()).sum();
    let mut rows = String::new();
    for item in items {
        let subject = item
            .subject
            .as_ref()
            .map_or(String::new(), |s| format!(" — under: {s}"));
        rows.push_str(&format!(
            "- {} — `{}`{subject} — {}\n",
            item.title, item.reference, item.site
        ));
    }
    let collection = collection(items);
    let noun = if items.len() == 1 { "entry" } else { "entries" };
    let inventory = format!(
        "Partition {number} of {count}: {} {noun}, {bytes} bytes in entries, {} bytes in collection\n\n{rows}",
        items.len(), collection.len()
    );
    Partition {
        inventory,
        collection,
        ids: items.iter().map(|i| i.reference.clone()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Manifest;
    use std::path::PathBuf;

    // Write each fixture as a string literal. `check` reads none in this crate, so a fixture can
    // cite what does not exist. See `design@check@checker-source-literals-are-data`.

    fn workers(n: u32) -> NonZeroU32 {
        NonZeroU32::new(n).expect("non-zero")
    }

    /// The ranges follow each other, none is empty, and together they cover every item.
    fn assert_tiles(ranges: &[Range<usize>], n: usize) {
        let mut at = 0;
        for r in ranges {
            assert_eq!(r.start, at, "{ranges:?}");
            assert!(r.end > r.start, "{ranges:?}");
            at = r.end;
        }
        assert_eq!(at, n, "{ranges:?}");
    }

    #[test]
    fn even_weights_split_evenly() {
        let ranges = split(&[10; 6], workers(3));
        assert_eq!(ranges, vec![0..2, 2..4, 4..6]);
        assert_eq!(split(&[10; 4], workers(4)), vec![0..1, 1..2, 2..3, 3..4]);
    }

    #[test]
    fn one_worker_takes_everything_and_extra_workers_get_nothing() {
        assert_eq!(split(&[3, 1, 4, 1, 5], workers(1)), vec![0..5]);
        assert_eq!(split(&[3, 1], workers(8)), vec![0..1, 1..2]);
        assert_eq!(split(&[], workers(3)), Vec::<Range<usize>>::new());
    }

    #[test]
    fn a_heavy_entry_stands_alone_and_light_ones_group() {
        assert_eq!(split(&[1, 1, 1, 100], workers(2)), vec![0..3, 3..4]);
        assert_eq!(split(&[100, 1, 1, 1], workers(2)), vec![0..1, 1..4]);
        assert_eq!(split(&[0, 0, 0, 0], workers(2)), vec![0..2, 2..4]);
    }

    #[test]
    fn every_split_tiles_its_items_within_the_worker_count() {
        let cases: [&[u64]; 5] = [
            &[1, 2, 3, 4, 5, 6, 7, 8, 9],
            &[1000, 1, 1, 1, 1, 1000],
            &[5],
            &[0, 7, 0, 7, 0],
            &[1, 1, 1, 1, 1, 1, 1, 50, 1, 1, 1],
        ];
        for weights in cases {
            for k in 1..=12 {
                let ranges = split(weights, workers(k));
                assert!(ranges.len() <= k as usize, "{weights:?} {k}");
                assert_tiles(&ranges, weights.len());
            }
        }
        // No single item dominates here, so the loads stay near the mean.
        let weights = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        let ranges = split(&weights, workers(3));
        let loads: Vec<u64> = ranges
            .iter()
            .map(|r| weights[r.clone()].iter().sum())
            .collect();
        assert_eq!(ranges.len(), 3, "{ranges:?}");
        assert!(loads.iter().all(|l| (8..=24).contains(l)), "{loads:?}");
    }

    #[test]
    fn nested_explanations_keep_their_context_in_each_assignment() {
        let docs = [
            ("docs/surveys/README.md", "# Notes\nPremise\n- `surveys-area@a-project@part`"),
            ("docs/surveys/part/README.md", "# Part\nUnits\n- `surveys-area@a-project@part/z`\n- `surveys-area@a-project@part/a`"),
            ("docs/surveys/part/a.md", "# A\n## Last `subject:last-one`\n### Conclusion"),
            ("docs/surveys/part/z.md", "# Z\n## First `subject:first-one`\n### Claim\nSee `surveys@a-project@unknown-one`"),
            ("other/docs/surveys/malformed.md", "# No map"),
        ];
        let read = |component| select_over(&docs, "surveys", component, None);
        let items = read(Some("a-project")).unwrap();
        assert_eq!(
            refs(&items),
            ["surveys@a-project@first-one", "surveys@a-project@last-one"]
        );
        for slice in [&items[..], &items[1..]] {
            let text = render(slice, 1, 1).collection;
            assert_eq!(text.matches("Premise").count(), 1);
            assert_eq!(text.matches("Units").count(), 1);
            assert!(!text.contains("surveys-area@"));
        }
        assert!(read(None)
            .unwrap_err()
            .contains("other/docs/surveys/README.md"));
    }

    #[test]
    fn each_reader_gets_direct_conditions_once_and_can_see_a_missing_premise() {
        let docs = [
            ("docs/grounding/README.md", "# Map\n- `grounding-area@a-project@time`"),
            ("docs/grounding/time.md", "# Timing\n## Drift `subject:clock-drift`\n### Method\n- `relies-on` `grounding@other@clock-model`\n## Lag `subject:clock-lag`\n### Comparison\n- `relies-on` `grounding@other@clock-model`\n- `relies-on` `grounding@other@lost-finding`"),
            ("other/docs/grounding/README.md", "# Map\n- `grounding-area@other@trial`"),
            ("other/docs/grounding/trial.md", "# Trial\n## Sampling `subject:clock-model`\n### Only in winter `tag:applicability`\n- `relies-on` `grounding@other@transitive-target`"),
        ];
        let items = select_over(&docs, "grounding", Some("a-project"), None).unwrap();
        for slice in [&items[..], &items[..1], &items[1..]] {
            let text = render(slice, 1, 1).collection;
            let details = text.split_once("Direct grounding premises").unwrap().1;
            assert_eq!(details.matches("Only in winter").count(), 1);
            assert!(details.contains("Sampling"));
            assert!(!details.contains("transitive-target"));
            for item in &items {
                assert_eq!(
                    details.contains(&item.reference),
                    slice.iter().any(|s| s.reference == item.reference)
                );
            }
            assert_eq!(
                details.contains("Unavailable"),
                details.contains("clock-lag")
            );
        }
    }

    const MANIFEST: &str = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
        components = [\"other\"]\n\n\
        [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
        [registers.surveys]\nscope = \"component\"\nshape = \"subject\"\n\n\
        [registers.choice]\nscope = \"component\"\nshape = \"heading\"\ndir = \"choices\"\nlevel = 3\n\n\
        [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
        [agents]\nharness = []\n\n\
        [walk]\nskip-dirs = []\nskip-files = []\n\n";

    const CHOICES: &str = "# Choices\n\n## Chain\n\n\
        ### Head a `##head-a`\n\nFirst.\n\n\
        ### Head b `##head-b`\n\nSecond.\n\n\
        ## Apart\n\n### Head c `##head-c`\n\nThird.\n";

    fn select_over(
        docs: &[(&str, &str)],
        register: &str,
        component: Option<&str>,
        subject: Option<&str>,
    ) -> Result<Vec<Item>, String> {
        let manifest = Manifest::parse(Path::new("/nowhere"), MANIFEST).expect("a declaration");
        let model = Model::from_documents(
            docs.iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let anchors = Anchors::of(&manifest, &paths);
        select(&model, &anchors, register, component, subject)
    }

    fn refs(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.reference.as_str()).collect()
    }

    #[test]
    fn a_selection_reads_source_order_and_filters_by_anchor_and_subject() {
        let other = "# Choices\n\n## Chain\n\n### Head z `##head-z`\n\nElsewhere.\n";
        let docs = [
            ("other/docs/choices.md", other),
            ("docs/choices.md", CHOICES),
        ];
        let all = select_over(&docs, "choice", None, None).expect("entries");
        assert_eq!(
            refs(&all),
            [
                "choice@a-project@head-a",
                "choice@a-project@head-b",
                "choice@a-project@head-c",
                "choice@other@head-z",
            ]
        );
        assert_eq!(all[0].subject.as_deref(), Some("Chain"));
        assert_eq!(all[2].subject.as_deref(), Some("Apart"));
        assert!(all[0].body.starts_with("### Head a"), "{}", all[0].body);
        let chain = select_over(&docs, "choice", Some("a-project"), Some("Chain")).expect("two");
        assert_eq!(
            refs(&chain),
            ["choice@a-project@head-a", "choice@a-project@head-b"]
        );
        assert!(
            select_over(&docs, "choice", None, Some("chain")).is_err(),
            "exact subject"
        );
    }

    #[test]
    fn a_custom_register_is_selected_and_its_level_two_entries_carry_no_subject() {
        let rules =
            "# Rules\n\n## A rule `##a-rule`\n\nx\n\n## Another rule `##another-rule`\n\ny\n";
        let found = select_over(&[("notes/rules.md", rules)], "rule", None, None).expect("rules");
        assert_eq!(
            refs(&found),
            ["rule@notes@a-rule", "rule@notes@another-rule"]
        );
        assert!(found.iter().all(|i| i.subject.is_none()));
    }

    #[test]
    fn unknown_names_duplicates_and_an_empty_selection_are_refused() {
        let docs = [("docs/choices.md", CHOICES)];
        assert!(select_over(&docs, "no-such", None, None).is_err());
        assert!(select_over(&docs, "choice", Some("no-such"), None).is_err());
        assert!(select_over(&docs, "choice", None, Some("Nowhere")).is_err());
        // An empty register is an answer and no error.
        assert!(select_over(&docs, "rule", None, None)
            .expect("a whole register")
            .is_empty());
        let twice = "# Choices\n\n## Chain\n\n### One `##head-a`\n\nx\n\n### Two `##head-a`\n\ny\n";
        let err = select_over(&[("docs/choices.md", twice)], "choice", None, None)
            .expect_err("a duplicate");
        assert!(err.contains("choice@a-project@head-a"), "{err}");
    }

    #[test]
    fn a_second_area_title_cannot_silently_change_the_premises_of_an_assignment() {
        let docs = [
            ("docs/design/README.md", "# Map\n- `design-area@a-project@a`"),
            ("docs/design/a.md", "# A\n## One `subject:some-choice`\n### Reason\n# Appendix\nLost premise.\n## Two `subject:other-choice`\n### Reason"),
        ];
        let error = select_over(&docs, "design", Some("a-project"), None).unwrap_err();
        assert!(error.contains("docs/design/a.md:4"), "{error}");
    }

    #[test]
    fn each_reader_gets_shared_premises_once_even_when_starting_inside_an_area() {
        let docs = [
            ("docs/design/README.md", "# Map\nRegister premise.\n## Start here\n- `design-area@a-project@z`\n- `design-area@a-project@a`"),
            ("docs/design/a.md", "# A\nLast premise.\n## Last `subject:last-one`\n### Reason"),
            ("docs/design/z/README.md", "# Z\nArea premise.\n- `design-area@a-project@z/team`\n- `design-area@a-project@z/next`"),
            ("docs/design/z/team.md", "# Team\nTeam premise.\n## One `subject:first-one`\n### Reason\n## Two `subject:second-one`\n### Reason"),
            ("docs/design/z/next.md", "# Next\nNew premise.\n## Three `subject:third-one`\n### Reason"),
        ];
        let read = |area| select_over(&docs, "design", Some("a-project"), area);
        let items = read(None).unwrap();
        assert_eq!(
            refs(&items),
            [
                "design@a-project@first-one",
                "design@a-project@second-one",
                "design@a-project@third-one",
                "design@a-project@last-one"
            ]
        );
        let full = render(&items, 1, 1);
        let partial = render(&items[1..], 2, 2);
        for p in [&full, &partial] {
            for s in [
                "Register premise.",
                "docs/design/README.md:1",
                "Area premise.",
                "Team premise.",
                "New premise.",
                "Last premise.",
            ] {
                assert_eq!(
                    p.collection.matches(s).count(),
                    1,
                    "{s} in {}",
                    p.collection
                );
            }
            assert!(!p.collection.contains("Start here"));
            let at = |s| p.collection.find(s).unwrap();
            assert!(at("Team premise.") < at("## Two"));
            assert!(at("## Two") < at("New premise."));
        }
        let team = read(Some("z/team")).unwrap();
        let selection = render(&team, 1, 1);
        assert_eq!(selection.ids.len(), 2);
        assert!(selection.inventory.contains(&format!(
            "{} bytes in collection",
            selection.collection.len()
        )));
        assert!(!selection.collection.contains("Last premise."));
        assert!(!selection.collection.contains("New premise."));
        assert!(read(Some("team")).is_err(), "full area path");
    }

    #[test]
    fn design_repairs_are_reported_together_for_the_selected_components() {
        let docs = [
            ("docs/design/README.md", "# Map\n- `design-area@a-project@a`"),
            ("docs/design/a.md", "# A\n## Incomplete\n### Reason\n## Short `subject:short`\n### Reason\n## One `subject:same-name`\n### Reason\n## Two `subject:same-name`\n### Reason"),
            ("other/docs/design/README.md", "# Map\n- `design-area@other@b`"),
            ("other/docs/design/b.md", "# B\n## Missing\n### Reason"),
        ];
        let read = |component| select_over(&docs, "design", component, None).unwrap_err();
        let all = read(None);
        for site in [
            "docs/design/a.md:2",
            "docs/design/a.md:4",
            "docs/design/a.md:8",
            "other/docs/design/b.md:2",
        ] {
            assert!(all.contains(site), "{site} in {all}");
        }
        assert!(!read(Some("a-project")).contains("other/docs"));
    }

    #[test]
    fn a_design_reader_sees_which_explanation_uses_a_finding() {
        let docs = [
            ("docs/design/README.md", "# Map\n- `design-area@a-project@a`"),
            ("docs/design/a.md", "# A\n## One `subject:first-one`\n### Reason\n- `relies-on` `grounding@other@clock-model`\n### Ask `principle:ask-first`\n- `relies-on` `grounding@other@clock-model`\n## Two `subject:second-one`\n### Reason"),
            ("other/docs/grounding/README.md", "# Map\n- `grounding-area@other@trial`"),
            ("other/docs/grounding/trial.md", "# Trial\n## Sampling `subject:clock-model`\n### Only in winter `tag:applicability`"),
        ];
        let items = select_over(&docs, "design", Some("a-project"), None).unwrap();
        let text = render(&items[..1], 1, 2).collection;
        let details = text.split_once("Direct grounding premises").unwrap().1;
        assert_eq!(details.matches("Only in winter").count(), 1);
        assert!(
            details.contains("Used by `design@a-project@first-one`, `principle@ask-first`"),
            "{details}"
        );
        assert!(!render(&items[1..], 2, 2)
            .collection
            .contains("Direct grounding premises"));
    }

    #[test]
    fn a_partition_lists_and_collects_its_entries() {
        let docs = [("docs/choices.md", CHOICES)];
        let items = select_over(&docs, "choice", None, None).expect("entries");
        let p = render(&items[..2], 1, 2);
        assert_eq!(
            p.ids,
            ["choice@a-project@head-a", "choice@a-project@head-b"]
        );
        assert!(
            p.inventory.starts_with("Partition 1 of 2: 2 entries"),
            "{}",
            p.inventory
        );
        assert!(
            p.inventory.contains(
                "- Head a — `choice@a-project@head-a` — under: Chain — docs/choices.md:5\n"
            ),
            "{}",
            p.inventory
        );
        assert!(
            p.collection.starts_with(
                "# Choices  (docs/choices.md:1)\n\n## Chain  (docs/choices.md:3)\n\n\
                 `choice@a-project@head-a`  docs/choices.md:5\n\n### Head a"
            ),
            "{}",
            p.collection
        );
        assert!(p
            .collection
            .contains("\n`choice@a-project@head-b`  docs/choices.md:9\n"));
        assert_eq!(p.collection.matches("## Chain").count(), 1);
        // A reader who starts further on still learns what governs their part.
        let rest = render(&items[1..], 2, 2).collection;
        assert!(rest.starts_with("# Choices"), "{rest}");
        assert_eq!(rest.matches("## Chain").count(), 1, "{rest}");
        assert!(!p.collection.contains("Third."), "{}", p.collection);
    }
}
