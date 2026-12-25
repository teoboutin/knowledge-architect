# Preserve engineering knowledge through changes of design

We replaced installed skills with executable guidance and then a committed
handbook. In doing so we lost some of the very knowledge that would have
helped us design the replacement. For instance, an earlier design explained
why readers need to interpret checked references on their first encounter.
The migration inventory accounted for the decision by name and distributed
the topic among activities. A newcomer could still reach a reference before
any of those activities explained how to read it.

We want a future contributor changing a solution to recognise the problem
it addresses, challenge the reasoning and carry forward what still matters.
Use this undertaking to try that approach on the methodology itself.

Most of it is done. The record is migrated and the new handbook shipped with 0.13 on 24 December 2026.
Three subjects still have to be discussed with the owner, and a few smaller questions are left.

## What is still open

On 22 December 2026 we proposed an order for the remaining work to the owner, who took up its first item and
has not discussed the order of the rest. The table keeps that order, without the items that are done.

| Subject | What is left | Who can go on |
| --- | --- | --- |
| How knowledge reaches readers | Whether queries of the record should also be offered through MCP. The first server is gone. See `issue@query@record-queries-through-mcp`. | Anyone can measure whether it helps. |
| Contribute | The method now teaches how to prepare a history, and most of the Git precautions the owner wanted gone are gone. We have not discussed the result with them. Ask whether anything is missing. `issue@methodology@when-should-a-refactor-share-one-branch` belongs to the same discussion. | The owner |
| Setup as a method | That it becomes a method is agreed, with instructions for a particular host kept as references. What goes where is not designed. See `design@methodology@guidance-selection`. | The owner takes part in the design. |
| Retrospective | The page was carried over without being rethought. See `issue@methodology@redesign-the-retrospective`. | The owner takes part in the design. |

The shape of the goal register is for the long term, in `issue@knowledge@shape-of-the-goal-register`.
The check before exploration is built. Lookups refuse a record that could not be read in full, and warn
of citations that name nothing. See `design@knowledge@validity-for-exploration`.

### Smaller questions that only this plan holds

