# Changelogs and commit messages. What the design was for and what still holds

This report accompanies three draft files under `target/migration/drafts/release/`,
which mirror their repository paths.

- crates/knowledge/model/docs/design/changelogs.md
- crates/knowledge/check/docs/design/changelogs.md
- crates/knowledge/check/docs/design/commit-messages.md

Model has no commit-messages.md. The baseline is the branch `implementation-gaps`.
The three files are identical there and on `knowledge-migration`, and carry no
implementation gap marks. An older path is written as `REVISION:path`. CM, CC and
MC below mean the check commit messages, check changelogs and model changelogs files.

**Tried** marks behaviour exercised in a disposable project with the release build of
the checker, version 0.12.0. **Read** marks source or history. **Inference** marks my
reasoning.

## What to decide with this

1. Six mergers remove six incoming identifiers. The map is below.
2. A release without any entry makes the next correct release fail the version check.
   This looks like a defect, and no issue records it.
3. The version check never compares a changelog with the version Cargo publishes. The
   baseline does not say so. Decide whether that deserves an issue.
4. One baseline claim about ignore rules is wrong. The draft corrects it.
5. The future single verdict on the record needs a position on changelogs and on
   commit trees. See the open questions.

## Findings established by trial

### A release with no entry breaks the next one

Two crates shared a version. The headings were 0.2.0 with a minor entry and 0.2.2 with a
patch entry, 0.2.1 having been released without entries. `check` reported that 0.2.2
follows 0.2.0 and that patch gives 0.2.1. It advised giving the release another version
or correcting a class. Neither suits a version already published.

Three rules cause it together. An empty section is a finding (MC, `absent-version-section`).
The check compares adjacent headings (crates/knowledge/check/src/check/changelog/bump.rs,
`ordered.windows(2)`). The repository's policy allows a release whose changes owe no entry,
“a patch at least” (docs/design/versions-and-releases.md, `changelog-entries`). By reading,
a crate with its own version meets the same problem alone.

The discussion that designed this expected every version to have an entry somewhere
(9a2440331:docs/plans/milestones/per-crate-changelogs/transcripts/1.txt, line 80). I found
no later examination of the other case. The draft states the limit without a gap mark,
because no replacement was agreed.

### The version check sees headings only

With both packages at 0.2.2 and the newest heading at 0.2.0, `check` passed. It also passed
with an unreleased major entry waiting. `Crate` in
crates/knowledge/model/src/changelogs/crates.rs records whether the version is inherited and
not the version itself. The release workflow compares the tag with each package's version
(.github/workflows/release.yml, lines 42 to 46) and not with the changelog. Here the release
procedure and its review cover the difference. An adopting project gets neither, as
`issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project` notes.

### A rebase can move an entry into a released section

A branch added an entry below an existing one under “Next release”. Main then released that
section as 0.2.0. `git rebase main` reported no conflict and left the new entry under 0.2.0.
No changelog finding followed. The release review standard asks for released sections that
were touched, and could catch this. The guide's rebase instructions do not mention it.

### Ignore rules can hide a broken path

The baseline says a difference in ignore rules costs “a finding rather than a silence” (CM,
`a-commit-message-is-a-document`). A message citing an absent path failed. After that
directory was added to .gitignore in the working directory only, the same commit passed. The
source comment in crates/knowledge/check/src/commands/history/tree.rs above `ignore_queries`
repeats the claim and needs the same correction.

### Other checks

- A heading misspelt “Next Release” stops generation, with a repair naming the line.
- A pre-release heading is reported and stops generation.
- An unknown class word is reported, and the entry is still written.
- An unusable Cargo.toml in a project of two crates still produces the three findings
  described in `issue@check@an-unread-changelog-cargo-toml-also-raises-findings-for-fewer-crates`,
  while generation exits 0.
- A message can name an issue its own commit deletes. The next commit cannot.
- A `subject:` marker on a heading in a message defines nothing and raises nothing.
- An assembled path naming docs/principles.md is refused by generation if the file is
  absent. If it exists, the finding advises moving it away, which is wrong for a file we
  generate. The dedicated refusal in crates/knowledge/model/src/tree.rs only knows register
  listings and extension files. This is a small lead without an issue.

