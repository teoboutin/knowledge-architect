//! Judges the commits of a range for `commits`: their messages, and the files of the newest one.
//!
//! A message is parsed as a Markdown document and judged against the tree of its own commit, that of
//! its parent and the newest one, which the child module `tree` assembles from Git. Its references, the way it writes them and whatever
//! an extension checks in messages are judged. The rules about the shape of records are not. See
//! `design@check@a-commit-message-is-a-document`.

pub(crate) mod finding;
mod tree;

use finding::{CommitsFinding, Unloadable};
pub(super) use tree::{check_staged, generated_list, index_staged, staged_generated};
use tree::{commit_tree, Assembly, Depth};
pub use tree::{generated_files_of_commit, NotGenerated};

use super::outcome::{CommitCause, CommitVerdict, CommitsOutcome, ShasUnchecked};
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use crate::check;
use crate::extension::{Extension, Purpose};
use crate::git::{ObjectId, Source};
use crate::model::table::Entities;
use crate::model::{slashed, CommitId, Found, Region, Source as FindingSource};
use crate::{Finding, Manifest, Model, ReferencesFinding};

/// The name a message is parsed under. Its suffix selects the Markdown grammar. No reader sees it,
/// since [`relabelled`] replaces it.
fn message_rel() -> PathBuf {
    PathBuf::from("commit-message.md")
}

/// One tree that a message can be judged against, with what it defines.
type Record = (Assembly, Entities);

/// The findings on one message, judged against the tree of its commit, `own`.
///
/// We report a reference that resolves neither there nor in one of `parent` and `last`, the newest
/// commit judged. A badly written one is reported when its own tree or the parent's holds what it
/// names. See `design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`. The extensions judge with what
/// they prepared over `extended` alone.
fn judge_message(
    text: &str,
    own: &Record,
    parent: Option<&Record>,
    last: Option<&Record>,
    extended: &Record,
    message_ignored: &HashSet<String>,
) -> Vec<Finding> {
    use check::references::{judge_ids, judge_part, IdTable, Part};
    let model = Model::from_documents(vec![(message_rel(), text.to_string())]);
    let doc = &model.documents()[0];
    // A message is no file of the tree. A glob of `[walk.citation-free]` such as `**` would match
    // the name it is parsed under.
    let no_glob = crate::model::declared::CitationFree::default();
    let judged = |(tree, entities): &Record, part: Part| {
        // Each tree has asked Git only about the paths in its own documents. Without these answers,
        // an ignored path that only the message names would be reported as missing.
        let ignored: HashSet<String> = tree.ignored.union(message_ignored).cloned().collect();
        let mut inputs = tree.inputs();
        inputs.ignored = &ignored;
        judge_part(
            model.documents(),
            entities,
            &tree.anchors(),
            &inputs,
            &no_glob,
            part,
        )
        .0
    };

    let mut out = Vec::new();
    for (_, prepared) in &extended.0.prepared {
        out.extend(prepared.check_message(doc));
    }

    let mut references = judged(own, Part::References);
    for other in [parent, last].into_iter().flatten() {
        if references.is_empty() {
            break;
        }
        // Two trees can refuse one reference for different reasons. Comparing whole findings would
        // then pass a reference that resolves in neither.
        let theirs = judged(other, Part::References);
        let refused: HashSet<Site<'_>> = theirs.iter().map(site).collect();
        references.retain(|f| refused.contains(&site(f)));
    }
    out.extend(references);

    let mut lints = judged(own, Part::Lints);
    if let Some(parent) = parent {
        // A lint that both trees raise comes as often from each, so we drop the parent's copies.
        // Do not merge the two lists into one set. A lint that only the parent raises has to
        // appear as often as the text repeats it. Searching `lints` for each one would take
        // quadratic time on a long message.
        let own_lints: HashSet<Finding> = lints.iter().cloned().collect();
        let theirs = judged(parent, Part::Lints);
        lints.extend(theirs.into_iter().filter(|f| !own_lints.contains(f)));
    }
    out.extend(lints);
    // Both trees at once, so an id that they define under different kinds or anchors gets one
    // finding listing every candidate.
    let trees: Vec<&Record> = std::iter::once(own).chain(parent).collect();
    let anchors: Vec<_> = trees.iter().map(|(tree, _)| tree.anchors()).collect();
    let tables: Vec<IdTable<'_>> = trees
        .iter()
        .zip(&anchors)
        .map(|((_, entities), anchors)| IdTable::new(entities, anchors))
        .collect();
    out.extend(judge_ids(model.documents(), &tables));
    out.sort_by_key(Finding::line);
    out
}

