//! Commit messages under the regime, judged by `commits` over a range.
//!
//! **A commit message is a document.** It is parsed as one markdown document — the subject
//! line, the blank line and the body — and every rule of the regime runs over it: every
//! reference resolves through the entity table, and each registered extension judges it against
//! the tree it prepared for that commit.
//! The decision, and why a message is judged against a tree read from git objects rather than
//! against the working tree, is `design@check@a-commit-message-is-a-document`.
//!
//! `commits [<range>]` lives here: it walks the range, or takes HEAD alone, and judges each
//! commit's message and tree against that commit's own tree, which its child module `tree`
//! assembles from git objects.

pub(crate) mod finding;
mod tree;

use finding::CommitsFinding;
pub(super) use tree::{check_staged, generated_list, index_staged, staged_generated};
use tree::{commit_tree, Assembly, Depth};
pub use tree::{generated_files_of_commit, NotGenerated};

use super::outcome::{CommitCause, CommitVerdict, CommitsOutcome};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use crate::check;
use crate::extension::{Extension, Purpose};
use crate::git::Source;
use crate::model::table::Entities;
use crate::model::{slashed, CommitId, Found, Region, Source as FindingSource};
use crate::{Finding, Manifest, Model};

// ---------------------------------------------------------------------------------------
// The message as a document
// ---------------------------------------------------------------------------------------

/// The rel path a message is parsed under.
///
/// The suffix is what selects the markdown grammar, per `design@model@grammars-not-prefixes`, so
/// a message needs one; the findings are relabelled with the commit or the file before they
/// are printed, and no reader ever sees this name.
fn message_rel() -> PathBuf {
    PathBuf::from("commit-message.md")
}

/// Judge one message against a tree, and optionally against a second one.
///
/// **A reference resolves against either tree, a lint stands where either tree holds what it names,
/// and every other rule is judged against the first**, per
/// `design@check@message-references-resolve-in-either-tree`. A commit that closes an issue deletes
/// the entry file and names it in the message; against its own tree alone every such message would
/// dangle, and the same message naming the file by a bare path points at what its commit deletes.
/// An extension's rules have no such asymmetry: what a message says about its subject is judged
/// against what the commit's own tree holds, and nothing about the parent bears on it.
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
    // **A message's path spans are asked of git too.** Each tree's ignore answers cover the spans
    // of its own documents, so a span only the message holds would be asserted where an ignore
    // rule exempts it, as `check` never asserts one in a file, per
    // `design@model@ignored-targets-are-not-asserted`.
    let primary_ignored: HashSet<String> =
        primary.ignored.union(message_ignored).cloned().collect();
    let mut primary_inputs = primary.inputs();
    primary_inputs.ignored = &primary_ignored;
    // A message is no file of the tree, so no glob of `[walk.citation-free]` reads it: a glob
    // such as `**` would otherwise match its name.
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
            // **One finding per occurrence, as one tree reports it.** Each tree's lints hold one
            // finding per occurrence of a span, two equal findings for a span repeated on a line.
            // Both trees judge the same text, so a finding equal to one of the commit's own tree
            // comes as many times from each: the parent's copies are dropped whole, and a lint
            // only the parent raises keeps all its occurrences. Inserting the parent's lints into
            // the set as they were pushed collapsed those to one. A set, not a search of `lints`:
            // a message holds as many lints as it has lines, and a search per lint made judging
            // one quadratic in its length.
            let own_lints: HashSet<Finding> = lints.iter().cloned().collect();
            lints.extend(their_lints.into_iter().filter(|f| !own_lints.contains(f)));
            // **A finding survives where both trees refuse the same span on the same line,
            // whatever each says about it.** Two trees can refuse one reference for different
            // reasons — one because the anchor is unknown, the other because the id is not
            // defined there — and comparing the findings whole would then intersect to
            // nothing and let a reference that resolves in NEITHER tree pass. The site is the
            // line and the span brick, which is what both arms name.
            let refused: HashSet<Site<'_>> = theirs.iter().map(site).collect();
            mine.into_iter()
                .filter(|f| refused.contains(&site(f)))
                .collect()
        }
    };
    out.extend(references);
    out.extend(lints);
    // The lints on ids read both trees in one pass, so an id the two define under different
    // kinds or anchors gets one finding listing every candidate, not one per tree.
    let parent_anchors = parent.map(|(other, _)| other.anchors());
    let mut tables = vec![IdTable::new(primary_entities, &anchors)];
    if let (Some((_, other_entities)), Some(other_anchors)) = (parent, &parent_anchors) {
        tables.push(IdTable::new(other_entities, other_anchors));
    }
    out.extend(judge_ids(model.documents(), &tables));
    out.sort_by_key(Finding::line);
    out
}

