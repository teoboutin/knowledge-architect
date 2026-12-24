//! The goals by title, for a reader who has no reason yet to look for one.
//! See `design@knowledge@goal-titles-on-arrival`.

use crate::entity::Anchors;
use crate::inventory::RegisterInventory;
use crate::manifest::GOAL_REGISTER;
use crate::passages::Passage;
use crate::{Manifest, Model};
use std::fmt::Write;

/// A nested Markdown list of the goals with their citations, under the names of
/// their groups. Empty while the project has no goal.
///
/// A goal the model cannot name is left out. Every writer refuses such a tree
/// first, so no committed list lacks one silently.
pub fn goal_titles(manifest: &Manifest, model: &Model) -> String {
    let anchors = Anchors::of(manifest, model.listing());
    let Some((root, register, home)) = anchors
        .instances()
        .into_iter()
        .find(|(_, register, _)| register.name == GOAL_REGISTER)
    else {
        return String::new();
    };
    let inventory = RegisterInventory::read(model, &anchors, root, register);
    // The title of the whole register names no group. In a split register the
    // title of each document does.
    let groups: Vec<&Passage> = inventory
        .passages
        .iter()
        .filter(|p| p.group && p.site.file != home.readme)
        .filter(|p| {
            p.site.file != home.file || p.heading.as_ref().is_some_and(|(level, _)| *level > 1)
        })
        .collect();
    let mut text = String::new();
    let mut row = |depth: usize, words: &str| {
        writeln!(text, "{}- {words}", "  ".repeat(depth)).unwrap();
    };
    for (position, entry) in inventory.entries.iter().enumerate() {
        let around: Vec<_> = groups
            .iter()
            .filter(|p| p.governs.contains(&position))
            .collect();
        for (depth, group) in around.iter().enumerate() {
            if let (true, Some((_, title))) = (group.governs.start == position, &group.heading) {
                row(depth, &without_links(title));
            }
        }
        if let (Some(title), Some(id)) = (&entry.title, &entry.id) {
            let title = without_links(title);
            row(around.len(), &format!("{title} · `{GOAL_REGISTER}@{id}`"));
        }
    }
    text
}

/// A heading with each link reduced to its words. Its target starts at the
/// goals file and would lead elsewhere from another document.
fn without_links(title: &str) -> String {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut out = String::new();
    let mut copied = 0;
    // The outer range of the link being read and the end of its words.
    let mut link: Option<(std::ops::Range<usize>, Option<usize>)> = None;
    for (event, span) in Parser::new(title).into_offset_iter() {
        match event {
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) if link.is_none() => {
                link = Some((span, None));
            }
            Event::End(TagEnd::Link | TagEnd::Image)
                if link.as_ref().is_some_and(|(outer, _)| *outer == span) =>
            {
                if let Some((outer, Some(end))) = link.take() {
                    out.push_str(&title[copied.min(end)..end]);
                    copied = outer.end;
                }
            }
            _ => {
                if let Some((outer, end)) = &mut link {
                    if end.is_none() {
                        out.push_str(&title[copied..outer.start]);
                        copied = span.start;
                    }
                    *end = Some(end.map_or(span.end, |e| e.max(span.end)));
                }
            }
        }
    }
    out.push_str(&title[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn titles(docs: &[(&str, &str)]) -> String {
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
        goal_titles(&manifest, &model)
    }

    #[test]
    fn groups_contain_their_goals_and_a_section_without_goals_is_no_group() {
        assert_eq!(
            titles(&[(
                "docs/goals.md",
                "# Goals\n\n### Alone `##stands-alone`\n\n## When goals compete\n\nSafety.\n\n\
                 ## Offline `mode`\n\n### Read [notes](notes.md#top) on `x` `##read-notes`\n",
            )]),
            "- Alone · `goal@stands-alone`\n- Offline `mode`\n  \
             - Read notes on `x` · `goal@read-notes`\n"
        );
        assert_eq!(titles(&[("docs/goals.md", "# Goals\n\nNone yet.\n")]), "");
        assert_eq!(titles(&[]), "");
    }

    #[test]
    fn documents_of_a_split_register_are_groups_in_reading_order() {
        assert_eq!(
            titles(&[
                (
                    "docs/goals/README.md",
                    "# Goals\n\n- [Users](users.md)\n- [Builders](builders.md)\n",
                ),
                (
                    "docs/goals/builders.md",
                    "# Builders\n\n### Build `##build-alone`\n",
                ),
                (
                    "docs/goals/users.md",
                    "# Users\n\n### Read `##read-notes`\n\n## Offline\n\n### Write `##write-notes`\n",
                ),
            ]),
            "- Users\n  - Read · `goal@read-notes`\n  - Offline\n    - Write · `goal@write-notes`\n\
             - Builders\n  - Build · `goal@build-alone`\n"
        );
    }

    #[test]
    fn links_become_words() {
        for (title, words) in [
            ("[a](b.md)", "a"),
            ("Say [`a` b](c(d).md) and ![e](f.png)", "Say `a` b and e"),
            ("Keep `[a](b.md)`", "Keep `[a](b.md)`"),
            ("Plain", "Plain"),
        ] {
            assert_eq!(without_links(title), words);
        }
    }
}