/// Git's ignore answers for the paths in a message, which the trees' own batches do not cover. Git
/// answers from the rules of the working tree.
fn message_ignored(root: &Path, text: &str, trees: &[&Record]) -> Result<HashSet<String>, String> {
    let model = Model::from_documents(vec![(message_rel(), text.to_string())]);
    let mut queries: Vec<_> = trees
        .iter()
        .flat_map(|(tree, _)| crate::model::resolve::ignore_queries(&model, &tree.anchors()))
        .collect();
    queries.sort();
    queries.dedup();
    crate::git::ignored_by_exact_case(root, &queries).map_err(|e| e.to_string())
}

/// Where a finding stands and what it names. Two trees that refuse one reference for different
/// reasons give the same site.
#[derive(PartialEq, Eq, Hash)]
enum Site<'a> {
    /// A reference variant: its line and its span.
    Span(Option<u32>, &'a str),
    /// Any other finding, whole.
    Whole(&'a Finding),
}

fn site(finding: &Finding) -> Site<'_> {
    match finding {
        Finding::References(found) => Site::Span(finding.line(), found.kind.site_span()),
        _ => Site::Whole(finding),
    }
}

/// The findings moved from the parsed document to the message of the commit `sha`, each at the line
/// it had.
fn relabelled(findings: Vec<Finding>, sha: &ObjectId) -> Vec<Finding> {
    findings
        .into_iter()
        .map(|mut f| {
            if let Some(source) = f.source_mut() {
                let region = match source {
                    FindingSource::File { region, .. } | FindingSource::Message { region, .. } => {
                        *region
                    }
                };
                *source = FindingSource::Message {
                    commit: Some(CommitId(sha.to_string())),
                    region,
                };
            } else if let Finding::Custom(custom) = &mut f {
                // An extension's finding without a place is about the whole message, and still
                // names its commit.
                custom.source = Some(FindingSource::Message {
                    commit: Some(CommitId(sha.to_string())),
                    region: None,
                });
            }
            f
        })
        .collect()
}

/// The label of a run without a range. We do not print `HEAD`, which Git reads as a range holding
/// every ancestor.
const HEAD_ALONE: &str = "HEAD alone";

