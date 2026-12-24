//! What a heading register says outside its entries. A goal can depend on a
//! priority in the opening or on a condition its group states once, and the
//! entry alone shows neither. See `design@model@shared-text-of-a-heading-register`.

use crate::entity::Site;
use crate::model::{Document, Model};
use crate::scan::Observation;
use crate::source::md::metadata_end;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Shared text, from one heading to the next heading or entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// The heading, or the first line of text written above any heading.
    pub site: Site,
    /// The heading's level and text, or nothing for text above any heading.
    pub heading: Option<(u8, String)>,
    /// The Markdown below the heading. Empty when the heading stands alone.
    pub text: String,
    /// How many entries come before it in reading order.
    pub position: usize,
    /// Which entries it applies to, by their position in reading order.
    pub governs: Range<usize>,
    /// Whether those entries stand in its own section, so that its title names them.
    pub group: bool,
}

/// The passages of one register that apply to the entry at `position`, from the
/// widest to the narrowest, so that neighbouring entries share their first ones.
pub(crate) fn governing(passages: &[Passage], position: usize) -> Vec<&Passage> {
    let mut found: Vec<_> = passages
        .iter()
        .filter(|p| p.governs.contains(&position))
        .collect();
    // Stable, so passages of equal reach keep the author's order.
    found.sort_by_key(|p| std::cmp::Reverse(p.governs.len()));
    found
}

/// The documents a directory's README links, in the order it lists them, whether
/// or not they exist. A URL, a fragment and an absolute path name no document here.
/// A path in backticks is a reference in prose and lists nothing.
pub fn linked_documents(model: &Model, readme: &Path, dir: &Path) -> Vec<PathBuf> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == readme) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for located in &doc.observations {
        let Observation::Link(target) = &located.what else {
            continue;
        };
        let file = target.split('#').next().unwrap_or(target);
        if file.is_empty() || crate::resolver::has_scheme(file) || file.starts_with('/') {
            continue;
        }
        out.push(dir.join(file));
    }
    out
}

/// A heading that can open an entry or shared text, with its section's reach.
struct Division<'a> {
    line: u32,
    level: u8,
    text: &'a str,
    /// Entries in its section, by their position in the document.
    entries: Range<usize>,
}

/// The shared text of a document whose entries sit at `level`, where `before`
/// entries precede the document's own.
///
/// A section that holds entries is a group and speaks for them alone. A section
/// that holds none, such as one on what to do when goals compete, speaks for
/// everything under the heading around it.
pub(crate) fn of_document(doc: &Document, level: u8, before: usize) -> Vec<Passage> {
    let headings: Vec<_> = doc
        .observations_of(|what| match what {
            Observation::Heading { level: l, text } if *l <= level => Some((*l, text.as_str())),
            _ => None,
        })
        .collect();
    let mut count = 0;
    let first_entry: Vec<usize> = headings
        .iter()
        .map(|(_, (l, _))| {
            let at = count;
            count += usize::from(*l == level);
            at
        })
        .collect();
    let divisions: Vec<_> = headings
        .iter()
        .enumerate()
        .map(|(i, &(line, (l, text)))| {
            let next = (i + 1..headings.len()).find(|&n| headings[n].1 .0 <= l);
            Division {
                line,
                level: l,
                text,
                entries: first_entry[i]..next.map_or(count, |n| first_entry[n]),
            }
        })
        .collect();

    let lines: Vec<&str> = doc.text.lines().collect();
    let text = |after: usize, next: Option<&Division<'_>>| {
        let end = next.map_or(lines.len(), |d| d.line as usize - 1);
        lines[after.min(end)..end].join("\n").trim().to_owned()
    };
    let site = |line| Site {
        file: doc.rel.clone(),
        line,
    };
    let mut out = Vec::new();
    let start = metadata_end(&doc.text) as usize;
    let preface = text(start, divisions.first());
    if !preface.is_empty() {
        let blank = lines[start..]
            .iter()
            .take_while(|l| l.trim().is_empty())
            .count();
        out.push(Passage {
            site: site((start + blank) as u32 + 1),
            heading: None,
            text: preface,
            position: before,
            governs: before..before + count,
            group: false,
        });
    }
    for (i, division) in divisions.iter().enumerate() {
        if division.level == level {
            continue;
        }
        let mut entries = division.entries.clone();
        if entries.is_empty() {
            // Walk out through the headings around this one to the first that
            // holds entries. The document holds them all.
            let mut inside = division.level;
            entries = 0..count;
            for outer in divisions[..i].iter().rev() {
                if outer.level < inside {
                    inside = outer.level;
                    if !outer.entries.is_empty() {
                        entries = outer.entries.clone();
                        break;
                    }
                }
            }
        }
        out.push(Passage {
            site: site(division.line),
            heading: Some((division.level, division.text.trim().to_owned())),
            text: text(division.line as usize, divisions.get(i + 1)),
            position: before + first_entry[i],
            governs: before + entries.start..before + entries.end,
            group: !division.entries.is_empty(),
        });
    }
    out
}

/// The README of a directory whole, since nothing marks where its introduction
/// ends and a priority written below the list of documents applies as much as
/// one above it.
pub(crate) fn of_readme(doc: &Document, entries: usize) -> Option<Passage> {
    let title = doc
        .observations_of(|what| match what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        })
        .next()
        .filter(|(line, _)| {
            let start = metadata_end(&doc.text) as usize;
            doc.text
                .lines()
                .take(*line as usize - 1)
                .skip(start)
                .all(|l| l.trim().is_empty())
        });
    let after = title.map_or(metadata_end(&doc.text), |(line, _)| line);
    let text = doc
        .text
        .lines()
        .skip(after as usize)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();
    if title.is_none() && text.is_empty() {
        return None;
    }
    Some(Passage {
        site: Site {
            file: doc.rel.clone(),
            line: title.map_or(1, |(line, _)| line),
        },
        heading: title.map(|(_, (level, text))| (level, text.trim().to_owned())),
        text,
        position: 0,
        governs: 0..entries,
        group: true,
    })
}

