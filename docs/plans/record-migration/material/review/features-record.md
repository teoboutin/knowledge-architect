# Record review: c7d6dc85d compared with 81b727f3a

I started without the conversation that produced the work. The harness supplied the owner's
personal instructions and AGENTS.md. Trials ran with the binary built in slot 22, in t1, t2 and t3
beside this file. `check` gives the expected 131 missing headings and nothing else.
"Demonstrated" means I ran it or compared the two texts.

## Questions given

1. Is every statement about the software true at this revision?
2. Which conclusions elsewhere no longer hold, and which citations support something the target does not say?
3. Did removing the old format drop reasoning, evidence or an open question that matters?
4. Is anything attributed to the owner without a source, or without a condition they attached?
5. Were issues closed or shortened while something they held is unsolved?

## Findings, most serious first

### 1. The record hides the cost of removing `legacy-records`, and the owner was told another one (demonstrated)

- crates/knowledge/model/docs/design/registers/adoption.md, "What the setting could not do", says that
  "What it did help with was reading". The study it rests on says otherwise. Its table shows the project
  **passing** `check` with the setting after the layout step, with 40 old entries and 95 headings left. Its "What is lost"
  says that without the setting main stays on 0.12, or CI is red, until the whole record is done, and calls this "a real cost
  for a project that cannot keep such a branch open".
- The study put this to the owner as its one question: "is it acceptable that a project cannot merge a half-migrated
  record with a green `check`?"
- What the owner read as Q1480 (session c751a0e2, L11521) was: "The cost is that `generate` refuses to run until the
  last old entry is converted." They answered "Yes to all" (L11587). The patch removed that cost: `generate` works in t2.
  A search of agent messages since 23 December for the real cost found nothing.
- The plan's Q1480 row gives only the reasons in favour.

Consequence: a maintainer asked for a gradual migration will read that nothing was given up. The owner approved
without the actual tradeoff. They do favour a long-lived branch (L5155), so the answer may well stay the same. Asking them settles it.
The subject also says "a project of 95 decisions". It was a cut of this repository at v0.12.0, converted by a script that judged no argument.

### 2. Two design subjects disagree on whether invention was shown (demonstrated)

- investigation-and-review.md, "Why teach readers to doubt a well-written record?": the owner suspected inventions "and migrating our own record confirmed it".
- crates/knowledge/docs/design/methodological-knowledge/guidance.md, "What happened under version 0.12": "We have not yet shown a
  particular argument or test to be invented, nor measured how many are."

The new sentence cites no case. Reports hold candidates (pool-history.md "Rivals are invented for the form", crates-history.md "reason invented"),
which are investigators' judgements I did not verify. An earlier foundations reader had this claim withdrawn once already (rules-principle.md).
The plan still lists the example of an unsupported argument as something to choose. The backup story in recovery.md shows a remark
missing from the record. It does not show an invented reason. One of the two subjects has to change, with a case cited.

### 3. The upgrade steps put a blocking edit too late (demonstrated)

crates/cli/CHANGELOG.md, "rejected designs and tripwires": step 2 promises that after the layout one run lists everything. Step 3, after reading
and deleting the entries, removes `rejected` and `tripwire` from the locations. A location that names `tripwire` stops `check` in phase 1 (t2),
so step 2 cannot deliver its list. Thaum has that location (`[locations.rules]`). The finding itself explains what to do, so the cost is confusion.
The edit belongs with the manifest in step 2.

### 4. The goal-title issue drops how the owner framed the idea (demonstrated)

issue@knowledge@goal-context says the owner "proposed generating the titles into AGENTS.md" and "asked to settle this before the next release".
In Codex session 01a27ad6, L105187, they would "consider fixing" the register listing and "maybe even recommend" reading goals directly, then:
"Or an alternative, maybe generate a list of goals with only the titles". They closed with "This can be left open in an issue scheduled to before next release".
The titles were an alternative to the two things now built. The issue recommends building it as well without saying so. Q1518 puts it to them the same way (L12486).
Smaller: lookup.md says the owner "asked for" introductions in the listing. "Would consider" is weaker.

