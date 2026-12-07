//! Commit messages under the regime, judged by `commits` over a range.
//!
//! **A commit message is a document.** It is parsed as one markdown document — the subject
//! line, the blank line and the body — and every rule of the regime runs over it: every
//! reference resolves through the entity table, and each registered extension judges it against
//! the tree it prepared for that commit.
//! The decision, and why a message is judged against a tree read from git objects rather than
//! against the working tree, is `design@check@a-commit-message-is-a-document`.
//!
//! `commits <range>` lives here: it walks the range and judges each commit's message and tree
//! against that commit's own tree, which its child module `tree` assembles from git objects.

mod tree;

pub(super) use tree::{check_staged, generated_list, index_staged, staged_generated};
use tree::{commit_tree, Assembly, Depth, Unloadable};
pub use tree::{generated_files_of_commit, NotGenerated};

use super::output::outln;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::check;
use crate::extension::{Extension, Purpose};
use crate::git::Source;
use crate::model::slashed;
use crate::model::table::Entities;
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
            // line and the span the finding opens with, which is what both arms name.
            let refused: HashSet<(Option<u32>, String)> = theirs.iter().map(site).collect();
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
    out.sort_by_key(|f| f.line);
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

/// The repair of an ignore batch git refuses, for a span of a document or of a message alike.
///
/// git reads each question as a pathspec against the working tree, and refuses the whole batch
/// over one path that goes through a symbolic link or into a submodule of the working tree, or
/// that opens with pathspec magic, per
/// `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`. Two cases need
/// different repairs. Where no tree the span is judged in holds the path, or the span opens with
/// magic, the span is wrong in its own tree and is reworded. Where a tree the span is judged in
/// holds the path, the span is correct: the working tree holds a symbolic link or a submodule in
/// its place, as a later commit of the branch or an uncommitted change can leave it, and git has
/// no form that asks a commit's tree. A reword of a correct span would work around the checker's
/// limit, so it is not named; the refusal still fails the run, per
/// `design@git@failed-git-is-an-error`, since a span nobody judged does not pass. Any other
/// refusal is git's own, and its reason names it.
const IGNORE_REPAIR: &str = "where a tree the span is judged in holds the path git's reason \
     names, the span is correct, and git, which answers about the working tree alone, refuses it \
     because the working tree holds a symbolic link or a submodule in its place: run again from a \
     working tree that holds that path as that tree does, and where the branch's tip must hold the \
     link, report the case to the checker's maintainers, since nothing in the span is wrong; where \
     no tree the span is judged in holds that path, or git's reason names a pathspec magic, reword \
     the span so that git reads it as the path it is; otherwise repair what git's reason names, \
     and run again";

/// What a reference finding is about: the line, and the span it opens with.
///
/// Every finding the reference family writes begins with the backticked span it judged, and
/// that span plus the line is what identifies the site across two trees that phrase their
/// refusals differently. A finding opening with no span is its own site, spelled whole.
fn site(finding: &Finding) -> (Option<u32>, String) {
    let what = &finding.what;
    let span = what
        .strip_prefix('`')
        .and_then(|rest| rest.split_once('`'))
        .map(|(span, _)| span.to_string())
        .unwrap_or_else(|| what.clone());
    (finding.line, span)
}

/// The same findings, named by the commit or the file the message came from.
fn relabelled(findings: Vec<Finding>, label: &str) -> Vec<Finding> {
    findings
        .into_iter()
        .map(|mut f| {
            f.file = PathBuf::from(label);
            f
        })
        .collect()
}

// ---------------------------------------------------------------------------------------

/// One commit's place in the run, as the summary block names it.
enum Outcome {
    /// Nothing of the run's findings belongs to it: its tree, its message and its citations
    /// all passed.
    Passed,
    /// At least one finding of the run belongs to it. `why` names every source, joined by
    /// `; `: its tree does not load, its tree carries findings, its message carries findings,
    /// or it cites the range by SHA. Where its tree stopped before the last phase, `why` says
    /// its message was judged against nothing.
    Failed { why: String },
}

impl Outcome {
    /// Passed when nothing failed, and failed with every cause otherwise.
    fn of(causes: Vec<String>) -> Self {
        if causes.is_empty() {
            Outcome::Passed
        } else {
            Outcome::Failed {
                why: causes.join("; "),
            }
        }
    }
}