#[cfg(test)]
mod tests {
    use crate::entity::Anchors;
    use crate::inventory::RegisterInventory;
    use crate::{Manifest, Model};
    use std::path::Path;

    fn goals(docs: &[(&str, &str)]) -> RegisterInventory {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nname = \"sample\"\nchecker-version = \"fixture\"\n\
             components = []\n[walk]\nskip-dirs = []\nskip-files = []\n",
        )
        .unwrap();
        let model = Model::from_documents(
            docs.iter()
                .map(|(path, text)| ((*path).into(), (*text).into()))
                .collect(),
        );
        let anchors = Anchors::of(&manifest, model.listing());
        let register = anchors.registers().by_name("goal").unwrap();
        let root = anchors.by_name("sample").unwrap();
        RegisterInventory::read(&model, &anchors, root, register)
    }

    /// The text that reaches a reader of one goal, widest first.
    fn context<'a>(inventory: &'a RegisterInventory, id: &str) -> Vec<&'a str> {
        let entry = inventory
            .entries
            .iter()
            .find(|e| e.id.as_deref() == Some(id))
            .unwrap();
        inventory
            .context_of(&entry.site)
            .into_iter()
            .map(|p| p.text.as_str())
            .collect()
    }

    #[test]
    fn a_goal_inherits_its_own_group_and_the_sections_without_goals() {
        let inventory = goals(&[(
            "docs/goals.md",
            "---\nstatus: agreed\n---\n# Goals\n\nOpening.\n\n### Alone `##stands-alone`\n\n\
             ## Offline\n\nWithout a network.\n\n### Notes `##offline-notes`\n\n#### Detail\n\n\
             ## Online\n\n### Sync `##online-sync`\n\n## When goals compete\n\nSafety first.\n",
        )]);
        assert_eq!(
            context(&inventory, "stands-alone"),
            ["Opening.", "Safety first."]
        );
        assert_eq!(
            context(&inventory, "offline-notes"),
            ["Opening.", "Safety first.", "Without a network."]
        );
        // The title of a group can carry its condition on its own.
        assert_eq!(
            context(&inventory, "online-sync"),
            ["Opening.", "Safety first.", ""]
        );
        let order: Vec<_> = inventory
            .passages
            .iter()
            .map(|p| (p.position, p.site.line))
            .collect();
        assert_eq!(order, [(0, 4), (1, 10), (2, 18), (3, 22)]);
    }

    #[test]
    fn a_split_register_follows_its_readme_and_keeps_documents_apart() {
        let inventory = goals(&[
            (
                "docs/goals/README.md",
                "# Goals\n\nOpening.\n\n- [Users](users.md)\n- [Builders](./builders.md)\n\n\
                 Users come first.\n",
            ),
            (
                "docs/goals/builders.md",
                "# Builders\n\nOne laptop.\n\n### Build `##build-alone`\n",
            ),
            (
                "docs/goals/users.md",
                "Every user.\n\n### Read `##read-notes`\n",
            ),
        ]);
        let ids: Vec<_> = inventory
            .entries
            .iter()
            .map(|e| e.id.as_deref().unwrap())
            .collect();
        assert_eq!(ids, ["read-notes", "build-alone"]);
        let read = context(&inventory, "read-notes");
        assert!(
            read[0].starts_with("Opening.") && read[0].ends_with("Users come first."),
            "{read:?}"
        );
        assert_eq!(read[1..], ["Every user."]);
        assert_eq!(context(&inventory, "build-alone")[1..], ["One laptop."]);
    }

    /// A rule of one part must not reach the goals of another.
    #[test]
    fn a_section_without_goals_speaks_for_the_heading_around_it() {
        let inventory = goals(&[(
            "docs/goals.md",
            "# Goals\n\n# Tools\n\n### Cut `##cut-things`\n\n## When tools compete\n\n\
             Cut first.\n\n# Service\n\n### Sync `##sync-things`\n",
        )]);
        assert!(context(&inventory, "cut-things").contains(&"Cut first."));
        assert!(!context(&inventory, "sync-things").contains(&"Cut first."));
    }

    #[test]
    fn metadata_is_no_shared_text() {
        for mark in ["---", "+++"] {
            let block = format!("{mark}\nstatus = \"agreed\"\n{mark}\n");
            let whole = goals(&[(
                "docs/goals.md",
                &format!("{block}\nOpening.\n\n### One `##goal-one`\n"),
            )]);
            assert_eq!(context(&whole, "goal-one"), ["Opening."], "{mark}");
            let split = goals(&[
                ("docs/goals/README.md", &format!("{block}\nOpening.\n")),
                ("docs/goals/one.md", "### One `##goal-one`\n"),
            ]);
            assert_eq!(context(&split, "goal-one"), ["Opening."], "{mark}");
        }
    }

    /// The README can hold the priority between the goals, so a listing says that it is missing.
    #[test]
    fn a_readme_that_cannot_be_read_is_named() {
        let inventory = goals(&[
            ("docs/goals/README.md", "# Goals\n\n<!-- never closed\n"),
            ("docs/goals/one.md", "### One `##goal-one`\n"),
        ]);
        assert_eq!(inventory.unreadable, [Path::new("docs/goals/README.md")]);
    }
}
