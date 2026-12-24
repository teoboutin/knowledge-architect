# Trial upgrade of a real project from 0.12.0 to commit 106a1df07

Read: the changelog "Next release", `--help`, the generated handbook (setup, handbook, organisation,
recovery, grounding, record, plan) and the checker README (the changelog sends you there). I read no
source code, design record, plan or history of knowledge-architect. For step 6 I read the history of the
original project with `git --git-dir`, read-only, since the copy has none. My context also held one
message of the owner and the AGENTS.md of knowledge-architect. Neither explained the migration.

The project: 12 components, 2 locations, 424 design subjects, 15 principles, 13 goals, 232 rejected
designs, 81 tripwires, 258 issue files (253 with a Summary section), 4 plans, 8 own skills, a maintenance binary with an
extension, and 5 mock projects as test fixtures.

## Findings of `check` by stage

| Stage | Findings | Clock at the end |
| --- | --- | --- |
| 0.12.0, before | 0 | 11:59 |
| Step 2, saving 313 entries | - | 12:03 (4 min of machine time) |
| Step 3, pin and manifest | 12, phase 2 only | 12:04 |
| Step 4, handbook, old files removed | 12, the same | 12:05 |
| Step 5, first conversion | 62, phase 3 only | 12:06 |
| Step 5, own slugs dropped, script corrected | 2133, all phases | 12:06 |
| **Step 5 complete** (`generate` works) | **1894** | 12:07 |
| Step 6, one component by hand | 1856, none left in it | 12:08 |
| Step 6, Summary text moved by script | 1607 | 12:08 |
| Step 7, generated and squashed | **1605** | 12:09 |

The 1894 after step 5:

| Count | What |
| --- | --- |
| 528 | citations of skills, agents, primer and instructions |
| 449 | subjects with no internal heading |
| 402 + 55 | citations of a rejected design or tripwire, and of their registers |
| 253 | issues without an introduction |
| 167 | issue kinds that are gone |
| 13 + 12 | tripwire and rejected files |
| 9 | old reliance lists |
| 6 | dead paths |

## Defects, most serious first

1. **A project's own skills and instructions have no migration path.** 0.12 let a project cite
   `skill@<own>`, `agent@<own>` and `instructions@<slug>`, and end headings of its own skills, agents and
   CLAUDE.md in `##slug`. All of that is refused now. No entry says so. Step 6 speaks of "our former skills,
   agents and workflows" only. In the output 195 lines are about the project's own texts. The message says
   "shared methodology is no longer a documentation entity", which is false for them, and "route to the
   relevant activity" gives no form to write. 56 slugs also stopped `check` in phase 3, with the advice "move
   it there, or delete it". I guessed: drop the slugs, leave the citations. I tried
   `path@<location>@skills/<own>/SKILL.md` and it is accepted. Nothing says so, nor whether an own skill that
   extended one of ours should become a handbook method or addition. Seven of the eight cite ours, most as additions to one.
2. **Step 4 asks for a `generate` that refuses until step 5 is complete.** The entry says "Edit the sources
   and run `generate`" and "Verify startup in each harness". `generate` exits 2 there. The introduction to
   the steps does say so, two screens earlier. The effect is worse than a refused command: the step has you
   delete CLAUDE.md, whose text then sits in handbook-src and not in AGENTS.md. An agent that starts during
   step 5 gets none of the project's instructions. Say that both belong at the end of step 5, or delete
   CLAUDE.md there.
3. **Step 5 and step 6 contradict each other on reliance lists.** Step 5: "Replace final reliance lists with
   direct reliance bullets". Step 6: "Do not convert old reliance lists as they are". I left the nine.
4. **Test fixtures are a hidden second migration.** Only the goals and .gitignore entries mention them. After
   step 7, 26 tests of the extension fail. The one I opened stops at the docs/plans/ of its mock project. At
   least one other tests `index`, which has a new name. I did not run them on 0.12.
5. **No step says when it is done.** Steps 3 and 4 end with the same 12 findings, all about step 5. If files
   of 0.12 stay under .claude/ or CLAUDE.md stays, `check` says nothing before phase 3. I put two of
   them and CLAUDE.md back: 21 findings, all "`##slug` ... defines nothing ... move it there, or delete it". A
   reader could tidy the slug in a file that should go. I did not try a left-over file without slugs.
6. **Recovery: `git log -S <identifier>` stops at an earlier migration.**
   Four of my five entries were renamed when the project moved to 0.8,
   so the search ends at that move. A phrase from the argument found the origin in
   under a second. The page should say to continue with a phrase when the commit is itself a migration.

## Smaller hesitations

