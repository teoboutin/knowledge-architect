//! The goals by title, for a reader who has no reason yet to look for one.
//! See `design@knowledge@goal-titles-on-arrival`.

use crate::entity::Anchors;
use crate::inventory::RegisterInventory;
use crate::manifest::GOAL_REGISTER;
use crate::passages::Passage;
use crate::{slashed, Manifest, Model};
use std::collections::HashSet;
use std::fmt::Write;

/// A nested Markdown list of the goals with their citations, under the names of
/// their groups. Empty while the project has no goal.
///
/// # Errors
///
/// Names the first goal that the list would lose or confuse with another: one
/// without a title or an identifier, one that is not at heading level three, one
/// whose identifier another goal has, or any in a file that cannot be read.
pub fn goal_titles(manifest: &Manifest, model: &Model) -> Result<String, String> {
    let anchors = Anchors::of(manifest, model.listing());
    let Some((root, register, home)) = anchors
        .instances()
        .into_iter()
        .find(|(_, register, _)| register.name == GOAL_REGISTER)
    else {
        return Ok(String::new());
    };
    let inventory = RegisterInventory::read(model, &anchors, root, register);
    if let Some(file) = inventory.unreadable.first() {
        return Err(format!("the goals in {} cannot be read", slashed(file)));
    }
    // Version 0.12 wrote goals at level two, where they define nothing now.
    let misplaced = |p: &&Passage| p.heading.as_ref().is_some_and(|(_, t)| t.contains("`##"));
    if let Some(p) = inventory.passages.iter().find(misplaced) {
        let at = format!("{}:{}", slashed(&p.site.file), p.site.line);
        return Err(format!("the goal at {at} is not at heading level three"));
    }
    let mut seen = HashSet::new();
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
        let at = format!("{}:{}", slashed(&entry.site.file), entry.site.line);
        let (Some(title), Some(id)) = (&entry.title, &entry.id) else {
            return Err(format!("the goal at {at} has no title or no identifier"));
        };
        if !seen.insert(id) {
            return Err(format!(
                "the goal at {at} has the identifier `{id}` of another goal"
            ));
        }
        let title = without_links(title);
        row(around.len(), &format!("{title} · `{GOAL_REGISTER}@{id}`"));
    }
    Ok(text)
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
        listed(docs).unwrap()
    }

    fn listed(docs: &[(&str, &str)]) -> Result<String, String> {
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

    /// A list that lacked a goal, or named two alike, would look complete to its reader.
    #[test]
    fn a_goal_that_cannot_be_listed_is_named() {
        for (goals, at) in [
            ("### Good `##good`\n\n### Lost\n", "docs/goals.md:5"),
            ("## Old `##old`\n\nText.\n", "docs/goals.md:3"),
            ("### One `##same`\n\n### Two `##same`\n", "`same`"),
        ] {
            let reason = listed(&[("docs/goals.md", &format!("# Goals\n\n{goals}"))]).unwrap_err();
            assert!(reason.contains(at), "{reason}");
        }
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
