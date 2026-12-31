//! `prune-dead-paths` removes from each commit the files that the range adds and deletes again. See
//! `design@history@what-a-prune-removes`.

use crate::mentions;
use crate::output::outln;
use crate::range;
use crate::rewrite;
use crate::same_files::{self, path_of, shown, Piece, Replacement, RepoPath};
use knowledge_architect_git::{self as git, ObjectId, TreeChange};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Paths that a project wants to stay in its history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPaths {
    /// The directory where the patterns start.
    pub dir: PathBuf,
    /// Git's pathspecs.
    pub patterns: Vec<String>,
}

/// The arguments of `prune-dead-paths`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PruneDeadPathsArgs {
    /// Git's pathspecs, from the top of the repository. Only what they match together is removed, so
    /// `:(exclude)` takes files out again. Without any, every dead path. The exact path of a file removes it even if it would be kept.
    pub paths: Vec<String>,
    /// What the project keeps. `None` keeps nothing on its behalf.
    pub keep: Option<KeptPaths>,
    /// The revision given as `--base`. It replaces the base that the project configures.
    pub base: Option<String>,
    /// Write the result. Without it the command only prints its plan.
    pub apply: bool,
}

/// Why a dead path stays.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Kept {
    /// The project asks for it.
    Project,
    /// Git follows the history of this file at HEAD to it.
    MovedTo(RepoPath),
}

/// The file of `head` that `path` became by one or more moves. `moves` holds every move of the range.
fn moved_to(
    path: &RepoPath,
    moves: &BTreeMap<RepoPath, BTreeSet<RepoPath>>,
    head: &BTreeSet<RepoPath>,
) -> Option<RepoPath> {
    let mut seen = BTreeSet::from([path]);
    let mut open = vec![path];
    while let Some(at) = open.pop() {
        for next in moves.get(at).into_iter().flatten() {
            if head.contains(next) {
                return Some(next.clone());
            }
            if seen.insert(next) {
                open.push(next);
            }
        }
    }
    None
}

/// The dead paths to remove, and those that stay with the reason. `dead` holds those that the
/// arguments match, and `exact` the arguments as written.
fn select(
    dead: BTreeSet<RepoPath>,
    exact: &[String],
    project: &BTreeSet<RepoPath>,
    moves: &BTreeMap<RepoPath, BTreeSet<RepoPath>>,
    head: &BTreeSet<RepoPath>,
) -> (BTreeSet<RepoPath>, BTreeMap<RepoPath, Kept>) {
    let mut gone = BTreeSet::new();
    let mut kept = BTreeMap::new();
    for path in dead {
        let why = if exact.iter().any(|e| e.as_bytes() == path) {
            None
        } else if project.contains(&path) {
            Some(Kept::Project)
        } else {
            moved_to(&path, moves, head).map(Kept::MovedTo)
        };
        match why {
            Some(why) => {
                kept.insert(path, why);
            }
            None => {
                gone.insert(path);
            }
        }
    }
    (gone, kept)
}

/// What the range does to the paths it touches.
#[derive(Debug, Default)]
struct Touched {
    /// Added and deleted again. HEAD does not have them, and neither does the base.
    dead: BTreeSet<RepoPath>,
    /// Touched and still at HEAD.
    alive: BTreeSet<RepoPath>,
    /// The base has them and HEAD does not, so the branch means to delete them.
    deleted: BTreeSet<RepoPath>,
}

/// Sort the paths of `commits`, the changes of each commit, oldest first. `net` holds the paths
/// where HEAD differs from the base.
fn touched(commits: &[Vec<TreeChange>], net: &BTreeSet<RepoPath>) -> Touched {
    let mut there: BTreeMap<&RepoPath, bool> = BTreeMap::new();
    for change in commits.iter().flatten() {
        match change {
            TreeChange::Put { path, .. } => there.insert(path, true),
            TreeChange::Remove { path } => there.insert(path, false),
        };
    }
    let mut out = Touched::default();
    for (path, at_head) in there {
        let set = match (at_head, net.contains(path)) {
            (true, _) => &mut out.alive,
            (false, true) => &mut out.deleted,
            (false, false) => &mut out.dead,
        };
        set.insert(path.clone());
    }
    out
}