## Corrections to the baseline

| Baseline statement | What holds |
| --- | --- |
| Every rule of the regime runs over a message | References, links, reference spelling and extension checks do. Structural rules for records do not (crates/knowledge/check/src/commands/history.rs, `judge_message`). |
| Main is never rewritten, so a message cannot be edited | True of this repository and not of every adopter. The draft relies on the cost of changing a commit others have built on. |
| An inherited field comes from a workspace that has the package as a member | Membership is not checked (`inherited` in crates.rs). Cargo refuses such a package itself. |
| The assembled path is refused where it is another generated path | See the last trial above. |
| The bump table is “Cargo's readings” | One cell is our choice. The book also allows a minor change to move the third number below 1.0. |

## Historical evidence and what it changed

### Commit messages

- 82c3c0a8e introduced both a hook on drafts and the range check. Accepting the first
  parent's tree came from closing issues.
- 87a1dd1a4 removed the hook with the owner. It gives three reasons, namely the
  repeated work, the wrong parent under amend and reword, and installation in each clone.
  The hook took 0.62 s and the later check 1.6 s. The hook was therefore the faster option
  and speed was not the reason. The baseline sets the figures beside the argument without
  saying so. The draft says it and leaves the numbers here.
- f6407ff44 records the attempt to refuse a pipe and its reproduction.
- 20767c2d3 ended the special treatment of the last commit, after ranges that do not end at
  the checkout were considered. The owner ruled on this.
- 0a60241b1 introduced the refusal of branch identifiers at the owner's suggestion.
  fb55f9191 widened it from the range to the branch, because the first form missed a citation
  until after the push.
- c18cf4c14 records the owner's ruling that reviews guard preserved evidence. The sequence
  that defeated the check is in v0.12.0:crates/check/docs/rejected.md, line 225.

The premise that makes the range check reasonable was missing from the baseline. In the
engineering-knowledge discussion the owner explained that in an adopting project the checker
only moves at version changes, so the last checker is also the one each commit was written
under. That does not hold here. The owner first suggested making the gate optional, then
agreed to three points (Q1332 to Q1334). The full range gate was removed from this
repository, commits are checked before pushing, and checking each commit with its own checker
was deferred. The shared default stayed. The draft builds the subject on this premise.

The older record assumed that stricter checkers were rare. v0.12.0:crates/check/docs/open-issues/
whether-stricter-checker-changes-are-rare-in-this-repository.md counted 8 of 25 merged pull
requests touching the checker, as an upper bound. The companion entry
a-stricter-checker-is-said-to-fail-every-earlier-commit.md showed that only commits breaking a
new rule fail. The draft keeps that distinction.

### Changelogs

The design comes from one discussion of 26 November 2026 (9a2440331) and a review the next day.

- The owner started from one large file copied into every crate, then added that separate
  files were the only sensible shape for projects adopting the tools.
- The owner proposed grouping by version and crate. The session proposed category first and
  the owner found it “more actionnable”. The owner proposed labels in place of sections,
  package names in headings, and liked manifest order as a choice without a new option.
- The list of crates in the manifest had no stated reason at first. The owner supplied one
  later (ruling D13), and the draft reports it as an expectation.
- The owner took the second number for minor changes to be usual practice and kept it while
  asking for a discussion (ruling D14).
- 4a19ed2ec records the reviewer's trial with a misspelt heading that silently dropped a
  crate's entries. The baseline kept the rule and lost the failure. The draft opens with it.
- 23288cc6e and 34f30c55a refused line breaks. The second corrected the reason for a lone
  carriage return.
- The hosting address built from `repository` was proposed and dropped in discussion (b7a256222:
  docs/plans/milestones/per-crate-changelogs/README.md, “Losing alternatives”). It never shipped.

## Consolidation and redirects

