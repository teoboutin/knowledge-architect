//! The entries of one register, split into contiguous groups of roughly even size, one group per
//! worker: each group's inventory, which lists its entries, and its collection, which holds their
//! bodies.
//!
//! The selection is plain: one register, a custom one included, narrowed by an exact anchor and,
//! for a level-three heading entry, by the exact text of the level-two heading that contains it.
//! For subject registers select a leaf by its full area path.
//! It follows no citation and gives no verdict.

use std::num::NonZeroU32;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use crate::design::{map_pointer, opening};
use crate::model::document::Observation;
use crate::model::table::{records, spelled, Anchors, DesignRegister, Entities, Kind, Site};
use crate::model::{Document, Model};

/// One worker's share of a register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    /// One line per entry: its title, its reference, its subject where it has one, and its site.
    pub inventory: String,
    /// Whole entries with references and sites. Design includes shared introductions once per reader.
    pub collection: String,
    /// The canonical reference of each entry, in reading order.
    pub ids: Vec<String>,
}

impl Partition {
    /// Print this selection to the current query output.
    pub fn print(&self, bodies: bool) {
        crate::output::write(format_args!("{}\n", self.inventory));
        if bodies {
            crate::output::write(format_args!("{}\n", self.collection));
        }
    }
}

/// The entries of `register` in the invoking working tree, narrowed by `component`, an exact
/// anchor name, and `subject`, the exact text of the level-two heading containing a level-three
/// heading entry or the full leaf area path for subject registers, split into at most `workers` non-empty contiguous groups of roughly even byte
/// load. Design and subject registers follow authored area order, other registers follow source path and line.
///
/// # Errors
///
/// An `Err` where the project cannot be read, the register or the anchor is unknown, an entry of
/// the register is defined more than once, a selected design subject lacks a unique
/// identity, or nothing is left to partition.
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

/// One selected entry.
#[derive(Clone, Debug)]
struct Item {
    reference: String,
    title: String,
    subject: Option<String>,
    site: Site,
    body: String,
    /// Shared introductions from register through group, in nesting order.
    context: Vec<Rc<str>>,
    grounding: Vec<crate::subjects::GroundingUse>,
}

/// Select observed subjects before relying on identity. An absent slug
/// would otherwise silently remove a subject from every assignment.
fn design_items(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    component: Option<&str>,
    heading: Option<&str>,
) -> Result<Vec<Item>, String> {
    let kind = Kind::new("design");
    let mut items = vec![];
    let mut problems = vec![];
    for anchor in anchors
        .all()
        .iter()
        .filter(|a| component.is_none_or(|name| name == a.name))
    {
        let Some(design) = DesignRegister::read(model, anchors, anchor) else {
            continue;
        };
        for file in &design.unreadable {
            problems.push(format!(
                "cannot read {}. Repair the document before selecting subjects",
                file.display()
            ));
        }
        let mut context: Vec<Rc<str>> = vec![];
        if let Some(pointer) = map_pointer(&design) {
            context.push(
                format!("{}\n\n{pointer}", design.introduction)
                    .trim()
                    .into(),
            );
        }
        for area in design.areas {
            for site in &area.unexpected_titles {
                problems.push(format!("{site} a level-one heading interrupts the design area. Repair the hierarchy before assigning its subjects"));
            }
            let mut area_context = context.clone();
            let title = area.title.as_deref().unwrap_or("[missing area title]");
            area_context.push(opening(1, title, &area.introduction).into());
            let groups = std::iter::once((None, area.ungrouped)).chain(
                area.groups
                    .into_iter()
                    .map(|g| (Some((g.title, g.introduction)), g.subjects)),
            );
            for (group, subjects) in groups {
                let name = group.as_ref().map(|(title, _)| title.as_str());
                if heading.is_some() && heading != name {
                    continue;
                }
                let mut group_context = area_context.clone();
                if let Some((title, intro)) = &group {
                    group_context.push(opening(2, title, intro).into());
                }
                for subject in subjects {
                    let Some(id) = subject.id else {
                        problems.push(format!(
                            "{} missing slug on {:?}. Add a trailing `##<slug>` to this heading",
                            subject.site, subject.title
                        ));
                        continue;
                    };
                    if !crate::model::table::is_entry_id(&id) {
                        problems.push(format!("{} invalid subject slug {id:?}. Use at least two hyphen-separated words",subject.site));
                        continue;
                    }
                    let reference = spelled("design", &anchor.name, &id);
                    let sites = entities.sites(&kind, &anchor.name, &id);
                    if sites != std::slice::from_ref(&subject.site) {
                        let locations = sites
                            .iter()
                            .map(Site::to_string)
                            .collect::<Vec<_>>()
                            .join(", ");
                        problems.push(format!("{reference} at {} has no unique definition ({locations}). Repair the subject identifiers",subject.site));
                        continue;
                    }
                    items.push(Item {
                        reference,
                        title: subject.title,
                        subject: name.map(str::to_owned),
                        site: subject.site,
                        body: subject.body,
                        context: group_context.clone(),
                        grounding: vec![],
                    });
                }
            }
        }
    }
    if !problems.is_empty() {
        return Err(format!(
            "Repair the design selection before partitioning:\n{}",
            problems.join("\n")
        ));
    }
    Ok(items)
}