### 5. Open questions of the deleted `retiring-legacy-records` have no home

- **Does any adopter keep the old Claude installation after converting the layout?** The study says "I did not settle that". agent-configuration.md
  still has the heading "When can this reading disappear?" but lost its pointer, so the question is no longer asked.
- **How will callers examine commits that opted in?** `commits` on main's tip da1777de8 now fails with "unknown field `legacy-records`". No maintained page says so.
  The study's advice to keep the commit that removes the key first and separate is not in the plan either.
- **About 200 unit tests parse a manifest without `handbook`, the 0.12 layout.** The request to check which mean it is gone.

The other two issues were closed properly. The plan-collection repair works. The question on a passing check during the window went with the window.

### 6. Citations whose target no longer says it

- crates/knowledge/check/docs/open-issues/pointers-written-bare-to-clear-a-finding-reach-no-check.md:127 weighs a check of `**Watches until:**` lines
  against `design@check@tripwire-horizon-unchecked`. That subject no longer says the checker ignores the line, nor that the owner saw no need for such a check. The proposal has no object now.
- docs/plans/engineering-knowledge/migration-report.md:49 sends the open question on the old Claude reader to `design@model@record-migration-window`, which never mentions that reader.
- agent-configuration.md, "Where the old kinds still work": two rows begin "One with neither". The row that gave "neither" its meaning was removed.

### 7. Stale text elsewhere

| Where | What is wrong |
| --- | --- |
| crates/cli/README.md:125 | Declared applications "for design and grounding subjects, principles and assumptions". A project's own subjects get them too (t1). |
| crates/cli/README.md:502 and check's issue `a-bare-id-repair-retargets-a-span-that-names-a-removed-entry` | An id collides with "a `rejected` entry" |
| crates/cli/docs/open-issues/discover-and-read-project-knowledge.md:34 | "Examine `tripwires` too" |
| crates/knowledge/query/docs/open-issues/no-command-lists-the-entries-two-commits-differ-by.md | Describes `tripwires --help` as today's command and proposes an option on it |
| docs/plans/record-migration/README.md:3, 148-157 | Our record "still uses `legacy-records`", `klarch migration` "lists 294", the squash is still to try, and the owner "has not settled" Q1480 |
| docs/plans/engineering-knowledge/README.md:41-43, migration-report.md:57 | List goal context and custom subjects as outstanding |

### 8. The audit listing went without telling the owner (small)

audit.md said that keeping the function was open, and the study said to mention its removal. I found no message that did. The reasoning worth keeping
survives in `design@query@register-partitions`. The tripwire rules had no subject left.

## What withstood the attempts

- A project's own subject takes a warning, refuses a gap with a useful repair, relies and is relied upon. Its inventory and grounding's show headings and marks. `--tag` works by register and area and refuses what cannot match.
- `show` of a goal brings the opening, sections without entries and its own group only. The listing, split registers in README order, partitions and custom heading registers agree.
- `path@*@README.md` lists its copies, and a single copy shows the generic citations. A path no component has is refused.
- An old home, filled, empty or stripped of ids, is one finding and hides nothing. `generate`, `show`, `id`, `partition` and `issues` work beside it.
- `commits`: a message citing a rejected entry fails. With an invalid parent manifest a closed issue fails too, as documented.
- docs/plans/specs and milestones get the new advice.
- 36 of Thaum's 38 rule warnings cite a reading at 80693b4d, and it has 13 goals. The search-for-arguments rule is absent at v0.5.0 and present at v0.6.0 and v0.12.0.
- Agreement on heading registers, warnings, reliance and separate vocabularies matches Q1315-1317 (L96481). The required lesson matches L6040.

## Not examined

The Rust changes for correctness, the test suite, Windows, the 0.12 program itself, and the trial on Thaum's 83 readings.
I did not re-measure the byte counts in the goal issue. The backup remark was checked in the study's quotation, not in the transcript.
