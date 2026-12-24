# Knowledge and correctness review of the Model and Check records

## What was reviewed

This review compares revision `a46f8d371` with revision `21926e269` of the
branch `knowledge-migration`. Line numbers refer to the second revision and
paths start at the repository root. The branch advanced by two commits during
the review. They change nothing under the Model, Check, Git or CLI
components, so the locators still hold there.

The subject is the new design record in `crates/knowledge/model/docs/design`
and `crates/knowledge/check/docs/design`, on Git inputs, ignored paths, prose,
phases, snapshots, the API, extensions, release and history, together with the
division of the register subjects into areas.

Every finding below comes from reading source, tests, records and commit
messages. I did not run the checker, build, test, stage or commit anything.
Where a finding predicts behaviour, the text says that it was not reproduced
and gives a trial that would settle it.

## Overall judgement

The new record is accurate in nearly all the claims I compared with the code,
and the division of the registers loses no material reasoning that I could
find. Three findings deserve a correction or a decision before integration.
The others are small. One stated preference of the owner is also missing from
the places where the owner or a later contributor would look for it.

| | Finding | Kind | Weight |
| --- | --- | --- | --- |
| 1 | The staged check takes a fourth answer from disk | Incomplete claim | Material |
| 2 | The recommended command selects several commits at a merge | Wrong general claim, lost caveat | Material |
| 3 | An unstaged replacement by a symbolic link appears to be followed | Record and code disagree | Material, not reproduced |
| 4 | The owner's preference about Rust extensions is not surfaced | Knowledge at risk | Worth raising with the owner |
| 5 | A public comment contradicts the corrected version check | Stale comment | Low |
| 6 | Two extensions can claim one path | Promise wider than the code | Low |
| 7 | An obsolete reason is kept for old register listings | Stale reason | Low |
| 8 | The table of extension purposes omits two callers | Incomplete table | Low |

## Findings

### 1. The staged check takes a fourth answer from disk

`design@check@staged-tree-source` says that “Three answers still come from
outside the staged tree” and lists the version pin, the ignored target of a
path citation, and the private paths
(`crates/knowledge/check/docs/design/git-and-the-walk.md:32`).

There is a fourth. For the index, the loader calls `tracked_and_ignored`
(`crates/knowledge/check/src/commands/history/tree.rs:548`). That function
runs `git ls-files --cached --ignored --exclude-standard`
(`crates/git/src/listing.rs:266`). The list of files comes from the index and
the ignore patterns come from the `.gitignore` files on disk.

Consider a contributor who stages a new `.gitignore` line covering a tracked
document, then removes that line from the copy on disk. By reading,
`check --staged` reports nothing, while `check` in a clean checkout of the
resulting commit stops at phase 2. In the reverse case an unstaged line
produces a finding about a contradiction the commit will not contain.

`design@model@tracked-and-ignored-is-a-finding` adds to the impression that
the question is fully settled by the index. It says that the question
“concerns the index, so `check` and `check --staged` ask it”
(`crates/knowledge/model/docs/design/git-and-the-walk.md:290` and following).

The earlier record omitted this case too, so the migration did not lose it. The
closed count makes the omission more misleading than an open list would be.
The advice that follows the table, to check from a clean checkout after
committing part of a change to the ignore rules, is right and covers the case.

A row in the table and a changed count would repair the record. Whether the
code should read the staged patterns is a separate question.

A trial would stage the line, restore the disk copy, and compare
`check --staged` with `check` in a clean checkout.

### 2. The recommended command selects several commits at a merge

`design@check@check-judges-no-given-commit` answers the question of how to
check one particular commit with `cargo klarch commits <rev>~1..<rev>` and
concludes that “The range already selects a single commit”
(`crates/knowledge/check/docs/design/git-and-the-walk.md:97` to `:114`).

This is false for a merge commit. The range is handed unchanged to
`git rev-list --reverse --topo-order` (`crates/git/src/history.rs:89`). For a
merge, `<rev>~1..<rev>` contains the merge and every commit that arrived from
the merged side. The reader asked about one commit and can receive a failure
that belongs to another.

The earlier record knew this. At `a46f8d371`,
`crates/knowledge/check/docs/design/commit-messages.md:82` says that at a merge
commit `HEAD~1..HEAD` lists the merged side's commits. The new text keeps only
that HEAD “stands for a single commit even after a merge”
(`crates/knowledge/check/docs/design/commit-messages.md:135`). It no longer says
what the range form does, and the other subject now claims the opposite.