/// The selected entries in register reading order.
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
        for a in anchors
            .all()
            .iter()
            .filter(|a| component.is_none_or(|c| c == a.name))
        {
            for row in crate::subjects::rows(&entities, &a.name, register)? {
                let Some(body) = row.body else { continue };
                if subject.is_some_and(|s| s != row.area) {
                    continue;
                }
                items.push(Item {
                    reference: spelled(register, &a.name, row.id),
                    title: row.title.into(),
                    subject: Some(row.area.into()),
                    site: row.site.clone(),
                    body: body.into(),
                    grounding: crate::subjects::grounding(&entities, &a.name, register, &row),
                    context: row.context,
                });
            }
        }
        items
    } else if register == "design" {
        design_items(model, anchors, &entities, component, subject)?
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
                    site: r.site,
                    body: r.body,
                    context: vec![],
                    grounding: vec![],
                }
            })
            .filter(|i| subject.is_none_or(|s| i.subject.as_deref() == Some(s)))
            .collect();
        items.sort_by(|a, b| (&a.site.file, a.site.line).cmp(&(&b.site.file, b.site.line)));
        items
    };
    if items.is_empty() {
        return Err(format!(
            "no entry of {register}{}{} to partition",
            component.map_or(String::new(), |c| format!(" under {c}")),
            subject.map_or(String::new(), |s| format!(" with subject {s:?}")),
        ));
    }

    Ok(items)
}

/// The text of the level-two heading containing the level-three heading at `line`, or `None`
/// where the line holds no level-three heading or none contains it.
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

