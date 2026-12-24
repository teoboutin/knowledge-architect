# Independent review: purposes and routes of citations, against historical guidance

Scope: `git diff a80c29244` on branch `engineering-knowledge` (uncommitted working tree).
Standards: `.knowledge-architect/handbook/methods/author.md` and `record.md`.
Historical sources compared: v0.12.0 `crates/agent-skills/docs/design/documents-point.md`
(`a-reference-claims-a-revisit`, `plain-text-exceptions`), v0.12.0 `project-configuration.md`
(`code-change-reads-its-record`), v0.12.0 `shipped-set.md` (`shipped-text-line-comments`), the v0.12.0
agent-skills issues on `%%` comments and on whether review asks if items are cited where they bear,
`crates/methodology/src/guidance/recording.txt` at 0f0fe26db, and the handbook text removed by this diff.

**The tree changed while I was reviewing.** At the start the diff touched 13 files. By 23:47 CET it
touched 15: the plan files had been added, `record.md` had gained "How can someone follow it?",
`implement.md` had gained a Rust example comment, and `investigate.md` and `author.md` had been
reworded. The findings below are judged against the 23:47 state. Finding 1 is narrower than it would
have been against the first state.

## Findings, most consequential first

### 1. Code citations outside Markdown and Rust are never read, and the writer cannot tell

**Where:** `implement.md` "Leave a route from the code to its reasons"; `record.md` "How can someone follow it?".

**What the increment teaches.** Put a citation in a code comment beside behaviour an editor could
simplify away. Let a test cite the same subject so that someone changing the policy can find it
through incoming references. The whole case for this, in `design@knowledge@citation-purpose` and
`design@methodology@code-change-reads-its-record`, is the reverse route through `cargo klarch show`.

**The problem.** The walk reads only `md` and `rs` (`LIVE_SUFFIXES` in `crates/model/src/walk.rs:208`).
`issue@model@references-are-read-in-markdown-and-rust-only` describes the result: a citation in any
other language is unchecked, `show` does not list it, and deleting or renaming its target leaves it
dangling with no finding. Neither the handbook nor the setup reference says which files are read. The
only hint is in `investigate.md`, aimed at the investigator: "the file lies outside the scan".
This repository has its own instance: the `testing` component's test files are excluded, so a test
comment there that follows the new advice is never indexed. `citation-purpose` notes this, but the
handbook does not.

**Concrete scenario.** An adopter with a Python importer follows `implement.md`. They write
`# See design@importer@missing-readings` above the empty-field guard, and a test comment that cites
the same subject. A year later someone revises the policy and runs `show` as "When the meaning
changes" instructs. Neither site appears. The guard and the test now protect the wrong behaviour,
and nothing reports it. If the subject is renamed, the check stays silent as well.

**Partly addressed already.** The 23:47 text adds: "If a change depends on reverse lookup finding a
particular use, look up the target with `cargo klarch show` and check for the source location." The
condition makes it read as an occasional extra step. Yet for a code or test comment the reverse
lookup is nearly the whole purpose. The sentence also gives no reason why the location might be
missing, so a writer who doesn't see it cannot tell whether they made a typo or chose a file the
tool never reads.

**What history offers.** The v0.12.0 `code-change-reads-its-record` relied on a route that works for
every language: `klarch show path@<anchor>@<file>` "lists for a file of any language". The new
`investigate.md` keeps that route for readers. The writer's side is missing: where code comments are
not read, the record can name the file with a `path@` citation, since a path citation in Markdown is
read whatever the file's language.

**Suggested direction.** After adding a citation in code or a test, check that `show` on the target
lists the new location. Say in a few words why it might not (only Markdown and Rust are read; walk
exclusions). Where the site cannot be read, name the file from the record with `path@…`. Finding 3
covers the limits of that fallback.

### 2. The handbook no longer teaches that an issue should cite the design or promise it strains

**Where:** `record.md` "What would disappear with this citation?" and "Track unfinished work".