/// Why `exact`, the exact path of a file, cannot be removed. `None` for a pattern or a dead path.
fn argument_refusal(exact: &str, touched: &Touched) -> Option<String> {
    let path = exact.as_bytes();
    if touched.alive.contains(path) {
        return Some(format!(
            "{exact} is still at HEAD: delete it and commit that, then run this again"
        ));
    }
    touched.deleted.contains(path).then(|| {
        format!(
            "{exact} was there before the branch, which deletes it: that is a change of the branch, \
             and removing it here would bring the file back"
        )
    })
}

/// The size of each file of `gone` in its largest version. A submodule has none.
fn largest(
    top: &Path,
    range: &range::Range,
    gone: &BTreeSet<RepoPath>,
) -> Result<BTreeMap<RepoPath, u64>, String> {
    let blobs = git::added_blobs(top, &range.merge_base, &range.head)
        .map_err(|e| format!("cannot read the sizes of the files: {e}"))?;
    let mut sizes: BTreeMap<RepoPath, u64> = BTreeMap::new();
    for blob in blobs {
        for added in blob.paths.into_iter().filter(|p| gone.contains(&p.path)) {
            let size = sizes.entry(added.path).or_default();
            *size = blob.size.max(*size);
        }
    }
    Ok(sizes)
}