| Text or message | What I did | What would help |
| --- | --- | --- |
| Step 2, "`show rejected@<component>@<id>` prints a rejected design" | There is no list of the ids. I took them from the headings and ran 313 commands. I then hardly used the result, since Git keeps the text and `check` lists the citations | A loop, or drop this part |
| Step 5, design: "move the subjects to area files" | Seven of 12 components had a flat file with no groups. I made one area each | Say that one area is fine and that you can split later |
| "invalid subject register. put internal headings inside a subject" | A heading stood before the first subject. I made it bold text | Name the heading |
| "Move principles ... into the design subjects that explain them" | No such subject existed, the principle was the explanation. I made one area with the six old groups as subjects | Say that this is allowed |
| "material/previous/, where nothing checks its old citations" | The project's extension judges files outside the walk: 226 findings. I added five `[walk] exclude` rows | One sentence for projects with an extension, and that old `exclude` rows need the new paths |
| "Replace checked citations to native agent instructions" | I did not know what this means. Perhaps `path@<c>@CLAUDE.md` | An example |
| "Review preserved project prose in handbook-src/introduction.md" | It was empty. `setup` does not read CLAUDE.md | Say that it takes an AGENTS.md only |
| "The checker README shows an example" | There are several crates. handbook methods/record.md has the example too and was already open | Point there |
| Step 6, issue Summary | It takes no judgement: a script did 250. In the three issues I did by hand the Summary repeated the next section | Put it in step 5 and mention the repetition |
| `commits` with `refuse-branch-shas` | It asks for `origin/main` even with a range. Right, and the message was clear | - |

`check` does not report old command names. `index`, `tripwires`, `worklist` and `install-agent-skills` remain
in the Makefile, the manifest and about ten texts. Step 8 covers them in part. AGENTS.md is 60 KB, because
the project's own instructions are 36 KB. That matters only with Codex.

## What worked

- The order holds apart from defects 2 and 3. The maintenance binary compiled at step 3 without a change.
- The table of plan citations was complete. 306 citations of all kinds were rewritten by script with no
  failure after.
- From step 5 on, one run lists everything. The final squash and `commits` behave as described, and a retired
  citation in a commit message is reported, as step 7 says.

## What a script can do

The scripts took seconds. They are not in this repository, because some hold text of the other project. 01 and 06 hold texts of this project. The others can be reused.

| Script | Did |
| --- | --- |
| 01_manifest.py | descriptions (written by hand), `base`, attachments |
| 02_agent_files.py | removed 38 files of ours, moved 12 CLAUDE.md files |
| 03_layout.py | 424 subjects, 15 principles, goals, 25 grounding subjects, 4 plans |
| 04_citations.py | 306 citations |
| 05_own_slugs.py | 56 slugs |
| 06_component.py | the one component, by hand |
| 07_issues.py | 250 issue introductions |

03 failed on one component at first, where subjects stood both before and inside groups. It must ignore
headings in code blocks. All of step 5 is mechanical except the four READMEs of the working documents, which
I wrote from the openings of the plans. A maintainer has to check which plans continue. I assumed all four.

After the scripts 1605 findings remain, and nearly all need reading.

## Five old entries, read with step 1 and the recovery page

| Entry | Evidence | Decision |
| --- | --- | --- |
| Rejected design: another format on a connection | A design discussion weighed it. The plan names a reason of the owner that the record had since credited to a goal | Kept beside the choice, shorter. Owner's reason restored |
| Rejected design: ask again for everything | A commit shows the software did this at first | Kept as one sentence of experience |
| Rejected design: a different concurrency model | Approved in a table of eleven "approved" rows. The load it argues from was never measured | Choice kept. The text now says that it rests on an estimate, and what would reopen it |
| Rejected design: let the client use its own copy | The argument is logical and needs no history | Kept as one sentence |
| Tripwire on what a message may disclose | One of five approved together. Its trigger is a real mistake. Its re-entry and expiry clauses serve only the old form | Now a `tag:warning` heading in the subject. Clauses dropped |

So the step changed what I wrote. Read by itself I would have copied the third as a measured fact and missed
the owner's reason in the first. None was invented outright, so the table row for removing both was not
tried. I could not try `transcript search`, since the sessions belong to the original directory.

## Work for the complete migration

Basis: the one component had 9 subjects, 5 rejected designs, 1 tripwire and 3 issues, and took me about 1 min
45 s with reading. The project has 47 times its subjects and 52 times its rejected designs and tripwires. That
gives about 85 to 90 minutes of agent time for the same depth, one agent after the other. It is a low estimate:

- I searched history for five entries, not for all;
- one component holds 181 of the 232 rejected designs and 37 tripwires, with longer texts;
- it leaves out the 164 issue kinds, the 8 own skills, the fixtures, review, and the owner's time.

## Not covered

Step 8. Startup in a harness. The worktree pool of step 2, since a copy has none (`worktree list`: 0 slots).
A version bump of the pin, since I used a patch table. The converted texts outside the one component were
checked by the tool only.

State left: project/ (branch migrate-klarch, and backup-steps with a commit for each step; the tip of
migrate-klarch carries a test message on purpose), before/, check-*.txt. Build output is deleted.