**What was lost.** The v0.12.0 table in `a-reference-claims-a-revisit` had a row for this: an issue
names "the decision it strains, and the goal it threatens", so that "`show` on a decision lists what
is outstanding against it before it is reopened". This repository still follows the habit: 179 of
239 open-issue files cite a `design@`, `principle@`, `goal@` or `assumption@` entry. One example is
`issue@git@rev-parse-answers-none-for-every-git-failure`, which cites `design@git@failed-git-is-an-error`.

**What the increment teaches instead.** All of its issue examples point *at* an issue: a workaround
cites the issue (`implement.md`, `record.md` "Maintenance", the `How can someone follow it?` example,
and the 63b674506 history in `investigation-and-review.md`). The purposes table could cover the other
direction under Justification or Scrutiny, but no example shows it. "Track unfinished work" says
nothing about it. The investigation-and-review route table says that inspecting incoming references
to a design subject reveals "Implementations, instructions or workarounds". It does not mention
outstanding issues, which are exactly what this missing citation would make visible.

**Concrete scenario.** An adopter files a defect: "Import counts a gap as corrupt when the field
holds only whitespace". It describes the code path but does not cite the design on missing readings.
Later a designer extends that design and runs `show design@importer@missing-readings`, as both
`investigate.md` and "When the meaning changes" now teach. The defect does not appear, and the
extension builds on a premise the issue already showed was violated. `investigate.md` still says
"Check issues for known limits", but that is a search by words. The point of this increment is that
the cited route catches what a word search misses.

**Suggested direction.** Add one example to the purposes table or to "Track unfinished work": an
issue cites the design or promise it strains, so that someone about to reopen or extend that design
finds what is outstanding against it. The investigation-and-review route table could list "open
issues" among the things incoming references reveal.

### 3. The "Application" purpose reads as an invitation to list a subject's own users by hand

**Where:** `record.md` purposes table, row "Application | Which implementation and tests put this
rule into practice?".

**What was lost.** v0.12.0 had an explicit rule, with its reason: "An entry never lists what
references it. The inbound list is `show`'s to compute, and a hand-written one is stale at the next
reference written elsewhere." Today that survives only as a clause in a design subject
(`investigation-and-review.md`: "without anyone maintaining a second list of affected sites").
`implement.md` has a nearby but different warning, against citing at every caller.

**Why the new text can mislead.** The section opens: "At the passage you are writing, what would
someone struggle to find without the pointer?" Someone writing a design subject who reaches the
Application row can reasonably answer "the implementation and tests" and add `path@` citations to
them. Those citations resolve, so no check objects. But the next test that applies the rule, written
in another component, is not added. A reader who sees an apparently complete list in the subject then
has no reason to run `show`.

**This is not an argument against illustrative path citations** in designs. The increment itself
uses them well, for example `path@model@src/resolver.rs`. The concrete problem is a list that looks
complete.

**Suggested direction.** Add one sentence near the table. A rule's applications are found by placing
the citation at each application. The reader at the destination gets the list from `show`. A design
can still name an implementation to illustrate or explain, but should not present it as the
inventory.

### 4. The cue to re-check other passages that teach the same idea was dropped

**Where:** `author.md`, the new section "What could a later editor remove by mistake?".

**Removed text:** "When teaching one idea differently in several places, leave a maintenance comment
pointing to the reasoning they share. On a change of meaning, follow those references back to each
explanation and try the same situation against them again."

**What replaced it.** The new text keeps the first half: "When several passages apply the same
design, a pointer from each helps an editor starting at the design find them again." The second half
became "Try the situation against the edited chapter as the reader receives it", which is singular.
"When the meaning changes" in `record.md` covers a change to a cited *target*. It does not cover an
editor who changes what one *passage* teaches without touching the design. That editor is no longer
told to start at the design and re-try the other passages.

**Concrete instance in this increment.** The relation between a workaround and its issue is now
taught in three places, with slightly different readings:
- `implement.md`: "the issue that would prompt a fresh look at it";
- `investigation-and-review.md`, changed in this diff from "would make it obsolete": "the issue that prompted it";
- `record.md`, the Maintenance row.

The first two are linked through `design@methodology@code-change-reads-its-record`. An editor who
later reverses one of them, for example back to "would make it obsolete", is told to re-read only
their own chapter.

**Suggested direction.** Restore one sentence after the paragraph on pointers. If your edit changes
what the passage teaches, follow its comment to the design and try the same situation against the
other passages that cite it.

