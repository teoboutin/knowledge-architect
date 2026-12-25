//! Judges the commits of a range for `commits`, both their trees and their messages.
//!
//! A message is parsed as a Markdown document and judged against the tree of its own commit, which
//! the child module `tree` assembles from Git. Its references, the way it writes them and whatever
//! an extension checks in messages are judged. The rules about the shape of records are not. See
//! `design@check@a-commit-message-is-a-document`.

pub(crate) mod finding;
mod tree;

use finding::{CommitsFinding, Unloadable};
pub(super) use tree::{check_staged, generated_list, index_staged, staged_generated};
use tree::{commit_tree, Assembly, Depth};
pub use tree::{generated_files_of_commit, NotGenerated};

use super::outcome::{CommitCause, CommitVerdict, CommitsOutcome};
use std::collections::{BTreeMap, BTreeSet, HashSet};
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

/// The findings on one message, judged against its commit's tree and, where there is one, its first
/// parent's.
///
/// We report a reference that neither tree resolves, and a badly written one when either tree holds
/// what it names. See `design@check@message-references-resolve-in-either-tree`. An extension sees
/// the commit's own tree alone.
fn judge_message(
    text: &str,
    primary: &Assembly,
    primary_entities: &Entities,
    parent: Option<(&Assembly, &Entities)>,
    message_ignored: &HashSet<String>,
) -> Vec<Finding> {
    use check::references::{judge_ids, judge_part, IdTable, Part};
    let model = Model::from_documents(vec![(message_rel(), text.to_string())]);
    let doc = &model.documents()[0];
    let mut out = Vec::new();

    for (_, prepared) in &primary.prepared {
        out.extend(prepared.check_message(doc));
    }

    let anchors = primary.anchors();
    // Each tree has asked Git only about the paths in its own documents. Without these answers, an
    // ignored path that only the message names would be reported as missing.
    let primary_ignored: HashSet<String> =
        primary.ignored.union(message_ignored).cloned().collect();
    let mut primary_inputs = primary.inputs();
    primary_inputs.ignored = &primary_ignored;
    // A message is no file of the tree. A glob of `[walk.citation-free]` such as `**` would match
    // the name it is parsed under.
    let no_glob = crate::model::declared::CitationFree::default();
    let (mine, _) = judge_part(
        model.documents(),
        primary_entities,
        &anchors,
        &primary_inputs,
        &no_glob,
        Part::References,
    );
    let (mut lints, _) = judge_part(
        model.documents(),
        primary_entities,
        &anchors,
        &primary_inputs,
        &no_glob,
        Part::Lints,
    );
    let references = match parent {
        None => mine,
        Some((other, other_entities)) => {
            let other_anchors = other.anchors();
            let other_ignored: HashSet<String> =
                other.ignored.union(message_ignored).cloned().collect();
            let mut other_inputs = other.inputs();
            other_inputs.ignored = &other_ignored;
            let (theirs, _) = judge_part(
                model.documents(),
                other_entities,
                &other_anchors,
                &other_inputs,
                &no_glob,
                Part::References,
            );
            let (their_lints, _) = judge_part(
                model.documents(),
                other_entities,
                &other_anchors,
                &other_inputs,
                &no_glob,
                Part::Lints,
            );
            // A lint that both trees raise comes as often from each, so we drop the parent's copies.
            // Do not merge the two lists into one set. A lint that only the parent raises has to
            // appear as often as the text repeats it. Searching `lints` for each one would take
            // quadratic time on a long message.
            let own_lints: HashSet<Finding> = lints.iter().cloned().collect();
            lints.extend(their_lints.into_iter().filter(|f| !own_lints.contains(f)));
            // The two trees can refuse one reference for different reasons. Comparing whole
            // findings would then pass a reference that resolves in neither.
            let refused: HashSet<Site<'_>> = theirs.iter().map(site).collect();
            mine.into_iter()
                .filter(|f| refused.contains(&site(f)))
                .collect()
        }
    };
    out.extend(references);
    out.extend(lints);
    // Both trees at once, so an id that they define under different kinds or anchors gets one
    // finding listing every candidate.
    let parent_anchors = parent.map(|(other, _)| other.anchors());
    let mut tables = vec![IdTable::new(primary_entities, &anchors)];
    if let (Some((_, other_entities)), Some(other_anchors)) = (parent, &parent_anchors) {
        tables.push(IdTable::new(other_entities, other_anchors));
    }
    out.extend(judge_ids(model.documents(), &tables));
    out.sort_by_key(Finding::line);
    out
}

