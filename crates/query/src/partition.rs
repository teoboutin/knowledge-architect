//! The entries of one register, split into contiguous groups of roughly even size, one group per
//! worker: each group's inventory, which lists its entries, and its collection, which holds their
//! bodies.
//!
//! The selection is plain: one register, a custom one included, narrowed by an exact anchor and,
//! for a level-three heading entry, by the exact text of the level-two heading that contains it.
//! It follows no citation and gives no verdict.

use std::num::NonZeroU32;
use std::ops::Range;
use std::path::Path;

use crate::model::document::Observation;
use crate::model::table::{records, spelled, Anchors, Entities, Kind, Site};
use crate::model::{Document, Model};

/// One worker's share of a register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    /// One line per entry: its title, its reference, its subject where it has one, and its site.
    pub inventory: String,
    /// Each entry's body, exactly as written, under a heading naming its reference and site.
    pub collection: String,
    /// The canonical reference of each entry, in source order.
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
/// heading entry, split into at most `workers` non-empty contiguous groups of roughly even byte
/// load, in source path and line order.
///
/// # Errors
///
/// An `Err` where the project cannot be read, the register or the anchor is unknown, an entry of
/// the register is defined more than once, or nothing is left to partition.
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
}

/// The selected entries in source path and line order.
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
            }
        })
        .filter(|i| subject.is_none_or(|s| i.subject.as_deref() == Some(s)))
        .collect();
    if items.is_empty() {
        return Err(format!(
            "no entry of {register}{}{} to partition",
            component.map_or(String::new(), |c| format!(" under {c}")),
            subject.map_or(String::new(), |s| format!(" with subject {s:?}")),
        ));
    }
    items.sort_by(|a, b| (&a.site.file, a.site.line).cmp(&(&b.site.file, b.site.line)));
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
    let mut inventory = format!(
        "Partition {number} of {count}: {} entries, {bytes} bytes\n\n",
        items.len()
    );
    let mut collection = String::new();
    for item in items {
        let subject = item
            .subject
            .as_ref()
            .map_or(String::new(), |s| format!(" — subject: {s}"));
        inventory.push_str(&format!(
            "- {} — `{}`{subject} — {}\n",
            item.title, item.reference, item.site
        ));
        if !collection.is_empty() {
            collection.push('\n');
        }
        collection.push_str(&format!(
            "# `{}`  {}\n\n{}",
            item.reference, item.site, item.body
        ));
        if !item.body.ends_with('\n') {
            collection.push('\n');
        }
    }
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

    const MANIFEST: &str = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
        components = [\"other\"]\n\n\
        [locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\n\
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
                "- Head a — `design@a-project@head-a` — subject: Chain — docs/design.md:5\n"
            ),
            "{}",
            p.inventory
        );
        assert!(
            p.collection
                .starts_with("# `design@a-project@head-a`  docs/design.md:5\n\n### Head a"),
            "{}",
            p.collection
        );
        assert!(p
            .collection
            .contains("\n# `design@a-project@head-b`  docs/design.md:9\n"));
        assert!(!p.collection.contains("Third."), "{}", p.collection);
    }
}