## Claims I traced and found accurate

- **63b674506** (on main). It added nesting to two levels and kept the angle brackets. The comment on
  `link_clause` in the resolver went from citing the closed issue to stating the depth limit. This
  matches both the plan and `investigation-and-review.md`.
- **`issue@git@rev-parse-answers-none-for-every-git-failure`.** It is cited from the definition
  (`crates/git/src/repository.rs:437`) and from the snapshot caller (`crates/git/src/snapshot.rs:76`),
  and also from `crates/git/src/lib.rs:47` and another issue. The issue body names `commits` in
  `crates/check/src/commands/history.rs`, which cites nothing. The design's wording ("from both")
  is not exhaustive, but it is not wrong.
- **`one_edition_from_independent_sources`** in `crates/methodology/src/handbook/tests.rs`. It checks
  fixture words in the assembled edition, as `instruction-delivery.md` says.
- **`issue@model@string-literals-in-code-may-not-need-reading-at-all`.** It records that excluding
  the testing component's files from the walk also leaves their comments unchecked. This supports
  the claim in `citation-purpose`.
- **The account of v0.12.0 `a-reference-claims-a-revisit` in `citation-purpose`.** It is fair: the
  rule aimed to compute consequences without a hand-kept list, and it dismissed other links as
  "decoration".
- **Cited SHAs in the changed designs.** 63b674506, 6c4ac13c5 and 0f0fe26db are all on main.
- **Commands.** `cargo klarch anchors` exists, and `show register@methodology@design` produces the
  inventory that the new `record.md` text describes.
- **`citation-purpose` incoming references.** They include the `record.md` source comment and
  `investigation-and-review.md`, so the reverse route the increment teaches works for its own
  instructions.

## Considered and not raised as findings

- **`%%` comments that restate a design's reason** (v0.12.0 issue
  `a-comment-line-may-copy-the-argument-of-the-head-it-cites`). The new `author.md` deliberately
  allows "the local reason when it would be easy to miss", and its example does restate one. The
  risk of drift is real but limited: the comment cites the design, and "When the meaning changes"
  sends the editor to incoming references. I found no concrete failure to report.
- **The cost of a citation.** The old rule weighed each citation against the repair it costs and the
  noise it adds. `record.md` now offers six purposes and says "one useful direction can be enough",
  with no cost side. `implement.md` and `investigation-and-review.md` keep the cost for callers
  ("could bury the exceptional case"), and `design@knowledge@direct-reliance` gives the writer a way
  to separate reliance from noise. I could not build a scenario where the missing sentence in
  `record.md` changes an outcome, so I am noting it rather than raising it.
- **Commit messages citing the entries they open, close or argue from.** The v0.12.0 table had this
  row. No handbook text carries it now. It falls outside "design, implementation, tests and
  instructions", so I am leaving it for the owner to place.
- **Review roles.** v0.12.0 had an open issue noting that review does not ask whether items are cited
  where they bear on code. Today the knowledge role asks about "missing reasons" and "callers still
  drawing conclusions that a change invalidated", which covers the most important case.

## Uncertainties and coverage

- **Owner attribution.** `instruction-delivery.md` says "The owner highlighted an asymmetry". The
  plan cites Q887–Q893, which I could not resolve: `cargo klarch journal search` needs a session
  family, and I did not pursue it. The plan also says the owner "raised a tempting response", namely
  tests that pin the wording, and the design explains why such tests fail without recording that the
  owner proposed them. I cannot confirm the wording of the attribution.
- **Branch SHA in the plan.** The plan text committed in a80c29244 has the heading "Try the route in
  the checkout at d87315e4f", and that commit is not on main. This is outside the increment, but it
  conflicts with the rule in `guide.md` if the plan survives integration.
- **What I did not do.** I ran no gates. I did not check whether the generated handbook matches its
  sources beyond comparing the four methods with their `%%` lines removed: the only differences were
  link prefixes. I did not read the rest of the plan, nor the methods this increment does not touch
  (design, plan, review), except to grep them for citation guidance.
- **Moving target.** Further edits after 23:47 may already address some of these findings.
