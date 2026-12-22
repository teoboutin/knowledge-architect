# Independent review of the migrated Model and Check design

Reviewed revision `d961b9ec2`. Earlier intent was read at the merge base
`fecf832ea`. Line numbers refer to `d961b9ec2` unless a passage says otherwise.
The branch kept moving during the review, so each finding also says what
revision `f0ffcbc44` does about it. Short paths below start from
crates/knowledge.

## Conclusion

The migrated account is largely accurate and easier to use than the text it
replaces. I compared most of its operational claims with the source and they
hold. Four claims could lead a contributor to a wrong decision.

1. The historical Claude reading is kept for old commits which, in every case
   I ran from this repository, stop before most of it is used.
2. Exit code 2 is presented as an untouched tree, but a write that fails
   midway can damage a file and still return 2.
3. A project register is said to exempt no document. A register of shape
   `subject` exempts everything under its material directories.
4. One subject said that a generated file depends only on the walked tree,
   against the rest of the area. The later revision repairs this.

Findings 1 to 3 remain open at `f0ffcbc44`.

## 1. The historical Claude reading is justified by commits it mostly cannot serve

**Importance.** High for the design, low for daily use. This explanation
decides whether a sizeable compatibility path stays, and it gives the owner a
retirement condition that rests on a use I could not reproduce.

**What the design says.** Check's `installed-files-outside-the-walk`
(check/docs/design/agent-configuration.md:272) says the rules remain because
`commits` can examine a branch that began before its project migrated. Model's
`harness-kinds` (model/docs/design/agent-configuration.md:40) says a citation in
an old commit with the Claude files installed resolves against that commit's
files. `installed-entities-from-the-tree` (same file, line 57) opens with two
such commits, both sound, and line 111 ties retirement to projects whose ranges
reach back before migration. `harness-kinds-cited-without-anchor` and
`section-homes-carry-slugs` (model/docs/design/reference-lints.md:240 and 274)
depend on the same premise.

**What happens.** Version 0.12.0 kept design in one `docs/design.md` with
level-three entries. Today's reader reports that file as a retired shape in
phase 2, even with `legacy-records`. The migrated text says so itself in
`design-layout-migration` (check/docs/design/registers.md:198, and the statement
at line 216 onwards). A tree that stops there never reaches the phase 4 checks
that resolve citations in its documents or look at private files.

I ran an existing build of `klarch commits` over single commits of this
repository, without changing any Git state.

| Commit | Result |
| --- | --- |
| Tag `v0.12.0` | Failed in phase 1, on this repository's branch SHA option without a project base |
| `15fed8f90` | Stopped in phase 2 with 21 findings |
| `e016a756f` | Stopped in phase 2 with 20 findings |
| `6c7bfbc09` | Stopped in phase 2 with 14 findings |
| `f606860c2` | Stopped in phase 2 with 14 findings |
| `a5d0b42f0`, which introduced the managed entry point | Stopped in phase 2 with 21 findings |
| `87c2ba9cc`, which introduced nested design subjects | Passed |

The first phase 2 finding shown was the retired design file. The managed entry
point arrived before nested subjects, so I found no commit on this
repository's main line of development that combines the old installation with the
current design layout.

**Why the tests do not show it.** `tiny_project_serving_claude`
(crates/testing/tests/support/fixtures.rs:376) builds a new project, runs
`generate`, then adds Claude files and `legacy-records`. That hybrid passes the
early phases. The tests in crates/testing/tests/legacy_installation.rs establish
the behaviour of the hybrid and say nothing about a tree made by 0.12.0.

**What may still use it.** From the code, a pre-migration parent can help judge
the message of the first migrated commit, through the `UpgradeParent` depth in
check/src/commands/history.rs:412 onwards. I did not run that case.

**Limits.** The commits are a sample from one repository. An adopter could have
converted its design by hand while keeping the installed files. I know of no
such project.

**Suggested action.** State the uses that can be reached, namely a hand-converted
hybrid and possibly the message of the migration commit. Then ask the owner
whether these justify the code, and record the answer with
`issue@model@retiring-legacy-records`. A test built from a real 0.12.0 tree would
settle the rest. The third open question in the migration's assembly notes
should carry this evidence, since it currently treats the use as real.

