//! The mechanical reading of `design@model@relies-on-list`. Applicability and the
//! strength of the argument play no part in whether a declaration can be read.

use std::collections::BTreeSet;

use crate::entity::{candidate, Anchors, Candidate, Entities, Kind, Resolution, Site};
use crate::foundations::FoundationKind;
use crate::records::{labelled_lists, near_labels, section, EntryKey, RELIES_ON_LABEL};
use crate::scan::Observation;
use crate::Model;

/// One valid declaration of reliance, retaining the order of its premises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelianceList {
    site: Site,
    items: Vec<RelianceItem>,
}

impl RelianceList {
    /// Where the label stands.
    pub fn site(&self) -> &Site {
        &self.site
    }

    /// The nonempty list of distinct premises.
    pub fn items(&self) -> &[RelianceItem] {
        &self.items
    }
}

/// One resolved premise cited in the body and named in the final list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelianceItem {
    target: EntryKey,
    site: Site,
}

impl RelianceItem {
    /// The kind, anchor and id of the premise.
    pub fn target(&self) -> &EntryKey {
        &self.target
    }

    /// Where the declaring entry lists the premise.
    pub fn site(&self) -> &Site {
        &self.site
    }
}

/// One obstacle to reading a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelianceProblem {
    /// The offending label or item.
    pub site: Site,
    /// What failed there.
    pub reason: RelianceReason,
}

/// Why the entry has no valid reading of its declared reliance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelianceReason {
    /// A recognizable label with unsupported formatting, its line trimmed.
    NearLabel(String),
    /// The entry's register does not admit a list.
    Elsewhere,
    /// No item follows the label.
    Empty,
    /// The first nonblank line after the list, including a second label.
    NotLast(u32),
    /// The item text does not consist of a single reference.
    NotAReference(String),
    /// The reference as written, without backticks, names a prohibited kind.
    WrongKind(String),
    /// The declared premise is the declaring entry itself.
    NamesItself,
    /// An earlier item already names this premise.
    NamedTwice(EntryKey),
    /// The target and the resolver's reason it cannot be found.
    Unresolved(EntryKey, Resolution),
    /// The body above the label does not cite this premise.
    Uncited(EntryKey),
}

fn permitted(kind: &Kind) -> bool {
    kind.name() == "design"
        || matches!(
            FoundationKind::registered(kind.name()),
            Some(FoundationKind::Principle | FoundationKind::Assumption)
        )
}

fn reference(span: &str, anchors: &Anchors) -> Option<EntryKey> {
    match candidate(span, anchors) {
        Candidate::Reference { kind, anchor, id } => Some((kind, anchor.into(), id.into())),
        _ => None,
    }
}