This repository has linear history, so it will not meet the case itself.
Projects that adopt the tool may use merges.

The statement also supports the argument that `check` needs no option for one
commit. That argument should be reconsidered with the exception in view. A
minimal repair restores the caveat. `<rev>^!` is a Git form that excludes all
parents of a commit, and might serve merges and first commits alike. I did not
try it through `commits`, so test it before recommending it.

### 3. An unstaged replacement by a symbolic link appears to be followed

`design@model@links-are-no-documents` says that an entry is classified before
any bytes are read, and that “A symbolic link is a finding in the working tree
and in a commit alike”
(`crates/knowledge/model/docs/design/git-and-the-walk.md:226` to `:239`).

The first half describes the code. `entries` takes the kind of a tracked file
from the mode in the index and examines the disk only for untracked files
(`crates/git/src/listing.rs:189` to `:211`). The second half does not follow
from it. Suppose `notes.md` is tracked as a regular file, and a contributor
replaces it on disk with a link and does not stage the change. The index still
says regular file. `Model::build` then opens the path with `read_to_string`,
which follows links (`crates/knowledge/model/src/model.rs:291`). `survey` uses
`metadata`, which follows links too (`crates/knowledge/model/src/survey.rs:112`).

By reading, `check` therefore judges the text of the link's target as if it
were the document and gives no finding about the link. That is the outcome the
subject sets out to prevent. It lasts until the change is staged.

I did not reproduce this. The existing issue
`issue@check@a-linked-manifest-splits-the-readers` covers the manifest and not
this case. The test at
`crates/testing/tests/check_outcome/check_phases.rs:202` states the general
claim for a link at a walked name. I found no test of a tracked regular
file replaced on disk.

A trial would commit a regular document in a mock project, replace it with a
link without staging, and run `check`. If it confirms the reading, either the
code should examine tracked entries on disk or the record should state the
limit and an issue should hold the defect.

### 4. The owner's preference about Rust extensions is not surfaced

The API survey records that the owner said they would rather remove the
Rust extension capability in the long term, and later connected this with
distributing an installed executable
(`docs/plans/engineering-knowledge/material/migration/api.md:208` to `:219`).
The survey is careful to call this a preference with no decision behind it. It
leaves the preference out of the drafts and says that
`issue@knowledge-architect@distribution-without-rust-extensions` holds the
question.

That issue holds the question and not the preference. It says the owner
identified Thaum's verbatim checks as the current reason for extensions, and
asks whether an installation could replace embedding “for most projects”
(`docs/open-issues/distribution-without-rust-extensions.md`). The owner's
report has a section on extension boundaries that does not mention it either
(`docs/plans/engineering-knowledge/migration-report.md:176`). Plan material is
not treated as current guidance, so a contributor about to widen the extension
interface has no route to this statement.

I suggest confirming the statement with the owner and then adding it to the
issue as a preference. The design should continue to describe present use.

The same survey notes that `Report` can be constructed publicly although the
earlier record intended otherwise. The owner's report does not mention this,
and it could be raised at the same time.

### 5. A public comment contradicts the corrected version check

`design@check@installed-binary-version-check` now says correctly that one
entry point compares versions before it dispatches
(`crates/knowledge/check/docs/design/prose.md:143`). The code agrees, in
`crates/cli/src/cli/dispatch.rs:37` to `:71` and, for calls through MCP, in
`crates/cli/src/cli/workflow/server.rs:112`.

The comment on `refuse_another_version` still says “Each binary that
dispatches a command of the checker calls it in its `main`”
(`crates/knowledge/check/src/commands/mod.rs:160`). It cites the corrected
subject, and `cli` exports the function again for authors of extensions. An
author who follows it adds a needless call and learns the wrong model.

Two comments in Model name `check::uncovered`, which no longer exists as a function
(`crates/knowledge/model/src/survey.rs:243` and
`crates/knowledge/model/src/source/mod.rs:364`). The migration survey had
noticed this kind of leftover, and I found no issue tracking it.

### 6. Two extensions can claim one path

`design@check@one-list-of-generated-files` says of a generated path “Refuse a
path that two of them claim”
(`crates/knowledge/check/docs/design/generated-files-and-fixes.md:36`).

Guards exist between the handbook and other generators, between the
collections and other generators, and between the assembled changelog and an
extension. I found none between two extensions. Their contributions are
appended to one list with no comparison
(`crates/knowledge/model/src/contribution.rs:32` and
`crates/knowledge/model/src/manifest.rs:844` to `:852`).