/// git's ignore answers for the path spans of a message, against the anchors of its commit's
/// tree and of its first parent's: the trees' own batches ask only of their documents' spans.
/// Asked of the working tree's rules, as every ignore question of `commits` is.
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
    crate::git::ignored(root, &queries).map_err(|e| e.to_string())
}

/// What a reference finding is about: the line it starts at, and the span brick of its variant.
///
/// The span plus the line is what identifies the site across two trees that refuse it for
/// different causes. A finding of another variant, which carries no span brick, is its own site,
/// compared whole.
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

/// The same findings, each a finding of the message of the commit `sha`, at the region it had in
/// the document the message was parsed as, or over the whole message for one with no place.
fn relabelled(findings: Vec<Finding>, sha: &str) -> Vec<Finding> {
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
                // An extension's finding with no place is about the message as a whole, so it
                // still names its commit.
                custom.source = Some(FindingSource::Message {
                    commit: Some(CommitId(sha.to_string())),
                    region: None,
                });
            }
            f
        })
        .collect()
}

// ---------------------------------------------------------------------------------------

/// The label of the run that judges HEAD alone, where the caller names no range. It is no range
/// git reads: `HEAD`, one revision, is every ancestor of HEAD to git.
const HEAD_ALONE: &str = "HEAD alone";