/// Read the optional declaration at a definition site of `entry` in the walked
/// documents. Supply anchors and entities built for this model. Absence of a
/// recognizable label gives `Ok(None)`.
///
/// # Errors
///
/// A declaration with any problem returns its problems together, with no partial list.
pub fn reliance(
    model: &Model,
    anchors: &Anchors,
    entities: &Entities,
    entry: &EntryKey,
    site: &Site,
) -> Result<Option<RelianceList>, Vec<RelianceProblem>> {
    let Some(doc) = model.documents().iter().find(|doc| doc.rel == site.file) else {
        return Ok(None);
    };
    let at = |line| Site {
        file: site.file.clone(),
        line,
    };
    let (from, to) = section(doc, site.line);
    let mut problems = Vec::new();
    let mut report = |line, reason| {
        problems.push(RelianceProblem {
            site: at(line),
            reason,
        })
    };
    for line in near_labels(model, &site.file, RELIES_ON_LABEL) {
        if (from..=to).contains(&line) {
            let text = doc.text.lines().nth(line as usize - 1).unwrap_or_default();
            report(line, RelianceReason::NearLabel(text.trim().into()));
        }
    }

    let mut declaration = None;
    for list in labelled_lists(model, site, RELIES_ON_LABEL) {
        if !permitted(&entry.0) {
            report(list.line, RelianceReason::Elsewhere);
            continue;
        }
        if list.items.is_empty() {
            report(list.line, RelianceReason::Empty);
        }
        let cited: BTreeSet<_> = doc
            .observations
            .iter()
            .filter(|o| (site.line..list.line).contains(&o.line))
            .filter_map(|o| match &o.what {
                Observation::Span(span) => reference(span, anchors),
                _ => None,
            })
            .collect();
        let mut listed = BTreeSet::new();
        let mut items = Vec::new();
        for item in list.items {
            let Some(target) = item.backticked().and_then(|span| reference(span, anchors)) else {
                report(item.line, RelianceReason::NotAReference(item.text));
                continue;
            };
            let (kind, anchor, id) = &target;
            if !permitted(kind) {
                report(
                    item.line,
                    RelianceReason::WrongKind(item.text.trim_matches('`').into()),
                );
                continue;
            }
            if &target == entry {
                report(item.line, RelianceReason::NamesItself);
                continue;
            }
            if !listed.insert(target.clone()) {
                report(item.line, RelianceReason::NamedTwice(target));
                continue;
            }
            let resolution = entities.resolve_from(anchors, kind, anchor, id, Some(&site.file));
            let resolved = resolution == Resolution::Resolved;
            if !resolved {
                report(
                    item.line,
                    RelianceReason::Unresolved(target.clone(), resolution),
                );
            }
            if !cited.contains(&target) {
                report(item.line, RelianceReason::Uncited(target));
            } else if resolved {
                items.push(RelianceItem {
                    target,
                    site: at(item.line),
                });
            }
        }
        // Every list before the last one necessarily has a following block.
        if let Some(next) = list.followed_by {
            report(list.line, RelianceReason::NotLast(next));
        } else {
            declaration = Some((at(list.line), items));
        }
    }
    if problems.is_empty() {
        Ok(declaration.map(|(site, items)| RelianceList { site, items }))
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Manifest;
    use std::path::Path;

    fn read(kind: &str, body: &str) -> Result<Option<RelianceList>, Vec<RelianceProblem>> {
        let manifest = Manifest::parse(Path::new("/nowhere"),
            "[project]\nchecker-version = \"fixture\"\nname = \"sample\"\ncomponents = [\"parts/part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n",
        ).expect("fixture manifest");
        let (file, level) = match kind {
            "goal" => ("docs/goals.md", "##"),
            "principle" => ("docs/principles.md", "###"),
            _ => ("docs/design.md", "###"),
        };
        let mut docs: Vec<(std::path::PathBuf, String)> = vec![
            (
                "docs/design.md".into(),
                "# Design\n\n### Same `##same`\n".to_string(),
            ),
            (
                "parts/part/docs/design.md".into(),
                "# Design\n\n### Same `##same`\n".into(),
            ),
            (
                "docs/principles.md".into(),
                "# Principles\n\n### Same `##same`\n".into(),
            ),
            ("docs/goals.md".into(), "# Goals\n".into()),
        ];
        let (_, text) = docs
            .iter_mut()
            .find(|(path, _)| path == Path::new(file))
            .unwrap();
        text.push_str(&format!("\n{level} Source `##source`\n\n{body}"));
        let anchors = Anchors::of(&manifest, docs.iter().map(|(path, _)| path));
        let model = Model::from_documents(docs);
        let entities = Entities::build(&model, &anchors);
        let entry: EntryKey = (Kind::new(kind), "sample".into(), "source".into());
        let site = &entities.sites(&entry.0, &entry.1, &entry.2)[0];
        reliance(&model, &anchors, &entities, &entry, site)
    }

    /// The claim: even without applicability or a persuasive argument, a principle
    /// declares distinct premises by kind and component, in source order.
    #[test]
    fn targets_keep_kind_anchor_and_site() {
        let list = read(
            "principle",
            "`principle@same`, `design@sample@same`, `design@part@same`.\n\n\
             **Relies on:**\n\n- `principle@same`\n- `design@sample@same`\n- `design@part@same`\n",
        )
        .unwrap()
        .unwrap();
        let site = |line| Site {
            file: "docs/principles.md".into(),
            line,
        };
        assert_eq!(list.site(), &site(9));
        assert_eq!(list.items().len(), 3);
        for (item, (kind, anchor, line)) in list.items().iter().zip([
            ("principle", "sample", 11),
            ("design", "sample", 12),
            ("design", "part", 13),
        ]) {
            assert_eq!(
                item.target(),
                &(Kind::new(kind), anchor.into(), "same".into())
            );
            assert_eq!(item.site(), &site(line));
        }
    }

    /// The claim: only recognizable labels within this entry declare intent.
    #[test]
    fn absent_and_near_labels_are_distinct() {
        assert_eq!(
            read(
                "design",
                "```\n**Relies on:**\n```\n<!-- **Relies on:** -->\n**Rlies on:**\n\n\
             ### Next `##next`\n\n**Relies on**:\n"
            ),
            Ok(None)
        );
        let errors = read("design", "**Relies on**:\n").unwrap_err();
        assert_eq!(
            errors,
            [RelianceProblem {
                site: Site {
                    file: "docs/design.md".into(),
                    line: 7
                },
                reason: RelianceReason::NearLabel("**Relies on**:".into())
            }]
        );
    }

    /// The claim: unreadable items, unresolved targets and structural errors remain
    /// distinguishable. The item itself cannot supply its own citation.
    #[test]
    fn malformed_lists_keep_independent_problems() {
        use RelianceReason::*;
        let errors = read("design",
            "**Relies on:**\n\n**Relies on:**\n\n- words\n- `goal@other`\n\
             - `design@sample@source`\n- `design@sample@missing`\n- `design@sample@missing`\n\nAfter.\n"
        ).unwrap_err();
        let missing = (Kind::new("design"), "sample".into(), "missing".into());
        let problem = |line, reason| RelianceProblem {
            site: Site {
                file: "docs/design.md".into(),
                line,
            },
            reason,
        };
        assert_eq!(
            errors,
            [
                problem(7, Empty),
                problem(7, NotLast(9)),
                problem(11, NotAReference("words".into())),
                problem(12, WrongKind("goal@other".into())),
                problem(13, NamesItself),
                problem(14, Unresolved(missing.clone(), Resolution::Undefined)),
                problem(14, Uncited(missing.clone())),
                problem(15, NamedTwice(missing)),
                problem(9, NotLast(17)),
            ]
        );
    }

    /// The claim: each misplaced list has a site even when it has no readable item.
    #[test]
    fn prohibited_entries_keep_label_sites() {
        let errors = read("goal", "**Relies on:**\n\n**Relies on:**\n").unwrap_err();
        assert_eq!(
            errors,
            [5, 7].map(|line| RelianceProblem {
                site: Site {
                    file: "docs/goals.md".into(),
                    line
                },
                reason: RelianceReason::Elsewhere
            })
        );
    }
}