/// Git's ignore answers for the paths in a message, which the trees' own batches do not cover. Git
/// answers from the rules of the working tree.
fn message_ignored(
    root: &Path,
    text: &str,
    primary: &Assembly,
    parent: Option<&Assembly>,
) -> Result<HashSet<String>, String> {
    let model = Model::from_documents(vec![(message_rel(), text.to_string())]);
    let mut queries = crate::model::resolve::ignore_queries(&model, &primary.anchors());
    if let Some(other) = parent {
        queries.extend(crate::model::resolve::ignore_queries(
            &model,
            &other.anchors(),
        ));
    }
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

/// Judges the tree and the message of every commit in `range`, or of HEAD alone when there is none,
/// per `design@check@one-command-judges-messages-after-the-commit`.
///
/// A commit that fails is a finding that names it, and the outcome then fails. The last commit gets
/// no exemption, per `design@check@every-commit-judged-by-the-tip-checker`.
///
/// Where a commit's manifest turns on `[commits] refuse-branch-shas`, we also search it for
/// identifiers of the branch's commits. Those are the commits of the newest commit judged
/// that `base` does not have, however short `range` is. When `base` is `None`, the one that the
/// commit's own manifest names counts. See `design@check@branch-shas-are-refused`.
///
/// `checker` holds the directories of the checker's own sources, whose strings are read as data.
/// The run configures `extensions` for each tree it reads and leaves them set for the last one.
///
/// # Errors
///
/// The run could not judge everything it was asked to:
/// - `range` has no start, does not resolve or reaches the end of a shallow clone;
/// - there is no range and HEAD names no commit;
/// - Git cannot say what HEAD or the first parent of a commit is, or cannot read a message;
/// - Git cannot list the tree of a parent, which may be a commit of the range that got a finding for
///   it just before;
/// - the option above is on, and the base names no commit, shares no merge base with the newest
///   commit, as in a clone that is too shallow, or Git cannot list the branch.
///
/// A commit whose tree does not load is by itself a finding and no error. So is a refusal of Git to
/// say which paths of a message are ignored.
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
    let range = range.unwrap_or(HEAD_ALONE);
    let Some(tip) = shas.last().cloned() else {
        return Ok(CommitsOutcome {
            range: range.to_string(),
            commits: Vec::new(),
            shared_generated: Vec::new(),
            findings: Vec::new(),
            context,
        });
    };
    // The checker's own directories, so that the strings in its tests are read as data. Earlier
    // commits may hold them elsewhere, see `issue@check@moved-checker-sources-in-history`.
    let checker_rel: Vec<PathBuf> = checker
        .iter()
        .filter_map(|c| c.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    let checker_rel: Vec<&Path> = checker_rel.iter().map(PathBuf::as_path).collect();
    // Reads nothing from Git yet, so a project that leaves the option off needs no base.
    let mut branches = Branches::over(tip);

    let mut summary: Vec<(String, CommitVerdict)> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();
    let mut previous: Option<(ObjectId, Assembly, Entities)> = None;
    // How many commits fail on each generated file.
    let mut generated: BTreeMap<PathBuf, usize> = BTreeMap::new();

    for sha in &shas {
        let short = &sha.as_str()[..7];
        let assembled = commit_tree(
            root,
            Source::Commit(sha),
            &checker_rel,
            extensions,
            Depth::Judged,
            Purpose::Commit,
        );
        let tree = match assembled {
            Ok(tree) => tree,
            Err(cause) => {
                // The cause brings its own repair. A branch that changes the form of the manifest
                // gets here unless it does so in its first commit.
                summary.push((
                    short.to_string(),
                    CommitVerdict::of(vec![CommitCause::DoesNotLoad(cause.clone())]),
                ));
                findings.push(of_message(sha, CommitsFinding::TreeDoesNotLoad { cause }).into());
                previous = None;
                continue;
            }
        };
        let trouble = tree.trouble.len();
        let mut causes = Vec::new();
        let first_parent =
            crate::git::rev_parse(root, &format!("{sha}^")).map_err(|e| e.to_string())?;
        if trouble > 0 {
            for path in tree
                .trouble
                .iter()
                .filter(|f| crate::check::generated::is_generated_finding(f))
                .filter_map(|f| f.path().map(Path::to_path_buf))
                .collect::<BTreeSet<_>>()
            {
                *generated.entry(path).or_default() += 1;
            }
            findings.extend(tree.trouble.iter().cloned().map(|mut f| {
                // The path is already spelled as we print it, so only the commit is added. A
                // finding without a source stays without its commit, see
                // `issue@check@a-placeless-finding-of-a-commit-s-tree-names-no-commit`.
                if let Some(source) = f.source_mut() {
                    source.set_commit(CommitId(sha.to_string()));
                }
                f
            }));
            if let Some(phase) = tree.stopped {
                causes.push(CommitCause::Stopped {
                    phase,
                    findings: trouble,
                });
                // The search for identifiers needs only the manifest and the text, so it still runs
                // when phase 2 or 3 stopped. When phase 1 stopped, no document was read and the
                // manifest cannot be trusted to say whether the option is on.
                if phase != check::Phase::Resolution && tree.manifest.refuses_branch_shas() {
                    let message =
                        crate::git::commit_message(root, sha).map_err(|e| e.to_string())?;
                    let cited = branch_sha_findings(
                        sha,
                        &message,
                        &tree,
                        branches.of(root, base, &tree.manifest)?,
                    );
                    if !cited.is_empty() {
                        causes.push(CommitCause::CitesShas {
                            citations: cited.len(),
                        });
                    }
                    findings.extend(cited);
                }
                summary.push((short.to_string(), CommitVerdict::of(causes)));
                if phase == check::Phase::Resolution {
                    // Nothing of the tree was read, so it serves as no parent. An empty tree would
                    // be wrong, because a finding is kept only if the parent refuses the reference
                    // too. An empty tree accepts some that a real one refuses, such as an escape
                    // naming a path that the tree holds.
                    previous = None;
                } else {
                    // We leave the message unjudged, since a citation of something the walk could
                    // not read would be blamed on it. The next commit can still use this tree as
                    // its parent.
                    let entities = Entities::build(&tree.model, &tree.anchors());
                    previous = Some((sha.clone(), tree, entities));
                }
                continue;
            }
            // The last phase was reached, so the message is judged too.
            causes.push(CommitCause::TreeFails { findings: trouble });
        }

        // The previous commit's tree serves when it is the first parent. Otherwise, as at the start
        // of the range, we read the parent's from Git.
        let mut parent_unread = None;
        let parent_owned = match (&previous, &first_parent) {
            (Some((seen, _, _)), Some(parent)) if seen == parent => None,
            (_, Some(parent)) => match commit_tree(
                root,
                Source::Commit(parent),
                &checker_rel,
                extensions,
                Depth::References,
                Purpose::Commit,
            ) {
                Ok(a) => match a.manifest.complaints().first() {
                    // Nothing after the manifest was read, so the tree would seem to be empty.
                    Some(complaint) => {
                        let complaint = Finding::from(complaint.clone());
                        parent_unread = Some((parent, complaint.texts(&context).0));
                        None
                    }
                    None => {
                        let e = Entities::build(&a.model, &a.anchors());
                        Some((a, e))
                    }
                },
                // It held no project, so there was nothing to cite.
                Err(Unloadable::ManifestAbsent) => None,
                Err(cause @ Unloadable::Git { .. }) => {
                    let lead = format!("the parent of {short} cannot be read");
                    return Err(cause.refusal(&lead, check::Judged::Commit));
                }
                // This fails nothing by itself. A refused manifest is expected where a branch
                // starts with an upgrade of the checker. `IgnoreUnasked` comes from Git too, but
                // its answer depends on the working tree, and the parent may be sound.
                Err(cause) => {
                    parent_unread = Some((parent, cause.why()));
                    None
                }
            },
            (_, None) => None,
        };
        let parent = match (&previous, &first_parent, &parent_owned) {
            (Some((seen, a, e)), Some(p), _) if seen == p => Some((a, e)),
            (_, _, Some((a, e))) => Some((a, e)),
            _ => None,
        };

        // Read as the commit holds it. Git has finished cleaning it, so a line that starts with `#`
        // is part of what readers see.
        let message = crate::git::commit_message(root, sha).map_err(|e| e.to_string())?;
        let entities = Entities::build(&tree.model, &tree.anchors());
        // Git refuses the whole batch for one path it cannot take, such as one beyond a symbolic
        // link, per `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`. Only
        // this commit fails then, and its message is judged without the answers. The refusal has to
        // be a finding, because the exit code counts findings alone.
        let ignored = match message_ignored(root, &message, &tree, parent.map(|(a, _)| a)) {
            Ok(ignored) => ignored,
            Err(reason) => {
                causes.push(CommitCause::IgnoreRefused);
                findings.push(of_message(sha, CommitsFinding::IgnoreRefused { reason }).into());
                HashSet::new()
            }
        };
        let found = judge_message(&message, &tree, &entities, parent, &ignored);
        if !found.is_empty() {
            causes.push(CommitCause::MessageFindings {
                findings: found.len(),
            });
        }
        // Such a finding tells the author to change the citation. It may be right, and nothing else
        // would say so.
        let unresolved = found.iter().any(|f| {
            matches!(f, Finding::References(r)
                if matches!(r.kind, ReferencesFinding::Unresolved { .. }))
        });
        if let Some((parent, reason)) = parent_unread.filter(|_| unresolved) {
            causes.push(CommitCause::ParentUnread {
                parent: CommitId(parent.to_string()),
                reason,
            });
        }
        findings.extend(relabelled(found, sha));
        let cited = if tree.manifest.refuses_branch_shas() {
            branch_sha_findings(
                sha,
                &message,
                &tree,
                branches.of(root, base, &tree.manifest)?,
            )
        } else {
            Vec::new()
        };
        if !cited.is_empty() {
            causes.push(CommitCause::CitesShas {
                citations: cited.len(),
            });
        }
        findings.extend(cited);
        summary.push((short.to_string(), CommitVerdict::of(causes)));
        previous = Some((sha.clone(), tree, entities));
    }

    let checks: Vec<&[&'static str]> = extensions.iter().map(|e| e.checks()).collect();
    sort_for_the_range(&mut findings, &shas, &checks);

    Ok(CommitsOutcome {
        range: range.to_string(),
        commits: summary,
        // A finding for each commit hides that several fail on the same file. Running `generate` at
        // the tip repairs the last one alone.
        shared_generated: generated.into_iter().filter(|(_, n)| *n > 1).collect(),
        findings,
        context,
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

/// The citations in `text` of the commits `shas`, each with its line counted from one, the word as
/// written and the full identifier it begins.
///
/// A citation is a whole word of 7 to 64 lowercase hexadecimal digits, where a word also takes
/// letters and underscores. Pass the commits of the branch alone, since a rebase merge leaves the
/// others valid. See `design@check@branch-shas-are-refused`.
fn branch_sha_citations<'a>(text: &str, shas: &'a [ObjectId]) -> Vec<(u32, String, &'a str)> {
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
                if let Some(sha) = shas.iter().find(|s| s.as_str().starts_with(word)) {
                    out.push((i as u32 + 1, word.to_string(), sha.as_str()));
                }
            }
            start = end;
        }
    }
    out
}

/// The citations of the branch's commits in the message of the commit `sha` and in the documents of
/// its tree, each at its line.
fn branch_sha_findings(
    sha: &ObjectId,
    message: &str,
    tree: &Assembly,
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
    for doc in tree.model.documents() {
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

/// The branch of the newest commit judged, read from Git once for each base. The commits of a range
/// can name different bases in their manifests.
struct Branches {
    /// The newest commit the run judges.
    tip: ObjectId,
    /// The branch, per base.
    read: BTreeMap<String, Branch>,
}

impl Branches {
    fn over(tip: ObjectId) -> Self {
        Self {
            tip,
            read: BTreeMap::new(),
        }
    }

    /// The branch over `base` or, without one, over the `[project] base` of `manifest`, the judged
    /// commit's own.
    ///
    /// # Errors
    ///
    /// Neither names a base, or [`branch_of`] fails. The first cannot happen for a tree that passed
    /// phase 1 with the option on.
    fn of(
        &mut self,
        root: &Path,
        base: Option<&str>,
        manifest: &Manifest,
    ) -> Result<&Branch, String> {
        let base = base
            .or_else(|| manifest.base())
            .ok_or(
                "no base: `commits` refuses the SHAs of the branch, and neither `--base` nor \
                 [project] base names its base",
            )?
            .to_string();
        if !self.read.contains_key(&base) {
            let branch = Branch {
                shas: branch_of(root, &base, &self.tip)?,
                base: base.clone(),
            };
            self.read.insert(base.clone(), branch);
        }
        Ok(&self.read[&base])
    }
}

/// The commits of `tip` that `base` does not have, oldest first.
///
/// # Errors
///
/// `base` names no commit, Git fails, or the two have no merge base, as in a clone that is too
/// shallow. An empty list would approve every citation.
fn branch_of(root: &Path, base: &str, tip: &ObjectId) -> Result<Vec<ObjectId>, String> {
    let resolved = crate::git::resolve_revision(root, base).map_err(|e| {
        format!(
            "`{base}`, the base of the branch whose SHAs `commits` refuses, names no commit: \
             {e}\n       fetch it, or correct [project] base or `--base`"
        )
    })?;
    crate::git::branch_commits(root, &resolved.commit, tip)
        .map_err(|e| format!("git could not list the branch of {tip} over `{base}`: {e}"))?
        .ok_or_else(|| {
            format!(
                "`{base}` and the range's tip, {}, have no merge base, so `commits` cannot tell \
                 the branch whose SHAs it refuses: the clone is shallow and its boundary lies \
                 above where the branch starts, or `{base}` names a history the tip does not \
                 share\n       deepen the clone, `git fetch --unshallow`, or correct [project] \
                 base or `--base`",
                &tip.as_str()[..7]
            )
        })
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
