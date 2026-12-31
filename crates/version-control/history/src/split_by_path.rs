//! `split-by-path` divides each commit that changes files of several groups. See
//! `design@history@splitting-by-path`.

use crate::output::outln;
use crate::range;
use crate::rewrite;
use crate::same_files::{self, path_of, shown, Piece, Replacement, RepoPath};
use knowledge_architect_git::{self as git, CommitObject, ObjectId, TreeChange};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

/// Files that go into a commit of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathGroup {
    /// Stands in the subject of its commits.
    pub name: String,
    /// Git's pathspecs, from the top of the repository. A file belongs here if they match it.
    pub patterns: Vec<String>,
}

/// The arguments of `split-by-path`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitByPathArgs {
    /// The groups, in the order of their commits. The files that none matches come before them.
    pub groups: Vec<PathGroup>,
    /// The commits to split, as revisions. Without any, each one of the range.
    pub commits: Vec<String>,
    /// The revision given as `--base`. It replaces the base that the project configures.
    pub base: Option<String>,
    /// Write the result. Without it the command only prints its plan.
    pub apply: bool,
}

/// What is wrong with the names of `groups`.
fn names_refusal(groups: &[PathGroup]) -> Option<String> {
    if groups.is_empty() {
        return Some("no group: give at least one with `--group <name>=<pattern>`".to_string());
    }
    let mut seen = BTreeSet::new();
    for PathGroup { name, patterns } in groups {
        // The name goes into messages of any encoding, and ASCII reads the same in nearly all.
        if name.trim() != name || name.is_empty() || !name.bytes().all(|b| (32..127).contains(&b)) {
            return Some(format!(
                "`{name}` cannot name a group: use printable ASCII with no space at the ends"
            ));
        }
        if !seen.insert(name) {
            return Some(format!("two groups are named `{name}`"));
        }
        if patterns.iter().any(String::is_empty) || patterns.is_empty() {
            return Some(format!("the group `{name}` has an empty pattern"));
        }
    }
    None
}

/// The message for the files of `group`, with its name at the end of the subject. As for git, that is
/// the whole first paragraph.
fn message_for(message: &[u8], group: &str) -> Vec<u8> {
    let mut end = 0;
    for line in message.split_inclusive(|b| *b == b'\n') {
        // Blank lines can stand before it, in a commit that git did not write itself.
        if line.trim_ascii().is_empty() && !message[..end].trim_ascii().is_empty() {
            break;
        }
        end += line.len();
    }
    let subject = message[..end].trim_ascii_end();
    [
        subject,
        format!(" ({group})").as_bytes(),
        &message[subject.len()..],
    ]
    .concat()
}

/// Whether `inner` is a path below `outer`.
fn below(inner: &[u8], outer: &[u8]) -> bool {
    inner
        .strip_prefix(outer)
        .is_some_and(|rest| rest.starts_with(b"/"))
}

/// `changes` as `write_tree` takes them. Where a file becomes a directory, or the other way around,
/// it makes room for what it puts there, and refuses to be told as well.
fn writable(changes: &[&TreeChange]) -> Vec<TreeChange> {
    let put: Vec<&RepoPath> = changes
        .iter()
        .filter(|c| matches!(c, TreeChange::Put { .. }))
        .map(|c| path_of(c))
        .collect();
    changes
        .iter()
        .filter(|c| match c {
            TreeChange::Put { .. } => true,
            TreeChange::Remove { path } => !put.iter().any(|p| below(p, path) || below(path, p)),
        })
        .map(|c| (*c).clone())
        .collect()
}

/// The changes of one commit that belong to a group, by its index. `None` is for the files that no
/// group matches.
type Part<'a> = (Option<usize>, Vec<&'a TreeChange>);