If two extensions give different texts for one path, `admitted` compares each
write with the first listed text and refuses the second as bytes “other than
those its generator computes”
(`crates/knowledge/check/src/commands/apply.rs:116` to `:172`). The write is
stopped, and the message does not name the conflict. Only one project with an
extension is known, so the practical risk is small. Either state the limit
in the record or refuse the duplicate when contributions are recorded.

### 7. An obsolete reason is kept for old register listings

The table of refused paths in `design@model@assembled-changelog-location` puts
“an old register listing” beside a file generated by an extension and says
“Each writer would undo the other”
(`crates/knowledge/model/docs/design/changelogs.md:276`).

Nothing writes these listings any more, as
`design@model@a-file-register-index-is-rows` explains. The refusal is still in
the code. A reason that fits the present is that the path is
reserved, stays out of the walk, and can be removed by migration. The comment
above the check has the same defect
(`crates/knowledge/model/src/tree.rs:604` and following). Someone relying on
the stated reason could remove a refusal that still protects a file.

### 8. The table of extension purposes omits two callers

The table in `design@check@an-extension-reads-a-snapshot` pairs a checkout and
the purpose `Index` with `generate` alone
(`crates/knowledge/check/docs/design/extensions-and-api.md:133`). By reading,
`check --fix` also prepares the checkout for that purpose when it builds the
list of generated files, and `generate --staged` does so to warn about the
working copy. An author who counts on one preparation for each tree would be
surprised. Adding both callers to the table is enough.

## What withstood the review

**Citations.** A script over the exported revision collected every citation of
a Model or Check design subject outside plan material. Each one resolves to a
defined subject. This says nothing about whether the cited subject supports
the sentence, which I judged only for passages discussed here or listed below.

**Walk and ignored paths.** The glob dialect, the refused names, the rows of
`[walk]`, the kinds of unreadable file, the depth limit of 512 and the binary
probe of 8000 bytes match the code.

**Prose.** The rules on string literals, bindings, call arguments and macros
match the Rust reader and its tests. The parser can fail to start and return
an empty result with no trouble recorded. The record acknowledges this in
`issue@model@parser-startup`.

**Phases and results.** The order of the phases, the stop after the first
phase with a finding, the point at which extensions are prepared, the order of
findings and the exit codes match.

**Snapshots and extensions.** The behaviour of `read`, `holds` and the object
identifiers matches. The extension trait has no default methods, as claimed.

**Changelogs and releases.** The table of version steps, the grouping of
crates released together, the reading of included and excluded files, and the
refusals for the assembled changelog match, apart from the reason in finding 7.

**Writing generated files.** The protected paths, the refusal of links and
hard links, the publication order and the final removal of retired pages match.

**History.** Reading an old tree, looking up its parent, judging every commit
with the current checker and scanning for identifiers of branch commits match.

**Attribution to earlier work.** I compared several historical claims with the
commit messages they rest on. Commits `18abdce02`, `d3197be07`, `9be9bdb00`,
`7441314e6`, `de820a4f8` and `c963ef812` support the figures and the owner's
decisions attributed to them.

**Division of the registers.** Model now separates homes, subjects and
adoption. Check separates files, structure and conversion. The old subject
identities and area citations are kept, and each map tells a reader where to
go. The merged subjects on option files and frontmatter keep their reasons.
The new account of phases is shorter than the old one. It no longer lists
everything phase 2 examines, or says outright that `id` and `new-component`
refuse with exit code 2. The code still shows both, and I do not count this as
a material loss.

## Limits

- No behaviour was observed. Findings 1, 3, 6 and 8 are predictions from
  source, and finding 2 rests on the documented meaning of a Git range.
- I read the source from Linux. Claims about Windows were compared with the
  code only.
- I read no session transcript. Statements attributed to the owner were checked
  against commit messages where one exists, and otherwise rest on the survey
  that reports them. Finding 4 is in the second group.
- The present source of thaum was unavailable, so claims about its use of
  extensions and citations were not checked.
- I did not trace the origin of the figures 598 of 643, 206 of 218, 18 of 100,
  13 of 16 and 0.07 seconds.
- Part of the earlier Model register document was seen only in part, and the
  surveys on registers and on assembly were only skimmed. A small loss in the
  division of the registers could have escaped me.
- Anchors, paths and links, entities and headings, reference lints, plan
  documents and the direction of citations lie outside the assignment and were
  not reviewed in depth.