/// Judge every commit of a range, its tree and its message, alike.
///
/// **No commit of the range is judged apart**, the last one included: a tree that fails is a
/// finding naming the commit, whichever commit it is, per
/// `design@check@every-commit-judged-by-the-tip-checker`. Exit 1 on a finding.
///
/// # Errors
///
/// Returns a could-not-run message when git does not resolve `range` to a list of commits, or
/// when git cannot read the message of a commit of the range. A commit whose tree does not load,
/// or whose message's ignore question git refuses, is a finding, not an error.
pub fn commits(
    manifest: &Manifest,
    range: &str,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    let root = manifest.root();
    let shas = crate::git::rev_list(root, range).map_err(|e| {
        format!(
            "{range} does not resolve to a range of commits: {e}\n       fetch each revision \
             the range names, or correct the name git's reason gives"
        )
    })?;
    if shas.is_empty() {
        outln!("\ncommits: no commit is in range {range}");
        outln!("{}", verdict(0));
        return Ok(ExitCode::SUCCESS);
    }
    // The checker's own directories, project-relative, so a per-commit model reads the tool's
    // own fixtures as data the way `check` does.
    let checker_rel: Vec<PathBuf> = checker
        .iter()
        .filter_map(|c| c.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    let checker_rel: Vec<&Path> = checker_rel.iter().map(PathBuf::as_path).collect();

    let mut summary: Vec<(String, Outcome)> = Vec::new();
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
            Err(Unloadable { why, repair }) => {
                // **Every commit of the range must load under the tip checker.** A branch that
                // changes the manifest format puts that change in its first commit, or is squashed,
                // per `design@check@every-commit-judged-by-the-tip-checker`; a git read that failed
                // is no fault of the branch, and its repair is git's.
                findings.push(Finding::in_file(
                    format!("commit {short}"),
                    format!("this commit's tree does not load under the tip checker: {why}"),
                    repair,
                ));
                summary.push((
                    short.to_string(),
                    Outcome::Failed {
                        why: format!("its tree does not load: {why}"),
                    },
                ));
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
                .map(|f| f.file.clone())
                .collect::<BTreeSet<_>>()
            {
                *generated.entry(path).or_default() += 1;
            }
            // **Every commit of the range must pass under the tip checker**, so the tree's own
            // findings are the run's, each named by the commit and by the file inside it.
            findings.extend(tree.trouble.iter().cloned().map(|mut f| {
                // The file is spelled as it is printed already, and a refused name is never respelled.
                f.file = PathBuf::from(format!("commit {short}: {}", f.file.to_string_lossy()));
                f
            }));
            if let Some(phase) = tree.stopped {
                let mut why = format!(
                    "its tree stops at phase {} with {trouble} finding(s); its message was \
                     judged against nothing",
                    phase.number()
                );
                // The citation scan needs no entity table and no verdict: the manifest, the
                // message, the documents and the range's SHAs. A tree stopped at phase 2 or 3
                // has all four, so its citations are reported in this run rather than in the
                // one after its tree is repaired. A tree stopped at phase 1 read no document,
                // and its manifest did not resolve, so the option is not read from it, per
                // `design@check@branch-shas-are-refused`.
                if phase != check::Phase::Resolution && tree.manifest.refuses_branch_shas() {
                    let message =
                        crate::git::commit_message(root, sha).map_err(|e| e.to_string())?;
                    let cited = branch_sha_findings(short, &message, &tree, &shas, range);
                    if !cited.is_empty() {
                        why.push_str(&format!(
                            "; it cites the range by SHA {} time(s)",
                            cited.len()
                        ));
                    }
                    findings.extend(cited);
                }
                summary.push((short.to_string(), Outcome::Failed { why }));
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
            causes.push(format!("its tree fails {trouble} finding(s)"));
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
            Err(why) => {
                causes.push("git refused the ignore question of its message".to_string());
                findings.push(Finding::in_file(
                    format!("commit {short}"),
                    format!(
                        "git refused to say whether the paths this commit's message names are \
                         ignored, so its message was judged with no ignore answer: {why}"
                    ),
                    IGNORE_REPAIR,
                ));
                HashSet::new()
            }
        };
        let found = judge_message(&message, &tree, &entities, parent, &ignored);
        if !found.is_empty() {
            causes.push(format!("its message carries {} finding(s)", found.len()));
        }
        findings.extend(relabelled(found, &format!("commit {short}")));
        // **Read from this commit's own manifest**, as everything a commit is judged against
        // is, per `design@check@a-commit-message-is-a-document`.
        let cited = if tree.manifest.refuses_branch_shas() {
            branch_sha_findings(short, &message, &tree, &shas, range)
        } else {
            Vec::new()
        };
        if !cited.is_empty() {
            causes.push(format!("it cites the range by SHA {} time(s)", cited.len()));
        }
        findings.extend(cited);
        summary.push((short.to_string(), Outcome::of(causes)));
        previous = Some((sha.clone(), tree, entities));
    }

    let passed = summary
        .iter()
        .filter(|(_, o)| matches!(o, Outcome::Passed))
        .count();
    let failed = summary.len() - passed;
    let total = match summary.len() {
        1 => "1 commit".to_string(),
        n => format!("{n} commits"),
    };
    outln!("\ncommits in {range}: {total}, {passed} passed, {failed} failed");
    for (short, outcome) in &summary {
        match outcome {
            Outcome::Passed => outln!("  {short} passed"),
            Outcome::Failed { why } => outln!("  {short} failed: {why}"),
        }
    }
    // **A generated file several commits fail on is one repair**, which a finding per commit does
    // not show: `index` at the tip rewrites the last commit's file alone. The line names the repair
    // and no cause, per `principle@finding-names-the-repair`: a branch that changes the
    // generator and an early commit that left the file stale need the same one.
    for (path, count) in generated.iter().filter(|(_, n)| **n > 1) {
        outln!(
            "  {}: {count} commits fail on this generated file; regenerate it at each of them and \
             fold each regeneration into its commit",
            slashed(path)
        );
    }
    if !findings.is_empty() {
        outln!();
        for finding in &findings {
            outln!("{finding}");
        }
    }
    outln!("{}", verdict(findings.len()));
    Ok(if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Every citation of a commit of the range in `text`: a run of 7 to 64 lowercase hex digits,
/// with no ASCII letter, digit or underscore on either side, that is a prefix of one of `shas`.
/// Each is the line, counted from one, the run as written, and the full SHA it names.
///
/// **Only the range's commits are refused**, per `design@check@branch-shas-are-refused`: they are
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

/// The findings for every citation of a commit of the range in one commit's message and in its
/// tree's documents, each named by the commit and by the site.
fn branch_sha_findings(
    short: &str,
    message: &str,
    tree: &Assembly,
    shas: &[String],
    range: &str,
) -> Vec<Finding> {
    let finding = |file: String, (line, word, sha): (u32, String, &str)| {
        Finding::at(
            file,
            line,
            format!(
                "`{word}` cites commit {}, a commit of the range {range}, by its SHA; a rebase \
                 merge gives that commit a new SHA, and the citation then names nothing",
                &sha[..7.min(sha.len())]
            ),
            "name that commit by its subject; where the word cites a commit outside the \
             range whose first digits are the same, write enough of its digits that no commit \
             of the range starts with them",
        )
    };
    let mut out: Vec<Finding> = branch_sha_citations(message, shas)
        .into_iter()
        .map(|c| finding(format!("commit {short}"), c))
        .collect();
    for doc in tree.model.documents() {
        out.extend(
            branch_sha_citations(&doc.text, shas)
                .into_iter()
                .map(|c| finding(format!("commit {short}: {}", slashed(&doc.rel)), c)),
        );
    }
    out
}

fn verdict(n: usize) -> String {
    match n {
        0 => "PASSED: no findings".to_string(),
        1 => "FAILED: 1 finding above".to_string(),
        n => format!("FAILED: {n} findings above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every fixture is written as the bytes it means: the checker reads no string literal of
    // its own source, per `design@check@checker-source-literals-are-data`.

    /// The claim: the line a finding names is the line of the message, counted from one.
    ///
    /// The message is parsed as a markdown document under a name no reader sees, and the
    /// relabelling replaces the file and nothing else.
    #[test]
    fn relabelling_names_the_commit_and_keeps_the_line() {
        let found = vec![Finding::at("commit-message.md", 4, "what", "action")];
        let out = relabelled(found, "commit abc1234");
        assert_eq!(out[0].location(), "commit abc1234:4");
        assert_eq!(out[0].what, "what");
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

    #[test]
    fn the_verdict_line_counts_what_was_found() {
        assert_eq!(verdict(0), "PASSED: no findings");
        assert_eq!(verdict(1), "FAILED: 1 finding above");
        assert_eq!(verdict(3), "FAILED: 3 findings above");
    }
}