/// Judges the message of every commit in `range` and the files of the newest one, or both of HEAD
/// when there is no range, per `design@check@one-command-judges-messages-after-the-commit`.
///
/// The files of an earlier commit serve to resolve the citations of its message and have no
/// findings of their own, per `design@check@only-the-newest-files-are-judged`.
///
/// A message that names a commit which no branch or tag holds any more has a finding too, if this
/// clone happens to know that commit. A pass says nothing about it, see
/// `design@check@lost-commits-in-messages`.
///
/// We also search every message and the newest files for identifiers of the branch's commits. Those
/// are the commits that `base` does not have, however short `range` is. When `base` is `None`, the
/// one that the newest commit's manifest declares counts. If there is none, or this clone cannot
/// tell the branch from it, the search is left out and the outcome says why. See
/// `design@check@branch-shas-are-refused`.
///
/// `checker` holds the directories of the checker's own sources, whose strings are read as data.
/// The run configures `extensions` for each tree it reads and leaves them set for the last one.
///
/// # Errors
///
/// The run could not judge everything it was asked to:
/// - `range` has no start, does not resolve or reaches the end of a shallow clone;
/// - `range` has several ends, as `main...HEAD` can, so that no commit is the newest of all;
/// - there is no range and HEAD names no commit;
/// - Git cannot say what HEAD or the first parent of a commit is, or cannot read a message;
/// - Git cannot read the tree of an earlier commit or of a parent;
/// - Git cannot say which paths of a message or of a parent are ignored;
/// - the argument `base` names no commit, or shares no merge base with the newest commit, as in a
///   clone that is too shallow;
/// - Git cannot list the branch, or cannot say what holds a commit that a message names.
///
/// If the newest tree does not load, that is a finding and no error.
pub fn commits(
    manifest: &Manifest,
    range: Option<&str>,
    base: Option<&str>,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<CommitsOutcome, String> {
    let root = manifest.root();
    let context = crate::model::RenderContext {
        command: manifest.command().to_string(),
        judged: crate::model::Judged::Commit,
    };
    // An empty variable in a script gives `..HEAD`. Git reads it as an empty range, and the run
    // would pass without judging a commit.
    if let Some(range) = range.filter(|r| r.starts_with("..") || r.starts_with('^')) {
        return Err(format!(
            "`{range}` names no commit to start from\n       give both ends, such as main..HEAD"
        ));
    }
    let shas = match range {
        Some(range) => crate::git::rev_list(root, range).map_err(|e| {
            format!(
                "{range} does not resolve to a range of commits: {e}\n       fetch each revision \
                 the range names, or correct the name git's reason gives"
            )
        })?,
        None => vec![crate::git::rev_parse(root, "HEAD")
            .map_err(|e| e.to_string())?
            .ok_or_else(|| {
                "HEAD names no commit: `commits` with no range judges HEAD, and git resolves it to \
                 none, as in a repository that holds no commit yet\n       commit first, or name a \
                 range"
                    .to_string()
            })?],
    };
    if let Some(range) = range {
        if crate::git::is_cut_short(root, range).map_err(|e| e.to_string())? {
            return Err(format!(
                "this clone is shallow, and {range} reaches its end: commits beyond may be missing \
                 and would not be judged\n       run `git fetch --unshallow`, or clone with the whole \
                 history"
            ));
        }
    }
    if let (Some(range), Some(newest)) = (range, shas.last()) {
        if crate::git::has_other_tips(root, range, newest).map_err(|e| e.to_string())? {
            return Err(format!(
                "{range} ends at several commits, and `commits` judges the files of the newest \
                 alone\n       give a range with one end, such as main..HEAD with two dots"
            ));
        }
    }
    let range = range.unwrap_or(HEAD_ALONE);
    let Some(tip) = shas.last().cloned() else {
        return Ok(CommitsOutcome {
            range: range.to_string(),
            commits: Vec::new(),
            findings: Vec::new(),
            shas_unchecked: None,
            context,
        });
    };
    // The checker's own directories, so that the strings in its tests are read as data. An older
    // commit may hold them elsewhere, see `design@check@checker-directories-are-compiled-in`.
    let checker_rel: Vec<PathBuf> = checker
        .iter()
        .filter_map(|c| c.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    let checker_rel: Vec<&Path> = checker_rel.iter().map(PathBuf::as_path).collect();

    let mut findings: Vec<Finding> = Vec::new();
    let mut tip_causes = Vec::new();
    let last = match commit_tree(
        root,
        Source::Commit(&tip),
        &checker_rel,
        extensions,
        Depth::Judged,
        Purpose::Commit,
    ) {
        Ok(tree) => {
            let trouble = tree.trouble.len();
            findings.extend(tree.trouble.iter().cloned().map(|mut f| {
                // The path is already spelled as we print it, so only the commit is added. A
                // finding without a source stays without it. It can only be about this commit.
                if let Some(source) = f.source_mut() {
                    source.set_commit(CommitId(tip.to_string()));
                }
                f
            }));
            if let Some(phase) = tree.stopped {
                tip_causes.push(CommitCause::Stopped {
                    phase,
                    findings: trouble,
                });
            } else if trouble > 0 {
                tip_causes.push(CommitCause::TreeFails { findings: trouble });
            }
            let entities = Entities::build(&tree.model, &tree.anchors());
            Some((tree, entities))
        }
        Err(cause) => {
            // The cause brings its own repair.
            tip_causes.push(CommitCause::DoesNotLoad(cause.clone()));
            findings.push(of_message(&tip, CommitsFinding::TreeDoesNotLoad { cause }).into());
            None
        }
    };
    // When phase 1 stopped, no document was read, and a base that was refused reads as absent. The
    // run fails then, so nobody needs to hear that the search was left out.
    let (branch, shas_unchecked) = match &last {
        Some((tree, _)) if tree.stopped != Some(check::Phase::Resolution) => {
            match branch_of(root, base, &tree.manifest, &tip)? {
                Ok(branch) => (Some(branch), None),
                Err(why) => (None, Some(why)),
            }
        }
        _ => (None, None),
    };
    // A record that was not read in full could make a right citation look broken.
    let complete = last.as_ref().filter(|(tree, _)| tree.stopped.is_none());

    let mut summary: Vec<(String, CommitVerdict)> = Vec::new();
    let mut previous: Option<(ObjectId, Earlier)> = None;
    for sha in &shas {
        let short = sha.as_str()[..7].to_string();
        let newest = *sha == tip;
        let mut causes = if newest {
            std::mem::take(&mut tip_causes)
        } else {
            Vec::new()
        };
        if !newest
            && last
                .as_ref()
                .is_some_and(|(tree, _)| tree.manifest.handbook())
        {
            let private = private_files(root, sha)?;
            if !private.is_empty() {
                causes.push(CommitCause::TreeFails {
                    findings: private.len(),
                });
            }
            findings.extend(private);
        }
        // Read as the commit holds it. Git has finished cleaning it, so a line that starts with `#`
        // is part of what readers see.
        let message = crate::git::commit_message(root, sha).map_err(|e| e.to_string())?;
        if let Some(last) = complete {
            let own = if newest {
                None
            } else {
                Some(earlier(root, sha, &checker_rel, extensions, Depth::Gated)?)
            };
            let first_parent =
                crate::git::rev_parse(root, &format!("{sha}^")).map_err(|e| e.to_string())?;
            let parent = match (previous.take(), first_parent) {
                (Some((seen, tree)), Some(parent)) if seen == parent => Some((parent, tree)),
                (_, Some(parent)) => {
                    let tree = earlier(root, &parent, &checker_rel, extensions, Depth::References)?;
                    Some((parent, tree))
                }
                (_, None) => None,
            };
            let parent_read = parent.as_ref().and_then(|(_, t)| t.record.as_ref());
            // An earlier commit can predate an upgrade of the checker. The newest files then stand
            // in for its own.
            let own_read = own.as_ref().and_then(|t| t.record.as_ref()).unwrap_or(last);
            // They also stand in for the extensions, which refuse a tree that was read in part.
            let extended = own
                .as_ref()
                .filter(|t| t.unprepared.is_none())
                .and_then(|t| t.record.as_ref())
                .unwrap_or(last);
            let trees: Vec<&Record> = [Some(own_read), parent_read, Some(last)]
                .into_iter()
                .flatten()
                .collect();
            let ignored = message_ignored(root, &message, &trees)?;
            let found = judge_message(
                &message,
                own_read,
                parent_read,
                (!newest).then_some(last),
                extended,
                &ignored,
            );
            if !found.is_empty() {
                causes.push(CommitCause::MessageFindings {
                    findings: found.len(),
                });
            }
            // Such a finding tells the author to change the message. It may be right, and nothing
            // else would say so.
            let unresolved = found.iter().any(|f| {
                matches!(f, Finding::References(r)
                    if matches!(r.kind, ReferencesFinding::Unresolved { .. }))
            });
            let by_extension = found.iter().any(|f| matches!(f, Finding::Custom(_)));
            let of_own = own.as_ref().and_then(|t| {
                let citation = t.incomplete.as_ref().filter(|_| unresolved);
                citation.or(t.unprepared.as_ref().filter(|_| by_extension))
            });
            let of_parent = parent
                .as_ref()
                .and_then(|(p, t)| Some((p, t.incomplete.as_ref().filter(|_| unresolved)?)));
            let unread = of_own.map(|reason| (sha, reason));
            causes.extend(unread.into_iter().chain(of_parent).map(|(commit, reason)| {
                CommitCause::TreeUnread {
                    commit: CommitId(commit.to_string()),
                    reason: reason.clone(),
                }
            }));
            findings.extend(relabelled(found, sha));
            previous = own.map(|tree| (sha.clone(), tree));
        }
        if let Some(branch) = &branch {
            let files = last.as_ref().filter(|_| newest).map(|(tree, _)| tree);
            let cited = branch_sha_findings(sha, &message, files, branch);
            if !cited.is_empty() {
                causes.push(CommitCause::CitesShas {
                    citations: cited.len(),
                });
            }
            findings.extend(cited);
        }
        let lost = lost_commit_findings(root, sha, &message, &tip, branch.as_ref())
            .map_err(|e| format!("git could not say what holds a commit that {sha} names: {e}"))?;
        if !lost.is_empty() {
            causes.push(CommitCause::CitesLostCommits {
                citations: lost.len(),
            });
        }
        findings.extend(lost);
        let unjudged = complete.is_none() && !newest;
        let verdict = if unjudged && causes.is_empty() {
            CommitVerdict::NotJudged
        } else {
            if unjudged {
                causes.push(CommitCause::MessageNotJudged);
            }
            CommitVerdict::of(causes)
        };
        summary.push((short, verdict));
    }

    let checks: Vec<&[&'static str]> = extensions.iter().map(|e| e.checks()).collect();
    sort_for_the_range(&mut findings, &shas, &checks);

    Ok(CommitsOutcome {
        range: range.to_string(),
        commits: summary,
        findings,
        shas_unchecked,
        context,
    })
}

/// The files of one machine that the commit `sha` holds. Removing them later does not help, since
/// every clone receives them with the history. See `design@check@files-of-one-machine-stay-out-of-commits`.
fn private_files(root: &Path, sha: &ObjectId) -> Result<Vec<Finding>, String> {
    let listed = crate::git::snapshot_entries(root, Source::Commit(sha))
        .map_err(|e| format!("git could not list the files of {sha}: {e}"))?;
    let files: Vec<PathBuf> = listed.iter().map(|e| e.entry().rel).collect();
    let present: BTreeSet<&Path> = files.iter().flat_map(|f| f.ancestors()).collect();
    let mut found = check::agents::private_paths(present.into_iter());
    for finding in &mut found {
        if let Some(source) = finding.source_mut() {
            source.set_commit(CommitId(sha.to_string()));
        }
    }
    Ok(found)
}

/// What the tree of an earlier commit or of a parent can serve for. It is judged for nothing itself.
///
/// A commit from before the project had a manifest has no record and no reason, since it holds no
/// entry.
struct Earlier {
    /// To resolve citations in. A tree that stopped in phase 2 or 3 still serves, since it can only
    /// make more citations resolve. `None` if no document could be read.
    record: Option<Record>,
    /// Why the record lacks entries that the commit may hold, if it does.
    incomplete: Option<String>,
    /// Why the extensions cannot judge a message against it, if they cannot.
    unprepared: Option<String>,
}

/// Reads such a tree.
///
/// At [`Depth::Gated`] its extensions are prepared too, so that they can judge its message.
///
/// # Errors
///
/// Git cannot read the tree.
fn earlier(
    root: &Path,
    sha: &ObjectId,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
    depth: Depth,
) -> Result<Earlier, String> {
    let nothing = |reason: Option<String>| Earlier {
        record: None,
        incomplete: reason.clone(),
        unprepared: reason,
    };
    let source = Source::Commit(sha);
    let mut tree = match commit_tree(root, source, checker, extensions, depth, Purpose::Commit) {
        Err(cause @ Unloadable::Git { .. }) => {
            let lead = format!("commit {} cannot be read", &sha.as_str()[..7]);
            return Err(cause.refusal(&lead, check::Judged::Commit));
        }
        Err(Unloadable::ManifestAbsent) => return Ok(nothing(None)),
        Err(cause) => return Ok(nothing(Some(cause.why()))),
        Ok(tree) => tree,
    };
    let (incomplete, unprepared) = match tree.stopped {
        Some(phase) => {
            let context = crate::model::RenderContext {
                command: String::new(),
                judged: crate::model::Judged::Commit,
            };
            let reason = tree.trouble.first().map_or_else(
                || format!("it stops at phase {}", phase.number()),
                |f| f.texts(&context).0,
            );
            if phase == check::Phase::Resolution {
                return Ok(nothing(Some(reason)));
            }
            (Some(reason.clone()), Some(reason))
        }
        None if depth == Depth::Gated => {
            let refused = tree.prepare(extensions, Purpose::Commit).err();
            (None, refused.map(|cause| cause.why()))
        }
        None => (None, None),
    };
    let entities = Entities::build(&tree.model, &tree.anchors());
    Ok(Earlier {
        record: Some((tree, entities)),
        incomplete,
        unprepared,
    })
}

/// The rank of a finding's family. Keep it in the order in which `check::run` collects the
/// families, with the findings of `commits` after them.
///
/// Extensions come last, in the order of `checks`, by the check that raised the finding.
fn family_rank(finding: &Finding, checks: &[&[&'static str]]) -> (usize, usize) {
    use crate::model::ModelFinding;
    let built_in = match finding {
        Finding::Model(ModelFinding::Manifest(_) | ModelFinding::Custom(_)) => 0,
        Finding::Model(ModelFinding::Tree(_)) => 1,
        Finding::Model(ModelFinding::Entities(_)) => 2,
        Finding::Agents(_) => 3,
        Finding::Generated(_) => 4,
        Finding::Registers(_) => 5,
        Finding::Lists(_) => 6,
        Finding::References(_) => 7,
        Finding::Changelog(_) => 8,
        Finding::Versions(_) => 9,
        Finding::Commits(_) => 10,
        Finding::Custom(custom) => {
            let position = checks
                .iter()
                .position(|names| names.contains(&custom.check));
            return (1, position.unwrap_or(checks.len()));
        }
    };
    (0, built_in)
}

/// Orders the findings of a range by family, then those without a source first, then by commit from
/// oldest to newest, and in a commit the message before the files, by path and then by line.
/// Findings that compare equal keep the order in which they were found. See
/// `design@check@findings-ordered-where-collected`.
fn sort_for_the_range(findings: &mut [Finding], shas: &[ObjectId], checks: &[&[&'static str]]) {
    let commit_of = |source: &FindingSource| {
        let commit = match source {
            FindingSource::File { commit, .. } | FindingSource::Message { commit, .. } => commit,
        };
        commit
            .as_ref()
            .and_then(|c| shas.iter().position(|sha| sha.as_str() == c.0))
            .unwrap_or(shas.len())
    };
    findings.sort_by_cached_key(|f| {
        let place = f.source().map(|source| match source {
            FindingSource::Message { region, .. } => {
                (commit_of(source), None, region.map(|r| r.start))
            }
            FindingSource::File { path, region, .. } => (
                commit_of(source),
                Some(path.clone()),
                region.map(|r| r.start),
            ),
        });
        (family_rank(f, checks), place)
    });
}

/// The words in `text` that could name a commit, each with its line counted from one: whole words of
/// 7 to 64 lowercase hexadecimal digits, where a word also takes letters and underscores.
fn hex_words(text: &str) -> Vec<(u32, &str)> {
    fn is_word(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b == b'_'
    }
    let mut out = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let bytes = line.as_bytes();
        let mut start = 0;
        while start < bytes.len() {
            if !is_word(bytes[start]) {
                start += 1;
                continue;
            }
            // A word holds ASCII bytes alone, so the slice starts and ends between two characters.
            let mut end = start;
            while end < bytes.len() && is_word(bytes[end]) {
                end += 1;
            }
            let word = &line[start..end];
            let hex = word.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
            // A repository that uses SHA-256 has identifiers of 64 digits.
            if hex && (7..=64).contains(&word.len()) {
                out.push((i as u32 + 1, word));
            }
            start = end;
        }
    }
    out
}

/// The citations in `text` of the commits `shas`, each with its line counted from one, the word as
/// written and the full identifier it begins.
///
/// Pass the commits of the branch alone, since a rebase leaves the others valid. See
/// `design@check@branch-shas-are-refused`.
fn branch_sha_citations<'a>(text: &str, shas: &'a [ObjectId]) -> Vec<(u32, String, &'a str)> {
    hex_words(text)
        .into_iter()
        .filter_map(|(line, word)| {
            let sha = shas.iter().find(|s| s.as_str().starts_with(word))?;
            Some((line, word.to_string(), sha.as_str()))
        })
        .collect()
}

/// The citations in the message of the commit `sha` of commits that neither `tip` nor a branch or a
/// tag holds. Those of `branch` have a finding of their own.
///
/// This helps only on the machine where the commit was replaced. A word that names nothing here is
/// passed over, since it can belong to another project. In a shallow clone nothing is searched: a commit of
/// the main branch can lie before the point where the clone was cut. See
/// `design@check@lost-commits-in-messages`.
fn lost_commit_findings(
    root: &Path,
    sha: &ObjectId,
    message: &str,
    tip: &ObjectId,
    branch: Option<&Branch>,
) -> std::io::Result<Vec<Finding>> {
    let mut words = hex_words(message);
    words.retain(|(_, word)| {
        !branch.is_some_and(|b| b.shas.iter().any(|s| s.as_str().starts_with(word)))
    });
    if words.is_empty() || crate::git::is_shallow(root)? {
        return Ok(Vec::new());
    }
    let asked: Vec<&str> = words.iter().map(|(_, word)| *word).collect();
    let named = crate::git::commits_beginning_with(root, &asked)?;
    let mut out = Vec::new();
    for ((line, word), commit) in words.into_iter().zip(named) {
        let Some(commit) = commit else { continue };
        // Nearly every citation is of an ancestor, which is the cheaper question.
        if crate::git::descends_from(root, tip, &commit)?
            || crate::git::on_a_branch_or_tag(root, &commit)?
        {
            continue;
        }
        let mut found = of_message(
            sha,
            CommitsFinding::LostCommitCited {
                word: word.to_string(),
                commit: CommitId(commit.to_string()),
            },
        );
        if let Some(FindingSource::Message { region, .. }) = &mut found.source {
            *region = Some(Region::line(line));
        }
        out.push(found.into());
    }
    Ok(out)
}

/// The citations of the branch's commits in the message of the commit `sha` and, where they are
/// judged, in the documents of its tree, each at its line.
fn branch_sha_findings(
    sha: &ObjectId,
    message: &str,
    tree: Option<&Assembly>,
    branch: &Branch,
) -> Vec<Finding> {
    let shas = &branch.shas;
    let kind = |(_, word, cited): &(u32, String, &str)| CommitsFinding::BranchShaCited {
        word: word.clone(),
        commit: CommitId(cited.to_string()),
        base: branch.base.clone(),
    };
    let mut out: Vec<Finding> = branch_sha_citations(message, shas)
        .iter()
        .map(|c| {
            let mut found = of_message(sha, kind(c));
            if let Some(FindingSource::Message { region, .. }) = &mut found.source {
                *region = Some(Region::line(c.0));
            }
            found.into()
        })
        .collect();
    for doc in tree.iter().flat_map(|t| t.model.documents()) {
        out.extend(branch_sha_citations(&doc.text, shas).iter().map(|c| {
            Found {
                kind: kind(c),
                source: Some(FindingSource::File {
                    commit: Some(CommitId(sha.to_string())),
                    path: PathBuf::from(slashed(&doc.rel)),
                    region: Some(Region::line(c.0)),
                }),
                fix: None,
            }
            .into()
        }));
    }
    out
}

/// The commits of a branch whose SHAs `commits` refuses, and the base they were read against.
struct Branch {
    /// The base as the caller or the manifest names it.
    base: String,
    /// The commits of `<base>..<tip>`.
    shas: Vec<ObjectId>,
}

/// The commits of `tip` that its base does not have, or why this clone cannot tell which they are.
/// The base is `given` or, without one, the `[project] base` of `manifest`.
///
/// An empty list would approve every citation, so a base that does not lead to the branch never gives
/// one. Whoever passes a base by hand asks for this search, so it is an error there. The declared one
/// can be out of reach for a reason that has nothing to do with the commit, such as a CI checkout of
/// depth 1. See `design@check@branch-shas-are-refused`.
///
/// # Errors
///
/// `given` names no commit, has no merge base with `tip` or lies beyond the end of a shallow clone,
/// or Git fails.
fn branch_of(
    root: &Path,
    given: Option<&str>,
    manifest: &Manifest,
    tip: &ObjectId,
) -> Result<Result<Branch, ShasUnchecked>, String> {
    let (base, commit) = match (given, manifest.base()) {
        (Some(base), _) => {
            let resolved = crate::git::resolve_revision(root, base).map_err(|e| {
                format!(
                    "`{base}`, the base of the branch whose SHAs `commits` refuses, names no \
                     commit: {e}\n       fetch it, or correct `--base`"
                )
            })?;
            (base, resolved.commit)
        }
        (None, Some(base)) => {
            let commit = crate::git::rev_parse(root, &format!("{base}^{{commit}}"))
                .map_err(|e| format!("git could not look up `{base}`, [project] base: {e}"))?;
            match commit {
                Some(commit) => (base, commit),
                None => {
                    let base = base.to_string();
                    return Ok(Err(ShasUnchecked::BaseNotFound { base }));
                }
            }
        }
        (None, None) => return Ok(Err(ShasUnchecked::NoBase)),
    };
    // A merge base alone does not show that the list is whole. The clone can have cut the commits
    // before a merge of the base into the branch.
    let base = base.to_string();
    if crate::git::is_cut_short(root, &format!("{commit}..{tip}")).map_err(|e| e.to_string())? {
        return match given {
            Some(_) => Err(format!(
                "this clone is shallow, and may not hold the whole branch since `{base}`, whose \
                 SHAs `commits` refuses\n       run `git fetch --unshallow`, or clone with the \
                 whole history"
            )),
            None => Ok(Err(ShasUnchecked::CutShort { base })),
        };
    }
    let listed = crate::git::branch_commits(root, &commit, tip)
        .map_err(|e| format!("git could not list the branch of {tip} over `{base}`: {e}"))?;
    match listed {
        Some(shas) => Ok(Ok(Branch { base, shas })),
        None if given.is_some() => Err(format!(
            "`{base}` and the range's tip, {}, have no merge base, so `commits` cannot tell the \
             branch whose SHAs it refuses\n       correct `--base`",
            &tip.as_str()[..7]
        )),
        None => Ok(Err(ShasUnchecked::Unrelated { base })),
    }
}

/// A finding of the message of the commit `sha` as a whole.
fn of_message(sha: &ObjectId, kind: CommitsFinding) -> Found<CommitsFinding> {
    Found {
        kind,
        source: Some(FindingSource::Message {
            commit: Some(CommitId(sha.to_string())),
            region: None,
        }),
        fix: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(hex: &str) -> ObjectId {
        ObjectId::from_hex(hex).expect("an id")
    }

    // The checker reads no string of its own source, so the fixtures spell their citations plainly,
    // per `design@check@checker-source-literals-are-data`.

    /// Someone following one repair finds its findings together, in the order of the commits. The
    /// list starts in a wrong order for each key but the line, which no finding here has.
    #[test]
    fn a_range_s_findings_are_ordered_by_family_then_commit_then_message_before_files() {
        let shas = [id(&"a".repeat(40)), id(&"b".repeat(40))];
        let file = |sha: &ObjectId, path: &str| {
            Some(FindingSource::File {
                commit: Some(CommitId(sha.to_string())),
                path: PathBuf::from(path),
                region: None,
            })
        };
        let message = |sha: &ObjectId| {
            Some(FindingSource::Message {
                commit: Some(CommitId(sha.to_string())),
                region: None,
            })
        };
        let custom = |check: &'static str, what: &str, source| {
            Finding::Custom(crate::model::Custom::new(
                check, "kind", source, what, "repair",
            ))
        };
        let cited = Finding::Commits(of_message(
            &shas[1],
            CommitsFinding::BranchShaCited {
                word: "bbbbbbb".to_string(),
                commit: CommitId(shas[1].to_string()),
                base: "base".to_string(),
            },
        ));
        let mut findings = vec![
            custom("second", "second's", file(&shas[0], "a.md")),
            custom("first", "b's z.md", file(&shas[1], "z.md")),
            custom("first", "b's message", message(&shas[1])),
            custom("first", "a's z.md", file(&shas[0], "z.md")),
            custom("first", "a's b.md", file(&shas[0], "b.md")),
            custom("first", "no place", None),
            custom("first", "a's message", message(&shas[0])),
            cited,
        ];
        let checks: Vec<&[&'static str]> = vec![&["first"], &["second"]];
        sort_for_the_range(&mut findings, &shas, &checks);
        let order: Vec<String> = findings
            .iter()
            .map(|f| match f {
                Finding::Custom(c) => c.what.clone(),
                _ => "cited".to_string(),
            })
            .collect();
        assert_eq!(
            order,
            [
                "cited",
                "no place",
                "a's message",
                "a's b.md",
                "a's z.md",
                "b's message",
                "b's z.md",
                "second's",
            ]
        );
    }

    /// The finding has to lead to the line of the message, and the name the message was parsed
    /// under must not show.
    #[test]
    fn relabelling_names_the_commit_and_keeps_the_line() {
        let kind = CommitsFinding::BranchShaCited {
            word: "0123456".to_string(),
            commit: CommitId("0123456789".to_string()),
            base: "main".to_string(),
        };
        let found = vec![Found::at(kind.clone(), "commit-message.md", 4).into()];
        let sha = id(&"abc1234def".repeat(4));
        let out = relabelled(found, &sha);
        assert_eq!(out[0].location(), "commit abc1234:4");
        assert_eq!(
            out,
            vec![Finding::Commits(Found {
                kind,
                source: Some(FindingSource::Message {
                    commit: Some(CommitId(sha.to_string())),
                    region: Some(Region::line(4)),
                }),
                fix: None,
            })]
        );
    }

    /// The odd inputs each expose a mistake: ignoring the start or the end of a word, accepting six
    /// digits, or taking any hexadecimal word for a citation.
    #[test]
    fn a_citation_is_a_bounded_hex_prefix_of_a_sha_of_the_range() {
        let shas = [
            id("0123456789abcdef0123456789abcdef01234567"),
            id("fedcba9876543210fedcba9876543210fedcba98"),
        ];
        let cited = |text: &str| -> Vec<(u32, String)> {
            branch_sha_citations(text, &shas)
                .into_iter()
                .map(|(l, w, _)| (l, w))
                .collect()
        };
        assert_eq!(cited("see 0123456 here"), vec![(1, "0123456".to_string())]);
        assert_eq!(
            cited("x\n(fedcba98765)."),
            vec![(2, "fedcba98765".to_string())]
        );
        assert_eq!(
            cited("0123456789abcdef0123456789abcdef01234567"),
            vec![(1, "0123456789abcdef0123456789abcdef01234567".to_string())]
        );
        assert_eq!(
            cited("`0123456`, é 0123456-x"),
            vec![(1, "0123456".to_string()), (1, "0123456".to_string())]
        );
        // Six digits, or a run inside a longer word, cite nothing.
        assert!(cited("012345 is short").is_empty());
        assert!(cited("x0123456 and 0123456y and 0123456_z").is_empty());
        // Upper case is not how git prints a SHA.
        assert!(cited("0123456ABC").is_empty());
        // These begin no identifier of the range. They could be the main branch's or another
        // project's.
        assert!(cited("d2f0ce4 and e98e296").is_empty());
        // A run that shares the first 7 digits and then differs is no prefix.
        assert!(cited("0123456ff").is_empty());
        // A SHA-256 SHA, 64 digits, is a citation of itself.
        let long = [id(&"ab".repeat(32))];
        assert_eq!(branch_sha_citations(&"ab".repeat(32), &long).len(), 1);
    }
}