| Retired subject | Destination | Reason |
| --- | --- | --- |
| model `assembled-path-taken-by-no-other-file` | model `assembled-changelog-location` | Someone choosing the path needs the refusals |
| model `assembled-crates-in-the-manifest-s-order` | model `assembled-changelog-layout` | The order is one part of the arrangement |
| check `preamble-links-only-the-declared-url` | check `category-order-in-preamble` | Both answer what the opening contains |
| check `message-judged-byte-for-byte` | check `a-commit-message-is-a-document` | One consequence of reading the recorded commit |
| check `no-range-judges-head-alone` | check `one-command-judges-messages-after-the-commit` | The default follows from when the command is run |
| check `historical-pin-read-not-compared` | check `every-commit-judged-by-the-tip-checker` | Another consequence of using today's checker |

Sites to change at the baseline.

- `assembled-path-taken-by-no-other-file` in check README.md:168, model
  src/changelogs/table.rs:233, src/manifest.rs:704, src/tree.rs:620 and
  docs/design/components.md:66.
- `assembled-crates-in-the-manifest-s-order` in model src/changelogs/render.rs:65 and
  table.rs:138, and query src/changelog.rs:229.
- `preamble-links-only-the-declared-url` in model src/changelogs/render.rs:23 and
  docs/design/versions-and-releases.md:312.
- `message-judged-byte-for-byte` in check README.md:466.
- `historical-pin-read-not-compared` in check docs/design/prose.md:181. The sibling walk draft
  of that file uses it at line 174.
- `no-range-judges-head-alone` has no caller outside CM.

Two saved search reports under docs/plans/history-commands/material/ also name retired
subjects. They are evidence and should stay as they are.

The remaining 22 identifiers are kept. `a-frozen-file-is-guarded-by-the-review` would be easier
to find in Check's plan documents, beside the subject on evidence in Model. Moving it within the
component changes no citation. I left it because that file belongs to another draft.

## What the drafts leave out on purpose

- The case of a version number too large to increase. `Version::successors` documents it.
- The refusal of empty, padded or repeated category names.
- Timings of the hook, and the ksh93 detail of the pipe trial. Both are cited above.
- The order of findings over a range, which
  `design@knowledge-architect@findings-ordered-where-collected` explains.

Direct reliances changed in these ways. CC `changelog-bump-check`, CC `changelog-include-check`
and three MC subjects now declare the findings about Cargo or CommonMark they depend on. The
subject on extension checks now relies on `a-commit-message-is-a-document`, since its argument
rests on reading the recorded tree and not on which checker runs.

## Open questions

1. **Changelogs under the single verdict.** The draft says a malformed entry need not stop
   exploration, because no identity or relation depends on it. This is inference consistent with
   `design@knowledge@validity-for-exploration`, and the owner has not been asked. References
   inside a changelog are ordinary references and would count.
2. **Commit trees under the single verdict.** `commits` leaves a message unjudged when the first
   three phases fail. A tree with an unresolved reliance still counts as readable today. Should
   judging a message wait for the full verdict? The parent tree is only used to look things up
   and is never judged, so it needs a separate answer.
3. **Range checks as a default** remain open in
   `issue@knowledge-architect@which-historical-checks-justify-their-cost`. The draft states the
   premise and settles nothing.
4. **Minor changes below 1.0** remain open in the existing issue.
5. **An empty restriction** in `[changelog.category-components]` admits a category nowhere. The
   existing issue covers it, and the draft does not mention it.
6. **Whether a changelog must be free of citations** depends on a separate glob. See
   `issue@check@a-changelog-crate-outside-the-citation-free-glob-may-cite`. The draft avoids
   promising it.

## Verification and limits

The drafts were placed over an export of the baseline and checked with a checker built from it.
The twelve scanned citations of retired subjects were the only findings. With the redirects
applied, the check passed. That shows references and structure are valid and says nothing about
the quality of the explanations.

No test suite or gate was run and no tracked file was changed. I read the discussion transcript
selectively, by searching for changelogs, commit checks and history. The owner's words about the
gate come from that transcript and not from a committed document. The shallow clone and unreadable
parent limits rest on the reproductions in their issues, which I did not repeat. The behaviour of
a commit adopting `legacy-records` was read in source and not tried. No cold reader has tried
these drafts.