- **An interrupted publication.** A project integrates into its local main and then pushes. If the push
  of one contribution failed, the next session could push it along with its own work before anyone notices.
  Contribute says what to do in the session where the push failed. It does not tell the next one to look. Take this with
  Contribute. It comes from the [first review trial](first-contact.md#follow-up-from-the-first-review-trial).
- **A reliance that almost has the right form.** On 25 December 2026 `check` still accepted
  a `relies-on` line in a numbered list, and a bullet with `Relies-on`. Both declare
  nothing. Decide which such lines are clear enough to report. See
  [the checker follow-up](recording.md#follow-up-when-we-revisit-the-checker).
- **Questions from the migration.** The [migration report](migration-report.md#smaller-questions-to-take-with-the-relevant-work)
  has a few about plans, links, the scanner and delegation. Take each with work on its subject, and check first whether
  it still applies.

### Before this plan retires

Read the design of the methods once more as a whole. Would it let someone replace a method and still recognise the problem
that method addresses? Then follow what the Plan method says about retirement. In particular,

- give the smaller questions above another home,
- see whether migration-method.md and migration-report.md hold something that the handbook page on
  recovering knowledge lacks,
- settle what happens to the part of the exchange that the next section says is not archived, and
- keep the commands of the next section somewhere that stays. They are the only pointers to the exchange with the owner up to Q1608.

## Where to recover the discussion

Q numbers refer to the exchange with the owner of 15 to 25 December 2026. Six selections of it are in Git history. Each
was added in one commit and removed in a later one. They hold the text of the owner and the agent, progress updates included, without
tool events. Read a reply together with the proposal it answers and with later corrections.
The question numbers started more than once, so use the L number to name a message.

| Selection | Messages | What it covers |
| --- | --- | --- |
| `archive` | up to L103269 | The work up to the integration of the migration. Earlier plans held parts of it with gaps. |
| `review` | L103269 to L103726 | The three migration cases, through Q1394 |
| `discussion` | L104129 to L106253 | Foundations and Assessment, Q1395 to Q1441 |
| `judgement` | L106256 to L106566 | Independent judgement, recording and transcript review, Q1442 to Q1447 |
| `delegation` | L3 to L2739, in a new session | Leaving delegation to the harnesses, Q1448 to Q1479 |
| `release` | L5479 to L31130 of that session | The migration of our record, the assessment of the methods, release 0.13 and the work after it, Q1480 to Q1608 |

```sh
archive=$(git log -1 --format=%H --fixed-strings --grep='Archive the engineering knowledge discussion through the migration checkpoint')
git show "$archive:.knowledge-architect/history/engineering-knowledge/README.md"

review=$(git log -1 --format=%H --fixed-strings --grep='Archive the owner examination of the three migration cases')
git show "$review:.knowledge-architect/history/migration-examination/README.md"

discussion=$(git log -1 --format=%H --fixed-strings --grep='Archive the Foundations and Assessment discussion after PR 175')
git show "$discussion:.knowledge-architect/history/foundations-and-assessment/README.md"

judgement=$(git log -1 --format=%H --fixed-strings --grep='Archive the discussion of approval and independent judgement')
git show "$judgement:.knowledge-architect/history/independent-judgement/README.md"

delegation=$(git log -1 --format=%H --fixed-strings --grep='Archive the discussion of leaving agent delegation to the harnesses')
git show "$delegation:.knowledge-architect/history/2026-12-23-native-delegation/README.md"

release=$(git log -1 --format=%H --fixed-strings --grep='Archive the exchange on release 0.13 and the work after it')
git show "$release:.knowledge-architect/history/2026-12-25-release-0.13-and-after/README.md"
```

`release` leaves out what concerned another project of the owner, most of the numbers between Q1546 and Q1595. Its
opening says what the marks mean.

### The part that is not archived

About 90 messages between `delegation` and `release`, L2739 to L5479 on the afternoon of 23 December, are only in the
session on the owner's machine. They hold what led to Q1480: the owner's concern about knowledge lost in deletions, their
argument against fallbacks, and the idea of long branches for migrations. Claude Code deletes a session after 30 days by
default. Read them with

    cargo klarch transcript show c751a0e2 --conversation --full --redact --from-line 2740

This repository is public. Read them for private details, and ask the owner before you commit them.

## Which document covers what?

Each records a discussion up to where it settled. A passage that calls something open can be out of date, and only the
list above is kept current. What we settled is in the design and the handbook.

| Subject | Document |
| --- | --- |
| What a contributor needs on arrival, and local rules | [first-contact.md](first-contact.md) |
| Investigation, and how design and grounding are organised, Q956 to Q1009 | [investigation.md](investigation.md) |
| Review and the reviewers' roles, to Q1111 | [review.md](review.md), [managed-review.md](managed-review.md) for Q1172 to Q1178 |
| Design with the owner, to Q1138 | [design.md](design.md) |
| Plans, handoff and retirement, to Q1162 | [planning.md](planning.md) |
| Repairs, choice of method, tests, interfaces and modules, Q1163 to Q1200 | [implementation.md](implementation.md) |
| Several methods at once, and examples | [across-methods.md](across-methods.md), [examples.md](examples.md) |
| Writing instructions for agents | [authoring.md](authoring.md) |
| Recording, and what the record can express | [recording.md](recording.md), with [examples](recording-examples.md), [principles and assumptions](recording-foundations.md), [navigation](recording-navigation.md), [reliance](recording-reliance.md), [tools](recording-tools.md) and the [conversion](recording-conversion.md) |
| Design ahead of its implementation | [implementation-gaps.md](implementation-gaps.md) |
| Recovering the design of the knowledge components | [migration-method.md](migration-method.md), [migration-report.md](migration-report.md), [model-recovery.md](model-recovery.md) |
| Goals, foundations and Assessment, Q1395 to Q1447 | [foundations.md](foundations.md), [audit.md](audit.md) |
| What a fresh session did with two real changes | [smoke-test.md](smoke-test.md) |

Two inventories of 22 December 2026, [part one](material/open-items-a.md) and [part two](material/open-items-b.md), listed
everything open at the time. Most of it is done or overtaken.

## How to reopen the evidence

The **study revision** is the commit titled “Let projects replace
checkout and integration procedures independently”. Find it with
this command.

    study=$(git log -1 --format=%H --fixed-strings --grep='Let projects replace checkout and integration procedures independently')

Compare the installed skills and roles at v0.12.0, executable guidance
at 0f0fe26db, the retired foundations plan just before 3cf8078f3 and
the assembled handbook at the study revision. For example, try
`git show v0.12.0:crates/agent-skills/content/skills/design/SKILL.md`.
Follow individual changes where an obligation survived one transition
and disappeared later. These snapshots alone cannot establish cause.

### How to read the saved reports

Each document links its investigations and critiques, which are in `material/`. They are accounts from the time. One may
describe a draft that changed before the next commit, and its instructions and proposed fixes carry no authority today.
Some evidence they name, such as scratch paths and message numbers, was only available to the investigator. The collection is
selective, so a missing report does not show that nobody looked.

In the early comparisons linked from first contact and recording,
the local snapshot names meant the following. We matched the saved
files by path and contents against these revisions. The investigators
had selections from each tree.

| Name in the report | Revision with matching files |
| --- | --- |
| old/ | v0.12.0 |
| middle/ | “Link the integrated trial and test context across the goal transition” |
| now/ | “Compare the refused worker output with its native destination path” |

The reports retain original revision names. If a branch hash stops
resolving after integration, look up its prefix in the
[revision list](material/revisions.txt) and search Git history for
the commit subject. A matching subject alone cannot establish that
a rewritten tree has identical contents.

In the early model comparisons, HEAD/ refers to the selection at
“Recover how a repair leads back to its design”. Drafts reviewed
between commits may no longer be recoverable in their exact form.