/// At most `workers` non-empty contiguous ranges covering `weights` in order, each item placed by
/// where its midpoint falls along the total load, so the loads come out roughly even.
fn split(weights: &[u64], workers: NonZeroU32) -> Vec<Range<usize>> {
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let groups = (workers.get() as u128).min(n as u128);
    // An empty body still costs a worker something, and a zero total would divide by zero.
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

/// One partition's texts over its items.
fn render(items: &[Item], number: usize, count: usize) -> Partition {
    let bytes: usize = items.iter().map(|i| i.body.len()).sum();
    let mut rows = String::new();
    let mut collection = String::new();
    let mut previous: &[Rc<str>] = &[];
    for item in items {
        let subject = item
            .subject
            .as_ref()
            .map_or(String::new(), |s| format!(" — under: {s}"));
        rows.push_str(&format!(
            "- {} — `{}`{subject} — {}\n",
            item.title, item.reference, item.site
        ));
        if !collection.is_empty() {
            collection.push('\n');
        }
        // A new partition has no predecessor, even in the middle of a group.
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
    crate::subjects::append_grounding(&mut collection, items.iter().flat_map(|i| &i.grounding));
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

    // Every fixture is inline: the checker reads no string literal of its own source, per
    // `design@check@checker-source-literals-are-data`.

    fn workers(n: u32) -> NonZeroU32 {
        NonZeroU32::new(n).expect("non-zero")
    }

    /// Every range is non-empty, they follow each other, and together they cover every item.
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
        // Loads stay near the mean when no single item dominates.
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

    const MANIFEST: &str = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
        components = [\"other\"]\n\n\
        [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
        [registers.surveys]\nscope = \"component\"\nshape = \"subject\"\n\n\
        [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n\n\
        [agents]\nharness = []\n\n\
        [walk]\nskip-dirs = []\nskip-files = []\n\n";

    const DESIGN: &str = "# Design\n\n## Chain\n\n\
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
        let other = "# Design\n\n## Chain\n\n### Head z `##head-z`\n\nElsewhere.\n";
        let docs = [("other/docs/design.md", other), ("docs/design.md", DESIGN)];
        let all = select_over(&docs, "design", None, None).expect("entries");
        assert_eq!(
            refs(&all),
            [
                "design@a-project@head-a",
                "design@a-project@head-b",
                "design@a-project@head-c",
                "design@other@head-z",
            ]
        );
        assert_eq!(all[0].subject.as_deref(), Some("Chain"));
        assert_eq!(all[2].subject.as_deref(), Some("Apart"));
        assert!(all[0].body.starts_with("### Head a"), "{}", all[0].body);
        let chain = select_over(&docs, "design", Some("a-project"), Some("Chain")).expect("two");
        assert_eq!(
            refs(&chain),
            ["design@a-project@head-a", "design@a-project@head-b"]
        );
        assert!(
            select_over(&docs, "design", None, Some("chain")).is_err(),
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
        let docs = [("docs/design.md", DESIGN)];
        assert!(select_over(&docs, "no-such", None, None).is_err());
        assert!(select_over(&docs, "design", Some("no-such"), None).is_err());
        assert!(select_over(&docs, "design", None, Some("Nowhere")).is_err());
        assert!(select_over(&docs, "rule", None, None).is_err(), "no entry");
        let twice = "# Design\n\n## Chain\n\n### One `##head-a`\n\nx\n\n### Two `##head-a`\n\ny\n";
        let err = select_over(&[("docs/design.md", twice)], "design", None, None)
            .expect_err("a duplicate");
        assert!(err.contains("design@a-project@head-a"), "{err}");
    }

    #[test]
    fn a_second_area_title_cannot_silently_change_the_premises_of_an_assignment() {
        let docs = [("docs/design/a.md", "# A\n## Group `group:some-group`\n### One `##some-choice`\n# Appendix\nLost premise.\n### Two `##other-choice`")];
        let error = select_over(&docs, "design", None, None).unwrap_err();
        assert!(error.contains("a.md:4"), "{error}");
    }

    #[test]
    fn each_reader_gets_shared_premises_once_even_when_starting_inside_a_group() {
        let docs = [
            ("docs/design/README.md", "# Map\n- Read `design-area@a-project@a` last.\nRegister premise.\n## Start here\n- `design-area@a-project@z`\n- `design-area@a-project@a`"),
            ("docs/design/a.md", "# A\nLast premise.\n### Last `##last-one`"),
            ("docs/design/z.md", "# Z\nArea premise.\n## Team `group:team`\nGroup premise.\n### One `##first-one`\n### Two `##second-one`\n## Next\nNew premise.\n### Three `##third-one`"),
        ];
        let items = select_over(&docs, "design", None, None).unwrap();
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
                "Reading map — docs/design/README.md",
                "Area premise.",
                "Group premise.",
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
            assert!(
                p.collection.find("Group premise.").unwrap()
                    < p.collection.find("### Two").unwrap()
            );
            assert!(
                p.collection.find("### Two").unwrap() < p.collection.find("New premise.").unwrap()
            );
        }
        let team = select_over(&docs, "design", None, Some("Team")).unwrap();
        let selection = render(&team, 1, 1);
        assert_eq!(selection.ids.len(), 2);
        assert!(selection.inventory.contains(&format!(
            "{} bytes in collection",
            selection.collection.len()
        )));
        assert!(!selection.collection.contains("Last premise."));
        assert!(!selection.collection.contains("New premise."));
    }

    #[test]
    fn repair_identity_before_dispatch_only_where_it_affects_selection() {
        let docs = [
            ("docs/design.md", "# Root\n## Good\n### One `##only-one`\n## Bad\n### Incomplete\n### Short `##short`"),
            ("other/docs/design.md", "# Other\n## Good\n### Missing"),
        ];
        assert!(select_over(&docs, "design", Some("a-project"), Some("Good")).is_ok());
        let err = select_over(&docs, "design", Some("a-project"), None).unwrap_err();
        assert!(
            err.contains("docs/design.md:5") && err.contains("missing slug"),
            "{err}"
        );
        assert!(
            err.contains("docs/design.md:6") && err.contains("short"),
            "{err}"
        );
        assert!(!err.contains("other/docs"));
        let ambiguous = [(
            "docs/design.md",
            "# Root\n## Selected\n### One `##same-name`\n## Other\n### Two `##same-name`",
        )];
        let err = select_over(&ambiguous, "design", None, Some("Selected")).unwrap_err();
        assert!(
            err.contains("docs/design.md:3") && err.contains("docs/design.md:5"),
            "{err}"
        );
    }

    #[test]
    fn a_partition_lists_and_collects_its_entries() {
        let docs = [("docs/design.md", DESIGN)];
        let items = select_over(&docs, "design", None, None).expect("entries");
        let p = render(&items[..2], 1, 2);
        assert_eq!(
            p.ids,
            ["design@a-project@head-a", "design@a-project@head-b"]
        );
        assert!(
            p.inventory.starts_with("Partition 1 of 2: 2 entries"),
            "{}",
            p.inventory
        );
        assert!(
            p.inventory.contains(
                "- Head a — `design@a-project@head-a` — under: Chain — docs/design.md:5\n"
            ),
            "{}",
            p.inventory
        );
        assert!(
            p.collection.starts_with(
                "# Design\n\n## Chain\n\n`design@a-project@head-a`  docs/design.md:5\n\n### Head a"
            ),
            "{}",
            p.collection
        );
        assert!(p
            .collection
            .contains("\n`design@a-project@head-b`  docs/design.md:9\n"));
        assert!(!p.collection.contains("Third."), "{}", p.collection);
    }
}