/// The changes of one commit by group, `None` for the files that no group matches. Groups without a
/// change are left out. `claimed` holds the paths that each group matches.
///
/// `Err` says why they cannot be divided.
fn divide<'a>(
    changes: &'a [TreeChange],
    groups: &[PathGroup],
    claimed: &[BTreeSet<RepoPath>],
) -> Result<Vec<Part<'a>>, String> {
    let mut parts: BTreeMap<Option<usize>, Vec<&TreeChange>> = BTreeMap::new();
    let mut of: BTreeMap<&RepoPath, Option<usize>> = BTreeMap::new();
    for change in changes {
        let path = path_of(change);
        let mut claims = (0..groups.len()).filter(|g| claimed[*g].contains(path));
        let group = claims.next();
        if let (Some(first), Some(second)) = (group, claims.next()) {
            return Err(format!(
                "the groups `{}` and `{}` both match {}",
                groups[first].name,
                groups[second].name,
                shown(path)
            ));
        }
        of.insert(path, group);
        parts.entry(group).or_default().push(change);
    }
    // Half of such a change cannot be written, since a name is a file or a directory.
    for (path, group) in &of {
        for (at, _) in path.iter().enumerate().filter(|(_, b)| **b == b'/') {
            if let Some((outer, other)) = of.get_key_value(&path[..at].to_vec()) {
                if other != group {
                    return Err(format!(
                        "{} becomes a directory or stops being one, and {} below it is in another \
                         group: name them in the same group",
                        shown(outer),
                        shown(path)
                    ));
                }
            }
        }
    }
    // `None` sorts first, so what no group matches comes before the groups.
    Ok(parts.into_iter().collect())
}

/// The commits for `parts`, the changes of the commit `id` after a commit with the tree `parent`. It
/// adds the lines of the plan about them to `lines`.
fn cut(
    top: &Path,
    id: &ObjectId,
    object: &CommitObject,
    parent: &ObjectId,
    parts: &[Part],
    groups: &[PathGroup],
    lines: &mut Vec<String>,
) -> Result<Vec<Piece>, String> {
    let mut pieces = Vec::new();
    let mut tree = parent.clone();
    for (at, (group, part)) in parts.iter().enumerate() {
        // The last one takes the files of the old commit, so nothing can be missing after it.
        tree = if at + 1 == parts.len() {
            object.tree()
        } else {
            git::write_tree(top, Some(&tree), &writable(part))
                .map_err(|e| format!("cannot write the files of a part of {id}: {e}"))?
        };
        let message = match (at, group) {
            (0, _) | (_, None) => object.message().to_vec(),
            (_, Some(g)) => message_for(object.message(), &groups[*g].name),
        };
        lines.push(format!(
            "    {} file(s): {}",
            part.len(),
            rewrite::first_line(&message)
        ));
        pieces.push(Piece {
            tree: tree.clone(),
            message,
            paths: part.iter().map(|c| path_of(c).clone()).collect(),
        });
    }
    let group_of = |path: &RepoPath| {
        let found = pieces.iter().position(|p| p.paths.contains(path));
        found.expect("both paths of a moved file are changes of the commit")
    };
    for (from, to) in git::renames(top, parent, &object.tree(), false)
        .map_err(|e| format!("cannot look for moved files in {id}: {e}"))?
    {
        if group_of(&from) != group_of(&to) {
            lines.push(format!(
                "    history cut: {} becomes {} in another commit, so git no longer sees a move",
                shown(&from),
                shown(&to)
            ));
        }
    }
    Ok(pieces)
}

