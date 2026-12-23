# Recover the reasoning in the rest of our record

Our own record still uses `legacy-records`. `cargo klarch migration` lists 294
design subjects with no internal heading, in twelve components. The
`knowledge` component and the four below it were migrated in depth already.
This plan does the same for the rest before we release 0.13. The owner wants to
"smoke test seriously on real work inside this project" first, "which only makes
sense under the nominal case of an already migrated record".

Adding headings would pass the check and leave the old text in place. The
aim is that someone who changes a component can find out which problem a
choice answers, whether it still holds and how we know.

The questions below refer to the exchange with the owner of 23 December 2026.

## Why not trust the current text?

The owner warned that the rules of version 0.12 "had a tendency to promote
manufacturing arguments and relationships between design records" (Q1484). We then
found a rule that explains it, in the decision-recording skill at that tag.
When "no argument for it, no rival and no cost" stood behind a decision, "such as a
default approved in a batch", it said to "search for the arguments for and
against it, its costs and its rivals, and record what the search finds". Equal
rivals went to the owner as a tie. So a choice recorded as the owner's ranking
can be a real one.

The design of the twelve components says "rival" 213 times. The `knowledge`
components, already recovered, say it 6 times in about as many subjects. The number of
declared reliances tells less, 292 against 162.

| Source | What it can establish |
| --- | --- |
| The owner's own words, with the question they answered | What was wanted, and what stayed open |
| An incident, or a measurement with its conditions | That a problem is real, or was then |
| Code and tests today | What happens now. Not why. |
| A record, plan or commit message written by an agent under the old rules | A lead. Finding the same argument twice confirms nothing, since one agent may have copied another. |

- Start from the first three. Open the current record afterwards, to find
  what the search missed.
- Drop an argument nobody can support. Do not reword it. If a choice matters
  and nobody weighed it, say that.
- Take out every `relies-on` and add back those where a change to one text
  would make us reconsider the other.
- A decision can be sound with a bad argument beside it. Dropping the argument
  is no reason to change the code. If the choice itself looks wrong, bring it
  to the owner or open an issue.
- Do not attribute a new argument to earlier contributors.

### Tests can come from the old rules too

Version 0.12 defined work as a list of claims, "each with the test that could
refute it". The test had to be seen failing first, or to have a mutation on
record that it catches. That can produce a test for a claim nobody needed. The
owner suspects some of ours are like that, and asked us to judge the relevance
of those we meet.

- Which realistic mistake would this test expose, and who would notice it?
  Does another test expose it already?
- Take a test as evidence of a real problem only when something else supports
  it, such as an incident or a repair.
- Remove a test that pins an incidental detail, or a case nobody can reach.
  Say in the commit what it checked and why that does not matter. A test that
  only looks odd may guard an old defect, so look at why it was added first.
- A comment that lists exact source edits goes stale. Keep the reason the
  test exists, and drop the recipe unless someone will repeat it.

This concerns tests met on the way. It is no survey of all of them.

## How to do one part

1. An investigator recovers the history: what went wrong, what the owner
   asked, what was tried. Another follows today's behaviour through code, tests
   and use. Neither sees the other's report.
2. The main session compares the two with the current record, then writes. It
   groups by the questions a reader brings. It merges or drops subjects whose
   problem is gone.
3. A fresh reader checks what was lost, what is unsupported and whether a
   contributor finds the answers from the title alone. The reader gets the old
   text and the evidence, not our reasons.
4. Reports are saved under `material/` as they arrive.
5. [What we learned from doing it](process-notes.md) gets a note while the
   observation is fresh.

`plan@plans@engineering-knowledge` holds two documents on how the knowledge
components were recovered. Its migration-method.md describes the approach in
more detail and its migration-report.md says what misled us.
Follow the argument at a place that cites a changed subject. A citation can
resolve after the conclusion it supported has been reversed.

Include the grounding, issues, README files and code comments of a component
in its part. Correct a false statement when the evidence settles it.

## In which order?

| Part | Subjects | Note |
| --- | ---: | --- |
| Pilot, first stage: how do our Git tools avoid losing someone's work? | across three components | The owner reads the result before the second stage (Q1490). |
| Pilot, second stage: the rest of `git`, `history` and `worktree-pool` | 86 with the first stage | |
| The project root | 106 | Other components cite its reasoning. Its shared arguments were often repeated below. |
| `transcript` | 30 | |
| `gates`, `mutate`, `xtask` | 42 | |
| `create`, `cli`, `cargo-reader`, `testing` | 30 | |

Counts are those of `cargo klarch migration` when this plan was written. The
last migration also left ten root issues to reclassify. Section 7 of
material/migration/roots.md in `plan@plans@engineering-knowledge` lists them. Take
them with the root.