/// Judge every commit of a range, its tree and its message, alike; with no range, HEAD alone,
/// with its first parent, or with none for a root commit, per
/// `design@check@one-command-judges-messages-after-the-commit`.
///
/// **No commit of the range is judged apart**, the last one included: a tree that fails is a
/// finding naming the commit, whichever commit it is, per
/// `design@check@every-commit-judged-by-the-tip-checker`. The outcome fails on a finding.
///
/// **Where a judged commit's manifest turns `[commits] refuse-branch-shas` on, the SHAs refused are
/// the branch's**, `merge-base(<base>, <tip>)..<tip>`, `<tip>` the newest commit judged, HEAD
/// where no range is given, whatever the range, per `design@check@branch-shas-are-refused`. The
/// base is `base` where given, and otherwise `[project] base` of that commit's own manifest, which
/// a manifest that turns the option on holds, or the commit's tree stops in phase 1 and is not
/// scanned.
///
/// # Errors
///
/// Returns a could-not-run message when `range` has no start, or reaches the end of a shallow clone;
/// when git does not resolve `range` to a list of commits, or
/// HEAD to a commit where no range is given; when git cannot read the message of a commit of the
/// range; and, where the option is on, when the base names no commit, when the base and the tip
/// have no merge base, as a shallow clone whose boundary lies above it gives, and when git fails
/// to compute that merge base or to list the branch. A commit whose tree does not load, or whose
/// message's ignore question git refuses, is a finding, not an error.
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
    // A script whose variable for the base is empty gives `..HEAD`, and git reads it as no commit.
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
        None => vec![crate::git::rev_parse(root, "HEAD").ok_or_else(|| {
            "HEAD names no commit: `commits` with no range judges HEAD, and git resolves it to \
             none, as in a repository that holds no commit yet\n       commit first, or name a \
             range"
                .to_string()
        })?],
    };
    if let Some(range) = range {
        if crate::git::is_cut_short(root, range).map_err(|e| e.to_string())? {
            return Err(format!(
                "this clone is shallow, and {range} reaches its end: the commits beyond are missing \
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
    // The checker's own directories, project-relative, so a per-commit model reads the tool's
    // own fixtures as data the way `check` does.
    let checker_rel: Vec<PathBuf> = checker
        .iter()
        .filter_map(|c| c.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    let checker_rel: Vec<&Path> = checker_rel.iter().map(PathBuf::as_path).collect();
    // Read from git only where a judged commit turns the option on, so a run over a project that
    // leaves it off asks no base and runs no git for it.
    let mut branches = Branches::over(&tip);

    let mut summary: Vec<(String, CommitVerdict)> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();
    let mut previous: Option<(String, Assembly, Entities)> = None;
    // Each generated file a commit's tree fails on, with the commits that fail on it.
    let mut generated: BTreeMap<PathBuf, usize> = BTreeMap::new();

    for sha in &shas {
        let short = &sha[..7.min(sha.len())];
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
                // **Every commit of the range must load under the tip checker.** A branch that
                // changes the manifest format puts that change in its first commit, or is squashed,
                // per `design@check@every-commit-judged-by-the-tip-checker`; a git read that failed
                // is no fault of the branch, and its repair is git's.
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
        // The first parent, whose tree the message's references compare against.
        let first_parent = crate::git::rev_parse(root, &format!("{sha}^"));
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
            // **Every commit of the range must pass under the tip checker**, so the tree's own
            // findings are the run's, each named by the commit and by the file inside it.
            findings.extend(tree.trouble.iter().cloned().map(|mut f| {
                // The file is spelled as it is printed already, and a refused name is never respelled.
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
                // The citation scan needs no entity table and no verdict: the manifest, the
                // message, the documents and the branch's SHAs. A tree stopped at phase 2 or 3
                // has all four, so its citations are reported in this run rather than in the
                // one after its tree is repaired. A tree stopped at phase 1 read no document,
                // and its manifest did not resolve, so the option is not read from it, per
                // `design@check@branch-shas-are-refused`.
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
                    // Phase 1 failed and nothing of the tree was read, so it serves as no
                    // parent. An empty tree kept as a parent would not be the same: a finding
                    // is kept only when the parent refuses the reference too, and an empty
                    // tree accepts some a real one refuses, such as an escape naming a path
                    // the tree holds.
                    previous = None;
                } else {
                    // An incomplete table would refuse a reference into what the walk could
                    // not read, so the message is judged by nothing. The tree still serves as
                    // the next commit's parent: its entities are read, not its verdict.
                    let entities = Entities::build(&tree.model, &tree.anchors());
                    previous = Some((sha.clone(), tree, entities));
                }
                continue;
            }
            // The tree reached the last phase, so its message is judged below and its own
            // findings join this cause.
            causes.push(CommitCause::TreeFails { findings: trouble });
        }

        // The parent model is the previous commit's where the walk followed the parent chain,
        // a failed commit's included, and is built once otherwise — at the range's first
        // commit, and wherever the previous commit is not this one's first parent.
        let parent_owned = match (&previous, &first_parent) {
            (Some((seen, _, _)), Some(parent)) if seen == parent => None,
            (_, Some(parent)) => {
                commit_tree(
                    root,
                    Source::Commit(parent),
                    &checker_rel,
                    extensions,
                    Depth::References,
                    Purpose::Commit,
                )
                .ok()
                // A parent whose phase 1 fails was not read, and serves as no parent.
                .filter(|a| a.stopped != Some(check::Phase::Resolution))
                .map(|a| {
                    let e = Entities::build(&a.model, &a.anchors());
                    (a, e)
                })
            }
            (_, None) => None,
        };
        let parent = match (&previous, &first_parent, &parent_owned) {
            (Some((seen, a, e)), Some(p), _) if seen == p => Some((a, e)),
            (_, _, Some((a, e))) => Some((a, e)),
            _ => None,
        };

        // **The message as the commit holds it, cleaned of nothing.** Git applied its own
        // cleanup before the commit existed, so a `#` line here is a line the author wrote and
        // a second pass over it would take bytes of a commit out of the regime.
        let message = crate::git::commit_message(root, sha).map_err(|e| e.to_string())?;
        let entities = Entities::build(&tree.model, &tree.anchors());
        // A batch git refuses, as a span beyond a symbolic link makes it, fails this commit
        // alone, with git's reason, and its message is judged with no ignore answer: one span
        // must not stop the judgement of every commit of the range, as
        // `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads` records of a
        // tree's own batch. **The refusal is a finding**, as every other cause of a failed
        // commit is: the verdict and the exit code count findings alone, so a cause with none
        // would print a failed commit above a pass.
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
        findings.extend(relabelled(found, sha));
        // **Read from this commit's own manifest**, as everything a commit is judged against
        // is, per `design@check@a-commit-message-is-a-document`.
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
        // **A generated file several commits fail on is one repair**, which a finding per commit
        // does not show: `index` at the tip rewrites the last commit's file alone.
        shared_generated: generated.into_iter().filter(|(_, n)| *n > 1).collect(),
        findings,
        context,
    })
}

/// The rank of a finding's family, in the order a run calls the families: phases 1 to 3, then the
/// seven of the last phase, then the findings `commits` raises itself, then each extension in
/// registration order, its rank found by the check that raised it among `checks`.
fn family_rank(finding: &Finding, checks: &[&[&'static str]]) -> usize {
    use crate::model::ModelFinding;
    const EXTENSIONS: usize = 11;
    let extension = |check: &str| {
        EXTENSIONS
            + checks
                .iter()
                .position(|names| names.contains(&check))
                .unwrap_or(checks.len())
    };
    match finding {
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
        Finding::Custom(custom) => extension(custom.check),
    }
}

/// Order the findings of a range as `design@check@findings-ordered-where-collected`
/// says: by family; inside one, a finding with no source first, then by commit, in the order
/// `shas` lists them, and inside one commit its message before its files, files by path, then by
/// the region's start. The sort is stable, so findings with one key keep the order they were found
/// in.
fn sort_for_the_range(findings: &mut [Finding], shas: &[String], checks: &[&[&'static str]]) {
    let commit_of = |source: &FindingSource| {
        let commit = match source {
            FindingSource::File { commit, .. } | FindingSource::Message { commit, .. } => commit,
        };
        commit
            .as_ref()
            .and_then(|c| shas.iter().position(|sha| *sha == c.0))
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

/// Every citation of a commit of `shas` in `text`: a run of 7 to 64 lowercase hex digits,
/// with no ASCII letter, digit or underscore on either side, that is a prefix of one of `shas`.
/// Each is the line, counted from one, the run as written, and the full SHA it names.
///
/// **Only the branch's commits are refused**, per `design@check@branch-shas-are-refused`: they are
/// the ones a rebase merge gives a new SHA. A SHA on the main branch, or of another project, is
/// never a prefix of one of them, except by a collision of its first 7 digits, so a citation of
/// either passes.
fn branch_sha_citations<'a>(text: &str, shas: &'a [String]) -> Vec<(u32, String, &'a str)> {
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
            // A word ends at the first byte that is not ASCII alphanumeric or `_`, so both
            // ends of the slice sit on ASCII bytes and the slice is valid UTF-8.
            let mut end = start;
            while end < bytes.len() && is_word(bytes[end]) {
                end += 1;
            }
            let word = &line[start..end];
            let hex = word.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
            // 64 digits is a SHA under SHA-256.
            if hex && (7..=64).contains(&word.len()) {
                if let Some(sha) = shas.iter().find(|s| s.starts_with(word)) {
                    out.push((i as u32 + 1, word.to_string(), sha.as_str()));
                }
            }
            start = end;
        }
    }
    out
}

/// The findings for every citation of a commit of `branch` in the message of the commit `sha`
/// and in its tree's documents, each at its line of the message, or of the document in that
/// commit's tree.
fn branch_sha_findings(sha: &str, message: &str, tree: &Assembly, branch: &Branch) -> Vec<Finding> {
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
    /// The commits of `merge-base(<base>, <tip>)..<tip>`.
    shas: Vec<String>,
}

/// The branch of the run's tip over each base a run has met, read from git once per base: a
/// branch's commits usually all name one base, and a branch that changes it reads each once.
struct Branches {
    /// The newest commit the run judges, whose branch is refused: HEAD where no range is given.
    tip: String,
    /// The branch, per base.
    read: BTreeMap<String, Branch>,
}

impl Branches {
    /// No branch read yet, of the tip `tip`.
    fn over(tip: &str) -> Self {
        Self {
            tip: tip.to_string(),
            read: BTreeMap::new(),
        }
    }

    /// The branch against `base` where given, or else against `[project] base` of `manifest`,
    /// the judged commit's own, as everything a commit is judged against is read from that
    /// commit's tree, per `design@check@a-commit-message-is-a-document`.
    ///
    /// # Errors
    ///
    /// A could-not-run message where neither names a base, which a manifest that turns the option
    /// on never leaves, since the tree then stops in phase 1 and is not scanned; where the base or
    /// the tip names no commit; where the two have no merge base, naming both causes, per
    /// `design@history@range-and-base`: an empty set would pass every
    /// citation; and where git fails.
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

/// The commits of `merge-base(<base>, <tip>)..<tip>`, oldest first. Asking git for the merge base
/// asks about the base itself, which `design@knowledge-architect@no-history-beyond-the-branch` admits.
fn branch_of(root: &Path, base: &str, tip: &str) -> Result<Vec<String>, String> {
    let resolved = crate::git::resolve_revision(root, base).map_err(|e| {
        format!(
            "`{base}`, the base of the branch whose SHAs `commits` refuses, names no commit: \
             {e}\n       fetch it, or correct [project] base or `--base`"
        )
    })?;
    let tip_id = crate::git::ObjectId::from_hex(tip)
        .ok_or_else(|| format!("git named `{tip}` for the range's tip, which is no object name"))?;
    crate::git::branch_commits(root, &resolved.commit, &tip_id)
        .map_err(|e| format!("git could not list the branch of {tip} over `{base}`: {e}"))?
        .ok_or_else(|| {
            format!(
                "`{base}` and the range's tip, {}, have no merge base, so `commits` cannot tell \
                 the branch whose SHAs it refuses: the clone is shallow and its boundary lies \
                 above where the branch starts, or `{base}` names a history the tip does not \
                 share\n       deepen the clone, `git fetch --unshallow`, or correct [project] \
                 base or `--base`",
                &tip[..7.min(tip.len())]
            )
        })
}

/// A finding of the message of the commit `sha` as a whole.
fn of_message(sha: &str, kind: CommitsFinding) -> Found<CommitsFinding> {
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

    // Every fixture is written as the bytes it means: the checker reads no string literal of
    // its own source, per `design@check@checker-source-literals-are-data`.

    /// The claim: a range's findings are ordered by family, the findings `commits` raises itself
    /// before an extension's and each extension's in registration order; inside a family, a
    /// finding with no source first, then by commit, oldest first, and inside one commit its
    /// message before its files, files by path.
    #[test]
    fn a_range_s_findings_are_ordered_by_family_then_commit_then_message_before_files() {
        let shas = vec!["a".repeat(40), "b".repeat(40)];
        let file = |sha: &str, path: &str| {
            Some(FindingSource::File {
                commit: Some(CommitId(sha.to_string())),
                path: PathBuf::from(path),
                region: None,
            })
        };
        let message = |sha: &str| {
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
                commit: CommitId(shas[1].clone()),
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

    /// The claim: the line a finding names is the line of the message, counted from one.
    ///
    /// The message is parsed as a markdown document under a name no reader sees, and the
    /// relabelling replaces the file and nothing else.
    #[test]
    fn relabelling_names_the_commit_and_keeps_the_line() {
        let kind = CommitsFinding::BranchShaCited {
            word: "0123456".to_string(),
            commit: CommitId("0123456789".to_string()),
            base: "main".to_string(),
        };
        let found = vec![Found::at(kind.clone(), "commit-message.md", 4).into()];
        let out = relabelled(found, "abc1234def");
        assert_eq!(out[0].location(), "commit abc1234:4");
        assert_eq!(
            out,
            vec![Finding::Commits(Found {
                kind,
                source: Some(FindingSource::Message {
                    commit: Some(CommitId("abc1234def".to_string())),
                    region: Some(Region::line(4)),
                }),
                fix: None,
            })]
        );
    }

    /// The claim: a run of 7 to 64 lowercase hex digits bounded by non-word bytes is a citation
    /// exactly when it prefixes a SHA of the range. Mutations: dropping the left or the right
    /// boundary fails the embedded cases, lowering the minimum to 6 fails the six-digit case,
    /// and matching any hex run fails the outside-the-range case.
    #[test]
    fn a_citation_is_a_bounded_hex_prefix_of_a_sha_of_the_range() {
        let shas = vec![
            "0123456789abcdef0123456789abcdef01234567".to_string(),
            "fedcba9876543210fedcba9876543210fedcba98".to_string(),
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
        // A hex run that prefixes no SHA of the range: main's, or another project's.
        assert!(cited("d2f0ce4 and e98e296").is_empty());
        // A run that shares the first 7 digits and then differs is no prefix.
        assert!(cited("0123456ff").is_empty());
        // A SHA-256 SHA, 64 digits, is a citation of itself.
        let long = vec!["ab".repeat(32)];
        assert_eq!(branch_sha_citations(&"ab".repeat(32), &long).len(), 1);
    }
}