**At `f0ffcbc44`.** The passages are unchanged.

## 2. Exit code 2 can follow a damaged file, which then blocks its own repair

**Importance.** Medium. It needs a write that fails midway, such as a full disk.
The design uses that very example.

**What the design says.** `fix-exit-code-after-a-write`
(check/docs/design/generated-files-and-fixes.md:380) says exit 2 promises that
the command left the tree alone, and that `generate` and `check --fix` return 2
while they have written nothing.

**What the code does.** `into_working_tree` in check/src/commands/apply.rs:238
replaces handbook pages and AGENTS.md through a temporary file and a rename.
Every other output uses `std::fs::write` at line 256, which truncates the
destination before writing. That covers extension files, the assembled changelog
and the collections of principles and assumptions. A path joins the completed
list only after its write succeeds, at line 263. `generated_list` in
check/src/commands/history/tree.rs:1013 puts these outputs before the handbook,
so an interrupted first write can leave a truncated file, an empty list of
completed changes and exit code 2.

The damage then prevents recovery. `collections` in
check/src/check/generated.rs:28 refuses an existing file whose first line is not
the generated notice, and an empty file has no first line. The refusal says the
file is not a generated reading copy and asks for authored guidance to be
preserved. The changelog has a similar guard in
model/src/changelogs/refusal.rs:57. Someone must move the file aside or
restore it before `generate` works again. If the notice survived the truncation,
running the command again is enough.

**Evidence and limits.** I read the code and did not reproduce a full disk. The
tests I found refuse the opening of the file and do not interrupt a write. The
assembly notes mark the promise as real after a trial with a read-only file,
which has the same limit.

**Suggested action.** Use the existing atomic replacement for every generated
file. That would make the promise true and remove the blocked recovery. Until
then, tell the reader that the file named in the error may be incomplete.

**At `f0ffcbc44`.** The text now ties exit 1 to completed changes and separates
output errors, which is more accurate. It tells the reader to look for completed
changes before the diagnostic, but does not say that the failed file may be
damaged. The writing code is unchanged.

## 3. A project register can take documents out of the check

**Importance.** Medium. This subject answers what a pass covers, and other
design records and source comments cite it.

**What the design says.** `the-regime-has-no-opt-out`
(check/docs/design/run-model.md:63) says at line 96 that a declared register adds
obligations and removes none, and at line 99 that it cannot exempt a document
from anything. Its list of what lies outside the check, from line 88, names a
plan's supporting material but no register's.

**What the code does.** `Anchors::subject_material` (model/src/entity.rs:678)
selects files below a directory named `material` in the home of every register of
shape `subject`, including those a project declares. The model removes them from
the walk at model/src/model.rs:279, and historical trees do the same at
check/src/commands/history/tree.rs:409. Declaring such a register over a
directory that already contains a material directory therefore stops the checker
reading those files.

Archived discussion excerpts under .knowledge-architect/history are also left
out, through `historical_excerpt` in the same two places, and the list omits them.

**Evidence and limits.** Established by reading. The exclusion looks deliberate
and useful, since evidence should be kept as found. The explanation is wrong,
and I see no reason to change the behaviour.

**Suggested action.** Say that a subject register reserves its material
directories for evidence that is not checked, and list this beside plan material
and archived excerpts. Point to one shared account of the exclusions so that the
lists cannot drift apart again.

**At `f0ffcbc44`.** The rewritten table still says that a register brings new
obligations and that everything else still applies (line 100). The section on
exclusions belonging to the layout (line 103) still names plan material only. Model's
account of the walk now lists archived excerpts, but not the material of subject
registers.

## 4. One subject contradicted the account of generated files

**Importance.** Medium at the reviewed revision, repaired since.

`generated-files-are-pure` (check/docs/design/run-model.md:176) says that a
generated file's content is a function of the walked tree. It adds that a
generator using anything else would make the check report a file stale that
nobody had changed. The handbook does this by design. Its pages combine project
additions with methods shipped in the binary, so an upgrade makes them stale.
The opening of the generated files area, `only-check-compares-installed-files`
and `finding-names-the-repair` all say so.