/// Run `split-by-path`. `configured` is the base from the manifest.
pub(crate) fn split_by_path(
    top: &Path,
    args: &SplitByPathArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    let groups = &args.groups;
    if let Some(refusal) = names_refusal(groups) {
        return Err(format!("{refusal}; nothing was written"));
    }
    let base = range::base(args.base.as_deref(), configured)?;
    let range = range::range(top, base)?;
    let named = rewrite::resolve_each(top, &args.commits)?;
    let base_line = range::base_line(top, &range)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let mut refusals = same_files::refusals(top, &range, &old)?;
    refusals.extend(
        named
            .iter()
            .filter(|c| !old.iter().any(|(id, _)| id == *c))
            .map(|c| format!("commit {c} is not in the range")),
    );
    let mut places = BTreeMap::new();
    let mut lines = Vec::new();
    // For each commit of the new history, the group of each piece.
    let mut held: BTreeMap<ObjectId, Vec<Option<usize>>> = BTreeMap::new();
    let mut matched = vec![0; groups.len()];
    let commits = if refusals.is_empty() {
        same_files::with_parent_trees(top, &range, &old)?
    } else {
        Vec::new()
    };
    let read = |e: std::io::Error| format!("cannot read what the commits change: {e}");
    for (id, object, parent) in commits {
        let changes = git::tree_changes(top, &parent, &object.tree(), &[]).map_err(read)?;
        if changes.is_empty() {
            continue;
        }
        let mut claimed = Vec::new();
        for (group, count) in groups.iter().zip(&mut matched) {
            let paths: BTreeSet<RepoPath> =
                git::tree_changes(top, &parent, &object.tree(), &group.patterns)
                    .map_err(read)?
                    .iter()
                    .map(|c| path_of(c).clone())
                    .collect();
            *count += paths.len();
            claimed.push(paths);
        }
        let asked = named.is_empty() || named.contains(id);
        let parts = match divide(&changes, groups, &claimed) {
            Ok(parts) => parts,
            Err(why) if asked => {
                refusals.push(format!("commit {id}: {why}"));
                continue;
            }
            Err(_) => continue,
        };
        if !asked && parts.len() > 1 {
            continue;
        }
        held.insert(id.clone(), parts.iter().map(|(g, _)| *g).collect());
        let subject = rewrite::first_line(object.message());
        if parts.len() < 2 {
            if named.contains(id) {
                lines.push(format!("stays whole: {id} {subject}"));
            }
            continue;
        }
        lines.push(format!("split {id} {subject}"));
        let pieces = cut(top, id, object, &parent, &parts, groups, &mut lines)?;
        places.insert(id.clone(), pieces);
    }
    for (group, count) in groups.iter().zip(&matched) {
        if *count == 0 && refusals.is_empty() {
            lines.push(format!(
                "group {}: no commit of the range changes a file it matches",
                group.name
            ));
        }
    }
    if places.is_empty() && refusals.is_empty() {
        for line in &lines {
            outln!("{line}");
        }
        outln!("{base_line}");
        outln!("range: {}..{}", range.merge_base, range.head);
        outln!("nothing to split: no commit asked for changes files of two groups");
        return Ok(ExitCode::SUCCESS);
    }
    if refusals.is_empty() {
        let count: usize = places.values().map(Vec::len).sum();
        let plan = format!("plan: split {} commit(s) into {count}", places.len());
        lines.insert(0, plan);
    }
    let asked = Replacement {
        command: "split-by-path",
        lines,
        refusals,
        places,
    };
    same_files::run(top, &range, &base_line, &old, &asked, args.apply, |done| {
        // The next step is often to gather them, and this spares looking for the ids.
        let mut lines = Vec::new();
        for (at, group) in groups.iter().enumerate() {
            let ids: Vec<&str> = done
                .iter()
                .filter_map(|(id, new)| held.get(id).map(|parts| parts.iter().zip(new)))
                .flatten()
                .filter(|(part, _)| **part == Some(at))
                .map(|(_, id)| id.as_str())
                .collect();
            if !ids.is_empty() {
                lines.push(format!("commits of {}: {}", group.name, ids.join(" ")));
            }
        }
        lines
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second line of the subject belongs to it, and what follows stays byte for byte.
    #[test]
    fn the_name_of_the_group_ends_the_subject() {
        for (old, new) in [
            ("S\n\nb \n\n", "S (r)\n\nb \n\n"),
            ("S", "S (r)"),
            ("\n\nS\n\nb\n", "\n\nS (r)\n\nb\n"),
            ("one\ntwo \n\nb\n", "one\ntwo (r) \n\nb\n"),
        ] {
            let found = message_for(old.as_bytes(), "r");
            assert_eq!(String::from_utf8_lossy(&found), new, "{old:?}");
        }
    }
}
