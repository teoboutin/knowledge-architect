# Recover the reasoning in the rest of our record

Our own record still uses `legacy-records`. `cargo klarch migration` lists 294
design subjects with no internal heading, in twelve components. The
`knowledge` component and the four below it were migrated in depth already.
This plan does the same for the rest before we release 0.13, so that agents
working here meet a record in the shape we ask of others.

Adding headings would pass the check and leave the old text in place. The
aim is that someone who changes a component can find out which problem a
choice answers, whether it still holds and how we know.

The questions below refer to the exchange with the owner of 23 December 2026.

## Why not trust the current text?

Version 0.12 asked for arguments that nobody had made. When "no argument for it,
no rival and no cost" stood behind a decision, its recording skill said to
"search for the arguments for and against it" and to "record what the search
finds". The owner has seen the same habit produce relationships between
records (Q1484). The twelve components mention a rival about 200 times and
declare 280 reliances.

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
| The project root | 107 | Other components cite its reasoning. Its shared arguments were often repeated below. |
| `transcript` | 30 | |
| `gates`, `mutate`, `xtask` | 42 | |
| `create`, `cli`, `cargo-reader`, `testing` | 30 | |

Counts are those of `cargo klarch migration` when this plan was written. The
last migration also left ten root issues to reclassify. Section 7 of
material/migration/roots.md in that same plan lists them. Take them with the root.

### Version control

`version-control` holds what the three Git tools need to know together (Q1488,
Q1489). What Git does goes in its grounding, not in its design. A problem
several tools face goes in its design. Move a measurement of Git out of a design
argument when someone else could use it, and cite it from there.

Two commands of `history` are still to be written, in
`plan@plans@history-commands`. The owner will give them to a fresh session as
the first test on real work (Q1487). Recover what exists, and leave
the design of those two commands alone, so that the test starts from nothing
already solved.

## The branch

- One long-lived branch, with `legacy-records` off from its first commit
  (Q1486). `check` then fails until the end and lists what remains. This is the way
  we expect adopters to go, so note what gets in the way.
- Keep other work on main small meanwhile.
- Squash the branch at the end. The owner recommends that consumer projects
  ignore the `commits` check on such a branch and squash before the merge.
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
3. The owner runs the first test, on the two history commands. Others
   follow on other subjects, through design, planning, implementation
   and review.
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
documentation are one. The pilot is next.