/// Run `prune-dead-paths`. `configured` is the base from the manifest.
pub(crate) fn prune_dead_paths(
    top: &Path,
    args: &PruneDeadPathsArgs,
    configured: Option<&str>,
) -> Result<ExitCode, String> {
    let read = |e: std::io::Error| format!("cannot read what the commits change: {e}");
    let base = range::base(args.base.as_deref(), configured)?;
    let range = range::range(top, base)?;
    let base_line = range::base_line(top, &range)?;
    let old = rewrite::commits(top, &range.merge_base, &range.head)?;
    let mut asked = Replacement {
        command: "prune-dead-paths",
        lines: Vec::new(),
        refusals: same_files::refusals(top, &range, &old)?,
        places: BTreeMap::new(),
    };
    let commits = if asked.refusals.is_empty() {
        same_files::with_parent_trees(top, &range, &old)?
    } else {
        return same_files::run(top, &range, &base_line, &old, &asked, args.apply, |_| {
            Vec::new()
        });
    };
    let changes = commits
        .iter()
        .map(|(_, object, parent)| git::tree_changes(top, parent, &object.tree(), &[]))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(read)?;
    let net: BTreeSet<RepoPath> = match (commits.first(), commits.last()) {
        (Some((_, _, before)), Some((_, last, _))) => git::changed_paths(top, before, &last.tree())
            .map_err(read)?
            .into_iter()
            .collect(),
        _ => BTreeSet::new(),
    };
    let touched = touched(&changes, &net);

    // Only the commits that touch a dead path can tell more about one.
    let on_dead: Vec<(&ObjectId, ObjectId)> = commits
        .iter()
        .zip(&changes)
        .filter(|(_, c)| c.iter().any(|c| touched.dead.contains(path_of(c))))
        .map(|((_, object, parent), _)| (parent, object.tree()))
        .collect();
    let matching = |dir: &Path, patterns: &[String]| -> Result<BTreeSet<RepoPath>, String> {
        let mut found = BTreeSet::new();
        for (parent, tree) in &on_dead {
            let changes = git::tree_changes(dir, parent, tree, patterns).map_err(read)?;
            found.extend(changes.iter().map(path_of).cloned());
        }
        found.retain(|path| touched.dead.contains(path));
        Ok(found)
    };
    // All arguments in one question. Alone, an exclusion would match everything but what it names.
    let wanted = matching(top, &args.paths)?;
    for argument in &args.paths {
        let found = matching(top, std::slice::from_ref(argument))?;
        if let Some(refusal) = argument_refusal(argument, &touched) {
            asked.refusals.push(refusal);
        } else if found.is_empty() && !argument.starts_with(':') {
            asked.lines.push(format!("{argument} matches no dead path"));
        }
    }
    let project = match &args.keep {
        Some(keep) if !keep.patterns.is_empty() => matching(&keep.dir, &keep.patterns)?,
        _ => BTreeSet::new(),
    };
    let mut moves: BTreeMap<RepoPath, BTreeSet<RepoPath>> = BTreeMap::new();
    for (parent, tree) in &on_dead {
        for (from, to) in git::renames(top, parent, tree, true).map_err(read)? {
            moves.entry(from).or_default().insert(to);
        }
    }
    let (gone, kept) = select(wanted, &args.paths, &project, &moves, &touched.alive);
    let sizes = largest(top, &range, &gone)?;
    for path in &gone {
        // Enough to tell a stray file from work that somebody wrote and replaced.
        let first = commits
            .iter()
            .zip(&changes)
            .find(|(_, changes)| changes.iter().any(|c| path_of(c) == path))
            .map(|((id, object, _), _)| {
                format!("added by {id} {}", rewrite::first_line(object.message()))
            })
            .unwrap_or_default();
        let size = sizes
            .get(path)
            .map(|size| format!("{size} bytes, "))
            .unwrap_or_default();
        asked
            .lines
            .push(format!("remove {}, {size}{first}", shown(path)));
    }
    for (path, why) in &kept {
        let why = match why {
            Kept::Project => "our methods or `[history] keep` ask for it".to_string(),
            Kept::MovedTo(to) => format!("it became {}", shown(to)),
        };
        asked.lines.push(format!("keep {}: {why}", shown(path)));
    }
    if !kept.is_empty() {
        let hint = "to remove a file that is kept, name its exact path";
        asked.lines.push(hint.to_string());
    }
    if gone.is_empty() && asked.refusals.is_empty() {
        for line in &asked.lines {
            outln!("{line}");
        }
        outln!("{base_line}");
        outln!("range: {}..{}", range.merge_base, range.head);
        outln!("nothing to prune");
        return Ok(ExitCode::SUCCESS);
    }

    // The files to remove that the commit at hand holds, and the tree written for the one before.
    let mut present: BTreeSet<&RepoPath> = BTreeSet::new();
    let mut before = commits.first().map(|(_, _, parent)| parent.clone());
    let mut dropped = Vec::new();
    for ((id, object, parent), changes) in commits.iter().zip(&changes) {
        let mut paths = BTreeSet::new();
        for change in changes {
            match (gone.get(path_of(change)), change) {
                (None, _) => {
                    paths.insert(path_of(change).clone());
                }
                (Some(path), TreeChange::Put { .. }) => {
                    present.insert(path);
                }
                (Some(path), TreeChange::Remove { .. }) => {
                    present.remove(path);
                }
            }
        }
        let removals: Vec<TreeChange> = present
            .iter()
            .map(|path| TreeChange::Remove {
                path: (*path).clone(),
            })
            .collect();
        let tree = if removals.is_empty() {
            object.tree()
        } else {
            git::write_tree(top, Some(&object.tree()), &removals)
                .map_err(|e| format!("cannot write the files of commit {id}: {e}"))?
        };
        let same = tree == object.tree() && before.as_ref() == Some(parent);
        // A commit that changed nothing from the start is not ours to drop.
        let emptied = paths.is_empty() && !changes.is_empty();
        before = Some(tree.clone());
        if same {
            continue;
        }
        let pieces = if emptied {
            asked.lines.push(format!(
                "drop {id} {}",
                rewrite::first_line(object.message())
            ));
            dropped.push(object.message());
            Vec::new()
        } else {
            vec![Piece {
                tree,
                message: object.message().to_vec(),
                paths,
            }]
        };
        asked.places.insert((*id).clone(), pieces);
    }
    asked.lines.insert(
        0,
        format!(
            "plan: remove {} dead path(s), drop {} commit(s) that did nothing else",
            gone.len(),
            dropped.len()
        ),
    );
    let replaced: Vec<(&[u8], &[u8])> = dropped.iter().map(|m| (*m, &b""[..])).collect();
    let remaining: Vec<(&ObjectId, &[u8])> = old
        .iter()
        .filter(|(id, _)| asked.places.get(id).is_none_or(|p| !p.is_empty()))
        .map(|(id, object)| (id, object.message()))
        .collect();
    asked
        .lines
        .extend(mentions::lines(top, &range.head, &replaced, &remaining)?);
    same_files::run(top, &range, &base_line, &old, &asked, args.apply, |_| {
        Vec::new()
    })
}