### Version control

`version-control` holds what the three Git tools need to know together (Q1488,
Q1489). What Git does goes in its grounding, not in its design. A problem
several tools face goes in its design. Move a measurement of Git out of a design
argument when someone else could use it, and cite it from there. `gates`, `cli` and
`check` hold a few too.

The root already answers part of the pilot's first question, in
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`. It covers
every tool that writes in a project, and its principle stays there. The parent explains
what is particular to Git, such as commits no ref reaches. Do not write a second
account.

Two commands of `history` are still to be written, in
`plan@plans@history-commands`. The owner will give them to a fresh session as
the first test on real work (Q1487). Recover what exists, and leave
the design of those two commands alone, so that the test starts from nothing
already solved.

## The branch

The move under `version-control` and this plan merge first. The long-lived branch
starts after that.

- **`legacy-records` is off from the first commit** (Q1486). `check` then fails
  until the end and lists the 294 subjects without an internal heading. It goes on
  to judge everything else, and `show` and `generate` work. That needed a change
  to the checker first (Q1491). The owner sees it as right in the long
  term too, since a missing heading "is far from a significant structural issue".
- **At the merge the branch becomes one commit per part** (Q1492), so that each
  can be read on its own. Skip the `commits` check while working and run it on the final
  commits. For consumer projects the owner recommends ignoring that check
  on the branch and squashing. In the owner's words, quality of documentation and
  readability of commits "takes priority regarding any kind of rigid rule that we
  have", and a rule that prevents it should be questioned.
- Keep other work on main small meanwhile.
- A squash erases what was added and deleted inside the branch. Keep this plan
  and its reports in the tree at the merge, and retire them later.
- Before the changelog recommends this, try a squashed migration on a tool
  without the mode. `commits` reads the parent of a migrated commit with old
  definitions, and that code would be gone. See
  `issue@model@retiring-legacy-records`.

## What comes after?

1. Remove `legacy-records`. We proposed to do it here, so that the tests below
   run on a project in full order. The owner is considering it and has not
   settled it (Q1480).
2. Take the remaining items of `plan@plans@engineering-knowledge`.
3. The owner runs the first test, on the two history commands, once
   everything else is mostly ready for the release (Q1487). It asks whether agents
   behave as the owner expects on a new feature in a conformant project, from design
   through planning and implementation to review. The owner plans more tests on other
   subjects "later on", and has not tied them to the release.
4. Pass on what we learned, as below.
5. Release 0.13, once the owner authorises it.

### What must reach migrating projects before the release

The owner requires that the lessons on manufactured records and tests reach
migrating projects properly at the release, with the reason they exist.
The release waits for this. A project that converts its files without them
keeps the invented arguments and gives them a current look.

| Where | What it has to do | State |
| --- | --- | --- |
| The changelog of `methodology`, first entry under Migration | Say what the old rules asked for, what that produced and how to judge a record or a test | Drafted. Revise it with what the pilot and the other parts show. |
| The changelog, on how to run the migration | A long-lived branch, `commits` ignored on it, a squash at the end, and reading old rejected designs and tripwires before deleting them | Waits for our own trial |
| The handbook, in setup under upgrading and in recovering knowledge from history | Teach the technique to someone who meets old records later, after the upgrade | To write from the process notes |
| An example from our own record | Show one argument that had no support, how we found out and what replaced it | Choose one from the pilot |

Give these to a cold reader who plays a project on 0.12 and has never seen
this plan. Ask what they would do with one of their own records and one test.

## Progress

The crates have moved under `version-control`, and the two pages on Git's
documentation are one. A [general reader](material/review/setup-general.md)
and a [transcript reader](material/review/setup-transcript.md) examined that and
this plan. Both found what Q1491 describes. They also corrected counts, the account
of the old rule and a test that could still pass with nothing read.

A missing heading now fails `check` without hiding anything else (Q1491). A
[reader](material/review/missing-headings.md) found that old rejected and tripwire
entries still do, and that tests had stopped covering registers other than design.

Three defects the investigators met in the Git tools were repaired first. A
[correctness reader](material/review/git-tool-defects.md) found that the first
repair locked a slot out of its own pool, and that one message told an agent to change
another agent's checkout.

The owner made a principle of putting quality before a rigid rule, as
`principle@rules-serve-quality`. A [foundations reader](material/review/rules-principle.md)
found that its first account of 0.12 claimed more than we had shown.

The branch exists and `legacy-records` is off on it.

Two investigators prepared the first stage of the pilot. One recovered
[how the protections came about](material/version-control/loss-history.md), and the
other tried [what the tools do today](material/version-control/loss-today.md).
Neither saw the other's report. The scripts and logs that the second one names were
not kept. It read the tools before the three repairs above.