The error mattered because `generated-files-regenerated-through-a-hook` in
crates/history/docs/design/general/the-tree-changing-rewrites.md:141 declares its
reliance on the subject. A reader could have concluded that regenerating the
handbook for an old commit was safe.

At `f0ffcbc44` the subject names both inputs, the project's files and the tool's
version, and explains why history rewrites leave the handbook alone. No further
change is needed.

## Smaller corrections

These come from reading the code. None blocks the migration.

**A commit that stops in phase 1 is not scanned for branch SHAs.**
`a-writer-refuses-over-an-incomplete-model` (check/docs/design/run-phases.md:70)
says the scan can still proceed when a commit's tree stops early. The guard at
check/src/commands/history.rs:374 excludes phase 1, because the manifest that
enables the option did not resolve. `branch-shas-are-refused`
(check/docs/design/commit-messages.md:217) states this correctly. Limit the claim
to phases 2 and 3. It is unchanged at `f0ffcbc44`.

**A refused declaration is not always treated as absent.**
`a-wrong-declaration-is-a-finding` (model/docs/design/registers.md:75) says a
refused register is no register. In model/src/manifest/registers.rs, from line
465, an unknown scope becomes opt-in and an unknown shape becomes a file
register, while the register stays. The retired `directory` shape is dropped. A
caller that ignores complaints can therefore receive an altered register as
well as an incomplete project. The run itself stops in phase 1, so users of
`check` are unaffected. The heading survives in the later registers/homes.md.

**Only the root ignore file is protected from extensions.** `fix-scope`
(check/docs/design/generated-files-and-fixes.md:330) says the ignore rules are
never outputs. `admitted` in check/src/commands/apply.rs:116 compares paths from
the project root, so it refuses `.gitignore` and would admit
`data/.gitignore` if an extension declared it. The earlier text said root ignore
rules. Restore that word, or decide that nested files deserve the same
protection. It is unchanged at `f0ffcbc44`.

**The refused README covers more registers than stated.**
`path-to-a-home-is-reported` (model/docs/design/paths-and-links.md:391) mentions
the README of a design or grounding collection. The code from
model/src/entity.rs:709 also recognises the README of a heading register kept as
a directory, such as the goals, and that of any project register of shape
`subject`.

## Lost reasoning and provenance

The earlier check/docs/design/paths-and-links.md, lines 25 to 40 at `fecf832ea`,
gave evidence for answering unanchored paths from the file listing alone, without
asking Git about ignore rules. A synthetic tree of 60 components and 20 000
distinct spans took about nine seconds when Git was asked and about half a second
when it was not. The text also named the commit whose message holds the deciding
census, "Report an unanchored path or a retired slug form only where it names
something of this project", and said what result would reopen the choice.

The migrated paths-and-links pages carry neither the measurement nor the pointer.
The behaviour is still explained, but someone tempted to consult the ignore rules
would have to rediscover the cost. Restore the measurement, the commit title and
the reopening condition in one sentence or two. A grounding entry would suit them
if other choices use the same evidence.

The earlier Model page also recorded a census of 75 spans behind the reserved
meaning of the at sign. Its loss matters less, since the current text gives
the reason without the count.

## What I checked and found accurate

- The producers of each phase, the stop between phases and the order of findings.
- Homes of heading, file, subject and plan registers, issue structure and groups.
- Plan layout, named items and the position rules for plan material.
- Citation resolution, planned paths, ignored targets and links that climb out of
  a README.
- The order in which handbook pages are published, removal of retired pages and
  refusal of fixes beside a partial commit.
- Private file rules, line ending comparison and recognition of the managed
  introduction.
- The migration inventory, and the fact that `commits` compares collections but
  not handbook pages.

I also compared the old and new lists of subjects. Apart from the points above,
the removed subjects I examined kept their main reasons in the subject that
absorbed them. The migration correctly removed an old claim that splitting the plans
directory rewrites no citation.

## Limits

I ran `klarch commits` on the commits listed in finding 1. I ran no gate, test,
build or new trial project. Findings 2 and 3 and the smaller corrections rest on
source reading. I did not examine Model's crate interface and anchor areas in
depth, nor follow every redirected citation. My comparison with `f0ffcbc44`
covers only the passages named here and is not a review of the later changes.
