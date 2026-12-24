# What the worker manager knows that should outlive it

Harvest of crates/agents, crates/orchestration, crates/cli/src/cli/operation*,
crates/testing/tests/ground.rs and the operation parts of crates/cli.
Revision 3073f9161, 23 December 2026. Investigator: Claude Code agent, own pool slot.

**Question.** What does this material know that a future contributor could
need once the crates are gone, and what becomes of each open issue?

Labels: **[obs]** observed and reported at the time by whoever ran it.
**[mine]** I observed it today on Claude Code 2.1.354, Linux. **[doc]** documented.
**[test]** asserted by a test of the crate, which I read and did not run.
**[inf]** inference. "Held" says whether the *surviving* record has it.
Plans do not count as surviving, since they retire.

Paths below are at 3073f9161 unless a commit is given. After the removal use
`git show 3073f9161:<path>`.

---

## 0. The answer in short

1. The survivors keep the *principle* (a report does not end the work) and lose
   the *mechanics*: what stays alive after a harness is stopped, how to find it,
   what to do with an agent that ran out of time. Findings 1 to 4.
2. The review method says "Check that the agent and the commands it started have
   ended" and does not say how. The supervisor answered that question for managed
   workers. Finding 1 gives a tested replacement for Claude Code.
3. The unknown cause of `set -e` not stopping scripts is now known. Finding 2.
4. Two bodies of evidence exist only in the issues or in Git history and would be
   lost silently: the 25 cases of a search that missed later work (finding 8),
   and searchers who graded a list they had not read while the check passed
   (finding 3).
5. **Several facts were already lost in the previous removals** and are only in
   retired plans or deleted files. The caller asked about these crates. Their
   history leads there: findings 1, 5, 7, 9.
6. Going back to hand-written assignments revives an issue that generated
   assignments had made dormant (finding 6 and `review-briefs-recur`).

---

## 1. Findings, ranked by value

### F1. Stopping a harness, or its process group, leaves its commands running

**Statement.** Commands an agent started can outlive the agent, the tool call
and the harness process. Killing the harness's process group does not reach them.

**Evidence**

| What | Label | Where |
| --- | --- | --- |
| "Killing Claude's process group left a command able to write later. Stopping a transient systemd user scope stopped the command in a separate trial." Claude Code 2.1.347 | [obs] | `git show 3cf8078f3^:docs/plans/agent-operations/README.md`, line 203. **Retired plan, not in any surviving file.** |
| A stand-in worker printed its final reply, started a child in a new Unix session and exited 0. The child was still going to write. Only the systemd scope saw it. | [obs] | same file, line 224 |
| A clean exit with a good report and a live child is reported as `Surviving` and withholds the answer | [test] | crates/agents/src/tests/supervision.rs, `surviving_child` |
| A process-group check misses a child that left the group. "A missing `Surviving` never proves termination" | [doc] of ours | crates/agents/docs/design/general.md, `cli-supervision` |
| **Cause.** Every Bash call runs in a session and process group of its own (PID = PGID = SID, parent is the claude process), and a background child of that call gets its own process group again | [mine] | `ps -o pid,ppid,pgid,sid` inside a call |
| A `( sleep 20; echo wrote > file ) &` started in one call wrote its file after that call had returned | [mine] | probe, file since removed |
| A child started with `setsid` was found again by its inherited `CLAUDE_CODE_SESSION_ID` and by its working directory | [mine] | probe below |

**Held?** Partly. `design@methodology@worker-lifetime-delivery` holds the lesson
and says "We have no scope to inspect for them." review.md, "Collect the report
before releasing the checkout", says to check and gives no way to do it.

**Who needs it.** Every main session about to release a slot, and anyone who
later builds a launcher.

**Destination A.** crates/knowledge/methodology/docs/grounding/native-agents.md, new subject.

> ## What can still run after an agent has ended `subject:commands-outliving-an-agent`
>
> ### Each command has a process group of its own
>
> On Claude Code 2.1.354 under Linux, every call to the Bash tool ran in a
> new Unix session and process group. A background command started in one
> call wrote its file twenty seconds after the call had returned. In an
> earlier trial on 2.1.347, killing the process group of the harness left a
> command that could still write. Stopping a systemd user scope around the
> harness did stop it.
>
> A final reply says nothing about this. A stand-in worker once replied,
> exited with success and left a child that was about to write.
>
> ### Finding what is left
>
> Commands inherit `CLAUDE_CODE_SESSION_ID`. Listing the processes that carry
> it in /proc/PID/environ found a child that had left the process group with
> `setsid`. So did listing the processes whose working directory lies in the
> slot. The main session and all its agents share one identifier, so the
> first list cannot tell which agent started a command. A process that
> cleared its environment and moved elsewhere escapes both. We have not tried
> Codex.

**Destination B.** review.md (source crates/knowledge/methodology/src/handbook/bundle/review.md),
in "Collect the report before releasing the checkout". Replace "Check that the
agent and the commands it started have ended." by

> Check that the agent has ended, and that no command still works in its
> checkout. On Linux this lists the processes whose working directory is there.
>
>     for p in /proc/[0-9]*; do case "$(readlink "$p/cwd")" in
>       "<slot path>"*) echo "${p#/proc/} $(tr '\0' ' ' < "$p/cmdline")";; esac; done
>
> Run it from outside the slot, or it lists itself. It misses a command that
> uses the slot from another directory.

An alternative that costs readers nothing is to let `klarch worktree release`
make this check and name the processes. That is a design choice for the owner
or for `register@worktree-pool@design`. I would open it as an opportunity issue
of worktree-pool in any case, since `principle@managed-resource-lifetime` asks
the tool controlling a resource to account for its use.

---

### F2. Why `set -e` does not stop a script in Claude Code's Bash tool

**Statement.** The tool runs the command as `eval '<command>' < /dev/null && pwd -P >| <file>`.
Bash ignores `set -e` in any command of an `&&` list except the last. So `set -e`
has no effect anywhere in the script, including inside a `( … )` subshell.

**Evidence** [mine], 2.1.354. The command line is visible with `ps -o cmd -p $$`.

| Run | Result |
| --- | --- |
| `bash -c "eval 'set -e; false; echo survived' < /dev/null && true"` | prints survived |
| the same without `&& true` | stops, exit 1 |
| `(set -e; false; echo survived)` in the tool | prints survived |
| `bash -c 'set -e; false; echo survived'` in the tool | stops, exit 1 |

**Held?** No. `grounding@methodology@failed-directory-changes` says "The cause is
unknown". This was outside my question. It came up while checking the stdin issue.

**Destination.** That subject, replacing "The cause is unknown and we have not tried Codex."

> The tool runs a command as `eval '…' < /dev/null && pwd …`. Bash ignores
> `set -e` on the left of `&&`, and a subshell inherits that. A script
> run by a shell of its own does stop, as in `bash -c 'set -e; …'` or
> `bash script.sh`. `|| exit 1` works in both. We have not tried Codex.

The role text (`agent-conditions.md`) stays right. It could add "unless the
script runs in a `bash` of its own".

---

### F3. A report can pass every check over a list its author never read

**Statement.** Two of 25 searchers read their work list through the shell, received
a 2 KB preview, did not open the saved file, and graded every entry after seeing
about 40% and 30% of it. The check that each quotation occurs in its entry passed
both reports, because a quotation can be found by searching. Neither was near its
context limit (peaks of 77k and 87k tokens), and others read lists of the same size whole.

**Evidence** [obs]. orchestration issue `a-searcher-takes-a-truncated-shell-read…`,
measured from transcripts of 5 December 2026. Repeated later in another form:
three of five reviewers of the native-delegation plan opened their role with the
shell and one lost about 15,000 characters from the middle (that plan, "What the
reviews changed").

**Held?** The advice is (AGENTS.md, "Reading a method"; grounding `handbook-file-reads`
has the thresholds). The *failure of the check* and the counts are not.
`grounding@methodology@record-search-coverage` covers coverage and cost and never
says that a passing check hid an unread list.

**Who needs it.** Anyone who designs a completeness check for agent reports, or
relies on `klarch partition`.

**Destination.** workflow-experience.md, `record-search-coverage`, after "Report form incidents".

> #### A passing check over a list nobody finished
>
> On 5 December 2026 two of 25 searchers opened their list with a shell
> command. The harness returned a 2 KB preview and the path of the full
> output. Neither opened it. They graded every entry having seen about 40%
> and 30% of the list, 102 and 123 KB long. The check compared each quotation
> with its entry and passed both reports, since a search can find a quotation
> without the entry being read. Both were far from their context limit, and
> other searchers read lists of that size whole.
>
> Only a comparison of the transcript with the file showed the gap. A check on
> the form of a report establishes that every heading has text. It cannot
> establish that the author read what the heading names.

And one row in the table of `design@methodology@weighing-investigation-results`:

> | A claim to have covered a whole list | Look in the transcript for the reads. A report can quote every entry without having read them. |

---

### F4. An agent that stops without a report has often done the work. Continue it.

**Statement.** Three of six Claude investigations hit a 900 second limit after 179,
204 and 184 tool requests. The one that had already saved its report lost only its
final reply (45,297 bytes kept). The other two were continued in the same native
session with a fresh scratch directory and delivered after 4 and 9 more requests.

**Evidence** [obs]. orchestration issue `worker-activity-beside-reports`, "When a
report outlives the attempt" (lines 40 to 61). The same was shown for interrupted harnesses:
both Claude and Codex, killed while a command ran, still knew an earlier code word
when resumed (`3cf8078f3^:docs/plans/agent-operations/README.md`, lines 206 to 217).

**Held?** No. review.md teaches going back to a reviewer *after* a report. Nothing
covers an agent that stopped without one. `worker-lifetime-delivery` says to
recover the original before paying again and gives no example of success.

**Limits.** Managed `claude -p` runs, 2.1.353 era, not native agents. The 900 s limit was
ours. Native agents stop for other reasons (usage limit, owner, a crash).

**Destination A.** review.md and investigate.md share the launch guidance. Put it in review.md
after "Collect the report…" and link from investigate.md.

> ### What if an agent stops without a report?
>
> Look in its scratch directory first. Then continue the same agent and ask
> for the report. It still has what it read. Three of our searches were cut
> off after about 180 requests each. One had saved its report. The other two
> delivered theirs after fewer than ten more. Tell the agent that the commands
> it had running may have been stopped, or may not. For a long assignment,
> ask for sections to be saved as they are ready.

**Destination B.** the numbers as a subject of native-agents.md or workflow-experience.md
(`subject:interrupted-investigations`), so the method can stay short.

> Three of six investigations reached a limit of fifteen minutes on 21
> December 2026. Their transcripts held 179, 204 and 184 tool requests. One
> had saved its report, and all 45,297 bytes survived. The other two continued
> under the same session with a new scratch directory and reported after 4 and
> 9 more requests. Someone who sees only the continuation would greatly
> underestimate the investigation behind it. These were separate `claude -p`
> processes and not agents launched inside a session.

---

### F5. Going back to an agent: old paths stay in its memory, and they may now belong to someone else

**Statement.** An agent continued with a new checkout still remembers the old one.
Codex, resumed from another directory without an explicit working root, went back
to a path that had been reassigned. Our prompt therefore ended the working conditions with
"Use the current paths below even if earlier messages mention other locations", and
announced a changed role explicitly. Pool slots are numbered and reused, so an
old path is likely to exist and to be leased to another agent.

**Evidence.** [obs] Codex 0.179.0: `3cf8078f3^:docs/plans/agent-operations/README.md`
line 202, and crates/harnesses/codex/docs/design/general.md, `independent-exec` ("A resumed client can
otherwise reuse the old root after the checkout has changed hands"). [obs] With explicit
paths, Claude 2.1.353 and Codex 0.179.0 both reported the second directory
(commit 9b94c2aa8). Prompt line: crates/agents/src/lib.rs:159. Role change notice:
crates/cli/src/cli/operation.rs:632, exercised by ground.rs,
`supervised_followup_survives_the_starting_cli`. Slot reuse: `design@worktree-pool@slot-naming`.

**Held?** Half. review.md says "Take a new slot at the new revision and name its
checkout and scratch directory." It does not say why, nor that the old path is
dangerous, nor that a changed standard must be announced. The reuse danger is [inf]:
no incident is recorded.

**Destination.** review.md, "To go back to a reviewer".

> Tell it that the earlier checkout is no longer its own. A slot is reused
> under the same number, so the old path can now hold someone else's work.
> If the role or a method it relies on has changed since, say so and name the
> file to read again. A continued agent keeps the text it started with.

Last sentence [inf]: consistent with definitions being placed in context once. Nobody tested
a changed role on a continued native agent.

---

### F6. Hand-written assignments go wrong in known ways, and we are writing them by hand again

**Statement.** Slips seen in assignments written per reviewer:
- a text substitution replaced `TARGET` inside `CARGO_TARGET_DIR` in seven assignments (every reviewer noticed);
- an assignment allowed a command the role forbids (the agent followed its role);
- assignments asserted what the tree contains, which a reviewer should find out.

And two from generated ones: evidence "in the material" that the reader was never told
existed, and a partition taken from the working tree while the checkout was at a commit.

**Evidence** [obs]. orchestration issue `review-briefs-recur…`. The `CARGO_TARGET_DIR` detail survives only
in the deleted `a-review-run-by-a-workflow-keeps-no-report…` (`git show 1c50685b4^:crates/orchestration/docs/open-issues/…`).
Withheld evidence: deleted `a-reviewer-must-ask-main-for-evidence…` (`git show 5f883f650^:…`).
The rule "A brief must not assert what the tree contains" was in the v0.12.0 review skill and is in no
current method that I found (read review.md, searched investigate, design and author).

**Held?** No. review.md, "Give readers a clear starting point", covers independence from the author's case.

**Destination.** review.md, step 4 of "Launch a reviewer".

> Copy the paths from the output of `worktree take`. Ask about the state of the
> project instead of asserting it. “Does anything else call this function?” leaves
> the reader free to find what “nothing else calls this function” would hide. Say
> which evidence exists outside the checkout, such as the log of an earlier run,
> and where it is. If you know of evidence and withhold it, say that too.

---

### F7. Requirements hide in the minor verdicts, and a summary loses them

**Statement.** An agent compared 144 light verdicts ("respect this", "touches") with the finished
work. 17 asked for something nobody had done, 94 were answered, 33 asked for nothing. In
another search, reading about 230 such lines whole still left two requirements unanswered.
When a searcher could answer once for its whole list, dropping one of two requirements
went unnoticed. An explicit answer per graded entry caught it.

**Evidence** [obs]. `git show 5f883f650^:crates/orchestration/docs/design.md`, line 206, `answering-light-demands`,
and `git show b6ce331ed^:docs/plans/milestones/executable-methodology/grounding-search/README.md`, "Demand accounting review".
Counterweight from the same period: one change of a single condition opened 32 concerns, two of
which changed the work (`5f883f650^:…/a-small-change-opens-a-concern-per-constraint…`).

**Held?** No. Deleted on 19 December with the machinery. grounding `record-search-coverage`
has reading loads and not this result. Searched "light", "144", "demand", "unanswered".

**Destination.** workflow-experience.md, `record-search-coverage`.

> #### What the minor verdicts were asking for
>
> An agent once compared 144 verdicts of the kind “respect this” with the
> finished work. Seventeen asked for something nobody had done. In another
> search a session read about 230 such lines in full and still left two
> requirements unanswered. Summaries dropped them, and one assurance covering
> every line hid the rest.
>
> Tracking each requirement separately went wrong the other way. A change to
> one condition opened 32 items, and two of them changed the work. Neither
> count comes from the current methods. They suggest asking an investigator to
> separate what the proposal still has to do from what it already respects.

The last sentence is my recommendation. It could also become one line in
investigate.md, "What would make the answer useful?".

---

### F8. Twenty-five cases of a search that could not know what the work became

**Statement.** The largest evidence set in either crate. In 25 cases, November and December 2026, a later
review found an entry that the search had passed over or could not have weighed.
In nearly all, part of the work was added or changed after the search: a decided thread took another shape,
a repair added a rule, a document was written at harvest. A review found it each time, usually after the work was built.

**Evidence** [obs]. orchestration issue `a-record-search-misses…`, 250 lines (2 + 4 + 3 + 4 + 12 instances).

**Held?** The lesson is, well: `design@methodology@record-searched-before-the-work` and
investigate.md, "What has become relevant since you started?". Both that subject and two issues *cite this issue*.
The cases are nowhere else, and most source retrospectives are outside this repository.

**Destination.** Grounding, since the question it asks ("extend searches?") was answered by the
design subject. New subject in workflow-experience.md, then repoint three citations
(investigation-and-review.md:12, `a-searcher-misjudges…`, `when-should-a-refactor-share-one-branch`).

> ## What a search could not know about the work it preceded `subject:searches-overtaken-by-the-work`
>
> ### Reports from 7 November to 7 December 2026
>
> In 25 cases across this project, thaum and Ventus, a review found a
> constraint that an earlier search had set aside or never weighed. For
> nearly all, the reports say that part of the work arrived after the search.
>
> | How the work changed | Example |
> | --- | --- |
> | The owner chose another shape than the one searched | A new crate placeholder. The search judged the session's default. |
> | A decided thread moved without becoming a new thread | A command moved to the maintenance tool and exported a function for one caller. |
> | A review or an audit added a step | A check added to a slice made a design subject false. |
> | Text was written at the end | Issue leads and design arguments written at harvest contradicted entries nobody had reopened. |
>
> A second search cost one command at the time, and nobody ran it because no
> new subject had been opened. The list of cases with their sources is in
> `crates/orchestration/docs/open-issues/a-record-search-misses-what-is-added-after-it.md`
> at 3073f9161. They are reports of misses that were noticed. They give no rate.

Keep the last paragraph of "What changed during the foundations refactor" (following citations caught broken links
and could not find assumptions in prose; after a mechanism was removed, an argument still prescribed how to create it).
**That is the present situation** and belongs in the plan's step 7 too: after the deletion, search
prose for "managed", "worker", "journal" and "operation" besides the dangling citations.

---

### F9. How rounds of reviewers stalled

**Statement.** From one merge review of seven readers on 17 December 2026 and the trials around it:

- **Order nobody needed.** Readers ran one after another. One that asked for evidence three times blocked the
  two behind it, which never ran. Only the transcript reading depended on the others.
- **Evidence discovered one request at a time.** The record reader needed history and the claims reader needed
  logs of earlier runs. Each request came after the previous one was met.
- **A second attempt files its findings again.** 11 findings, then 18, at least nine of them restatements.
  Asking for "new or changed findings, and which each replaces" worked.
- **"I did not run it" reported as a gap.** In a documentation review both Claude and Codex listed untested
  runtime behaviour as missing coverage, though the change claimed none.
- **Readers left the assigned material.** One listed the parent directory, another searched an external
  executable for its usage text. Instructions do not isolate.

**Evidence** [obs]. Deleted issues at `5f883f650^:crates/orchestration/docs/open-issues/` (`one-stuck-reviewer…`,
`a-reviewer-must-ask-main…`, `a-reviewer-s-new-attempt…`), commits 99c5adced and b43f0850b,
`5f883f650^:crates/orchestration/docs/design.md:78` and `:299`. A trace survives in crates/orchestration/docs/design/general.md:25.

**Held?** Agents with full tools: yes (`agent-definitions`). The rest: no.

**Destination.** workflow-experience.md, new subject `subject:stalled-reviews`, with the five points above as
prose, and two short additions to review.md:

> Launch readers together unless one needs another's report. The transcript
> reading usually comes last.

> When you go back to a reviewer, ask for what is new or has changed, and
> which earlier finding it replaces.

---

### F10. Agents that return before their own agents or commands have finished

**Statement.** Eight reported hand-backs across this project and thaum, six with agents of their own still running and two with commands. Costs: two
checkouts removed under running auditors, 2.1 million tokens repeated, six polling loops running for over an hour,
18 uncommitted files left for an hour and three quarters. Telling agents to wait for their children did not work: four handed back
saying the harness made them. Telling them to leave no loop running helped less than hoped: two later agents still did.

**Upstream** [mine, checked today]: anthropics/claude-code#108513 and #103605 are both **open**, last updated 26 November 2026.

**Also in the issue and nowhere else:** the *rejected* instruction "dispatch in the foreground the agents whose results you
need", with its two reasons. It blocks the dispatcher, and an agent has no explicit signal that it was itself dispatched. The second reason is weaker today,
since every role opens with "You are working on an assignment from a main session".

**Held?** Three of the incidents, in `design@methodology@worker-lifetime-delivery`. Not the upstream
mechanism, the failed instructions, the uncommitted hand-back or the rejected remedy.

**Destination.** Keep the issue. Move it to methodology, rename it `an-agent-can-return-while-its-own-work-runs`, drop the managed-worker lines, add

> Checked on 23 December 2026. Both reports are open. Our roles now ask an
> agent to launch no others and to stop its commands before replying. In the
> trials of `grounding@methodology@native-delivery-trial` none launched an
> agent. A general agent without one of our roles gets neither instruction.

And one row for the main session in review.md or implement.md: a hand-back with uncommitted work is work to resume, not a finished piece.

---

### F11. A parent and its agents share one session identifier

**Statement.** In Claude Code the shell of a subagent carries the same `CLAUDE_CODE_SESSION_ID` as the main session. A tool that
attributes work by this variable credits agents' work to the main session. Processes launched from there inherit it too, so a
nested `claude -p` can carry the identifier of an unrelated parent. Claude's MCP calls supplied a tool ID, and Codex gave call IDs in shell and MCP.

**Evidence.** [obs] 2.1.347 and 0.179.0, `3cf8078f3^:docs/plans/agent-operations/README.md:199`. [mine] again on 2.1.354: my
environment holds c751a0e2…, the session named in the plan. The manager removed four such variables before launching
(crates/orchestration/src/investigations/drive.rs, `prepare`; list in ground.rs, `SESSION_VARIABLES`).

**Held?** No. **Destination.** native-agents.md, "What else is in context at the start".

> - **The session identifier.** A Claude Code agent's commands carry the same
>   `CLAUDE_CODE_SESSION_ID` as the main session, on 2.1.347 and 2.1.354. A
>   tool cannot use it to tell them apart, and a separate harness process
>   started from there inherits it.

---

### F12. If we ever launch workers from our own program again

Our own launcher settled questions that are easy to get wrong and expensive to rediscover. Keep *one* subject with the lessons and a
pointer to the code. Everything in it is [obs] or [test] here.

**Destination.** New grounding subject in methodology (or beside `design@knowledge-architect@supported-clients`), `subject:lessons-of-our-own-launcher`.

> ## What launching our own workers taught us `subject:lessons-of-our-own-launcher`
>
> From 17 to 22 December 2026 we ran Claude Code and Codex as separate
> processes. We stopped because maintaining it cost too much for our means.
> The code is at 3073f9161 under crates/agents, crates/execution,
> crates/harnesses, crates/orchestration and crates/cli/src/cli/operation.
>
> | Question | What we learnt |
> | --- | --- |
> | Did it start? | Record the intent before launching. After a crash in between, the launch is unknown and only evidence from the machine permits another. |
> | Is this a retry? | Two identical requests can be deliberate. Recognise a retry by the identity of the request, never by its text. |
> | Did it answer? | Keep the answer, the exit status and the end of the work apart. A failed exit can follow a good report, and a clean one can carry none. |
> | What should the answer look like? | Ask for ordinary text. We first required a JSON object. That made a long report depend on correct escaping, and the worker had to classify what the caller could judge better. One marker on the first line for “I need your judgement” was enough. |
> | Which program checks the result? | Give the worker a copy of the program that launched it. A build in its checkout, or one replaced during the run, can apply other rules. Check the bytes again after it stops. |
> | What did the caller approve? | Offer a fingerprint of the resolved assignments and refuse to launch if they changed since the preview. |
> | What survives the caller? | Let each worker finish without its coordinator. When recovering, keep polling a worker whose supervisor died. Treating it as an error once left others queued and a checkout locked. |
> | Can it see our tools? | The Codex sandbox hid the directory of the supervising process, so a path through /proc failed. |
> | Can it take its instructions from elsewhere? | A new conversation still loads instruction files from parent directories. It took several settings to prevent this in each harness. |

Sources, in row order: `former design conditional-launch (execution)`; `former design driver-checkpoint (execution)`; crates/agents/src/tests.rs `exit_is_not_delivery`;
commit 9b94c2aa8 and `former design worker-response (agents)`; `former design independent-investigations (orchestration)`, ground.rs `worker_check_and_collection_use_the_frozen_selection`;
operation.rs `--expect`; `former design coordinator-recovery (orchestration)`; commit f34e560dc; crates/harnesses/claude design `independent-print`.
Execution and harness rows overlap with the other harvests. Merge rather than duplicate.

Two finer points for that subject if there is room: release the coordinator lock *before* re-reading the state, or an answer published at that moment is lost
(general.md:84, test `coordinator_loss_and_racing_recovery`); and a deadline that includes waiting for a serialised build shortens the last worker's time (general.md:91).

---

### F13. What to look at when a run seems too short

**Statement.** Counting activity from a transcript misleads in four ways. One Claude assistant message can span several rows and request several tools.
Provider metadata repeats requests. One shell command can read many revisions, and a failed search can be evidence. A continued
exchange shows only its own requests. A minimum number of calls would reward pointless work.
The owner's prompt was four historical searches that finished surprisingly fast, because the caller had limited their tools and sources.

**Evidence** [obs]. `worker-activity-beside-reports`. **Held?** No (searched crates/transcript for rows, message and tool counts).

**Destination.** Keep the issue, move to transcript, retitle "Show how much an agent did beside what it reported". `transcript show --subagents --tools` already gives the raw material, so this now needs no manager.

---

### F14. Dividing a register: what the partition and the worksheet showed

- Withhold nothing silently: an entry without an identifier vanished from every portion. **Held**, `design@query@register-partitions`.
- The portion comes from the working tree, the reader's checkout from a commit. **Held** there, but as "The assignment tells the worker so".
  That sentence becomes **false** when operation.rs:384 goes. Say instead:
  > A portion can contain edits that have not been committed. A reader's
  > checkout is at a commit and may differ. Say so in the assignment, and save
  > the portion as a file in the reader's scratch directory.
- A form with one heading per entry was optional and never used in 46 operations (material/usage.md). It proves that each heading has text. Keep one sentence there:
  > We once offered a form with a heading per entry and a check that each was
  > filled. Nobody used it in 46 operations, and it could not show that the
  > entries had been read.
- The only test that `klarch partition` works with no harness enabled is `partition_without_workers` in ground.rs:90. **Move it**. Plan step 6 already says so.

---

### F15. Whose evidence may an investigator see?

**Statement.** Someone reconstructing a decision may need the owner's words. Someone judging the same proposal afresh can be led by them. So searches
got the conversation on request, reviews by default, always cut at the moment of launch, and both caller and worker were told the same about what was supplied.

**Evidence.** `former design operation-host (cli)`, "Which evidence can the investigator use?". **Held?** Mostly: `independent-judgement`, "Why keep access to evidence…", and investigate.md.
What is missing is the **cut-off**: two readers launched together but reading a live transcript at different times see different conversations.

**Destination.** review.md, transcript paragraph: "Name the last line to read as well, so that a later reader sees the same exchange." (`transcript show --to-line` exists.)

---

### F16. A server that answers through MCP

The plan keeps "record queries through MCP" open and removes the server. Lessons worth one paragraph beside that question
(plan now, `register@cli@issue` or `former design bounded-answer (methodology)` later):

- Non-interactive Codex 0.177.4 blocked on approval of MCP tools, even for reads. [obs] crates/cli/README.md:581, `b6ce331ed^:…/final-integration/README.md`.
- Reading the next page must never repeat the call that produced it. [test] `operation_pages_cannot_repeat_a_launch`.
- Bind a long-lived server to the executable's hash, checkout and branch, and check on each call, because a rebuild keeps the path and version. `former design server-binding (cli)`.
- Reject a truncated frame whole, so that a suffix cannot become a request. `former design workflow-interface (cli)`.

`former design workflow-interface (cli)` is also cited by docs/design/components.md:491 and naming-and-packaging.md:98.
`tool-responses.md` describes only MCP pages for operations and the journal, so the whole file loses its subject. Its trial results are in `workflow-probes`.

---

### F17. Cache shares seen with many similar agents

1,241 searchers: cached share of input 14.81% on the first request, 91.15% later. 960 reviewers: 4.34% and 97.08%. The median first reviewer request read nothing from cache
and wrote about 39,286 tokens. A shared prefix alone did not reliably give hits across different assignments. [obs], Opus 5.5, before 17 December 2026.
`b6ce331ed^:docs/plans/milestones/executable-methodology/worker-backend/README.md:66`, `3cf8078f3^:docs/plans/agent-operations/README.md:202`. **Not held.**
Use: starting an agent costs a full prefix, going back to one is nearly all cache. A reason to prefer continuation. Low priority. Two lines in native-agents.md, "Scale and continuation".

### F18. An answer may be a refusal

A Claude repair run returned a partial answer citing a safety intervention (mixed-execution slice of the same plan, `b6ce331ed^`). One case, no detail. **Not held.** One clause in F4's method text would do ("or declined part of it"). Optional.

---

## 2. Open issues, one by one

### crates/agents

| Issue | Still matters? | Verdict |
| --- | --- | --- |
| `a-subagent-hung-on-a-command-reading-stdin…` | **No, on Claude Code.** Its own closing condition was "a harness that ends a command reading stdin with no input". [mine] on 2.1.354, stdin of a Bash call is /dev/null in the foreground and in the background, and `cat` returned at once. The tool also limits a foreground command to 2 minutes by default (10 at most) and a background one to 30 minutes by default (2 hours at most) [doc, the tool's own description in this session]. A 53 minute wait can no longer happen by default in the foreground. | **Close.** Keep one sentence in F1's grounding subject: "On 2.1.354 a command that reads standard input gets end of file at once. On 5 December 2026 one had waited 53 minutes until the owner asked." Codex is untested. The more general point, that the owner noticed before the session did, is in F10. |

### crates/orchestration

| Issue | Still true with native agents? | Verdict |
| --- | --- | --- |
| `orchestration-ownership` | Answered by the decision to remove. | **Close** with the removal. The answer is in the plan. When the plan retires, its reasons need a home: F12's opening, or `design@knowledge-architect@supported-clients`. engineering-knowledge/foundations.md:186 cites it. |
| `a-failed-worker-s-error-names-neither-its-cause…` | The commands disappear. The general remark, that success of the outer process does not free the slot, is in `worker-lifetime-delivery`. | **Close.** |
| `additional-investigation-questions` | The tool half is void. The rest is a matter of writing the assignment. investigate.md already tells investigators to notice discoveries beyond the question. | **Close.** One caution is worth a clause if the caller likes it: a side question gives leads and never coverage. |
| `worker-activity-beside-reports` | Yes. Two subjects in one. | **Split.** Activity to transcript (F13). Deadline and continuation to the method and grounding (F4). verification-and-use-of-documented-tools.md:27 cites it. |
| `review-input-can-exceed-a-workers-context` | Yes, unchanged. A native reviewer reads the same diff. 7.5 MB (binary, full index), 8.8 MB without rename detection. Still no estimate before launch, and "a well-formed reply cannot prove the patch was read" is F3 again. review.md says to split a large refactor. | **Move** to methodology, drop the preview. when-should-a-refactor-share-one-branch.md:64 cites it. |
| `dispatched-agents-write-their-report-as-they-work` | Partly answered. Agents write report.md, at the end. F4 is the first evidence for writing earlier: one saved report survived a cut-off, two unsaved ones did not. | **Move** to methodology with that evidence, or **close** if F4's sentence on saving sections is adopted. I favour closing. Preserve the untried half in one line there: a verifier annotates the report and receives the original assignment. |
| `visibility-of-investigator-context` | Mostly reversed. The main session writes the assignment again, which is what the owner missed. Remaining: what the harness adds without saying so (owner's messages, personal CLAUDE.md, the edition of AGENTS.md). | **Close**, after repointing. independent-scrutiny.md:302 can cite `grounding@methodology@native-agent-definitions`. selection.md:84 changes with F14. Preserve this sentence: a report that seems to confirm the caller's view may echo an assumption that was in its assignment. I found it in no surviving text. Good place: `weighing-investigation-results`. |
| `a-searcher-takes-a-truncated-shell-read…` | The cause is still there for any native agent that uses the shell. The checker it accuses is gone. | **Close into grounding** (F3). the-issue-listing-exceeds-one-tool-result.md:26 cites it. |
| `a-dispatched-agent-can-hand-back…` | **Yes, more than before.** All its cases are native agents. | **Keep and move** to methodology (F10). working-with-owners-and-agents.md:110 cites it. |
| `review-briefs-recur…` | **Yes, again.** Its premise was hand-written briefs, and we are back to them. | **Close into the method** (F6), which answers it. If F6 is not adopted, move it to methodology. engineering-knowledge/authoring.md:84 cites it. |
| `a-record-search-misses-what-is-added-after-it` | The lesson is adopted. The cases are evidence. | **Close into grounding** (F8). Three citations to repoint. |

### crates/cli, for the operation commands

| Issue | Verdict |
| --- | --- |
| `transcript-tool-discovery` | Closes with the journal. The reviewers needed an identifier because the journal's reader hid the calls. `transcript show --tools` prints the calls themselves over a range of lines, and `--json` adds `tool_id` (crates/transcript/src/command.rs:755). |
| `the-workflow-commands-cost-more-typing…` | **Close.** The identifiers go away. |

---

## 3. Survivors that will become false or lose their explanation

`cargo klarch check` reports the citations. It cannot report the prose. Each of these needs an edit in the removal commit.

| Where | What breaks |
| --- | --- |
| working-with-owners-and-agents.md:92, 134, 157 | "A managed worker runs inside a scope we can inspect"; cites `launching-routes-say-so` and `conditional-launch` as the explanation |
| docs/design/tools-and-workflow/what-the-tools-and-the-workflow-hold-to-together.md:334-341 | "For a managed attempt…". This is the argument of `principle@managed-resource-lifetime` |
| delivering-instructions.md:161 | "A managed worker takes its role from that revision". With it goes the only route that delivered the role of the reviewed commit. Say that none does today |
| investigation-and-review.md:331 | `former design worker-request (agents)` holds the *reason* why only the role and the assignment can make a method binding: treating everything as evidence stops a worker using a method, treating everything as binding lets an old plan redirect it. **Copy that argument here.** The roles carry the rule without the reason |
| scratch-directories.md:73, taking-a-slot.md:209 | "Managed workers preserve reports…", "Managed workers leave Cargo parallelism alone" |
| selection.md, "Divide a declared scope" and :80 | "The assignment tells the worker so" (F14) |
| tool-responses.md | its whole subject (F16) |
| assumptions `cooperative-participants` | loses its application in `review-scope` |
| docs/open-issues/shared-knowledge-of-git-and-agent-operations.md | its second proposal groups four removed crates. What remains of it is transcript and the native-agent grounding |
| .knowledge-architect/release.md:50 | greps the two crates' sources |
| crates/testing/tests/binary.rs:89, 94 | crate lists |

`former design launching-routes-say-so (cli)` argues that a permission system of ours is declined because access is not authority. That argument is held by
`routine-tool-permissions`. Its other half (the help of `take`, `release` and `prune` says that a released slot is discarded) concerns commands that **stay**, and a test covers both. Move that half to worktree-pool.

---

## 4. Considered and judged not worth keeping

Challenge these if you disagree.

| Item | Why it can go |
| --- | --- |
| Rust shapes of requests, events, bindings, batches, attempts | Git keeps them. F12 keeps the distinctions |
| 16 MiB capture limit, anonymous files, polling intervals, file collection limits, symlink refusal | Mechanics of one implementation. A new one would meet its own limits |
| Legacy reader of the Work database | Read a store no release ever shipped |
| Session id collision between two test workers | Artefact of fixtures. crates/execution, other harvest |
| Default of 20 workers, capacity accounting | "An owner preference", never measured. Harnesses set their own |
| Windows path separator in a refused output (4a55080fe) | A test repair |
| Work commands, paging of concerns, exhausted attempt counters (deleted issues of 5f883f650) | Defects of a ledger retired twice over. F7 and F9 keep what they showed |
| Lens duplication, workflow script tests, intake assembly (deleted at 1c50685b4) | About procedures that no longer exist. Their counts are in `grounding@methodology@audit-findings` |
| Serialised preparation builds | worktree-pool's `slot-persistence` already advises staggering builds, with the three memory incidents |
| "Three attempts at most" for a report | A bound that itself stalled a review (F9) |
| Codex workspace limits on `.git`, no shell network | Belongs to the harness crates, other harvest. **Check that it is kept there.** It matters to native Codex reviewers who build or commit |
| Role from the reviewed commit, fails if missing | review.md covers the native equivalent, with its weaker guarantee stated |

---

## 5. What I examined, and gaps

**Read completely:** every source, test, README, changelog, design and issue file of both crates; cli operation.rs and operation/*.rs;
ground.rs; crates/cli/docs/design/general.md and the cli README; the native-delegation plan with its inventory, usage, history and capability reports.

**History:** the messages of all 79 commits touching these paths. The design and issues as they stood before
5f883f650, 47230a406 and 1c50685b4. **Not every patch line by line:** for the deleted Rust of the first design
(ground, review, audit, worker, inspect) I read comments and long strings, and one file in part. For the
retired plans I read the slices on workers, search, verification and integration, not their transcripts.

**Surviving record:** the methodology grounding on harnesses and workflow use, most of the methodology design on review, investigation, delivery and
working with agents, the worktree-pool design, review.md, most of investigate.md, one role. Then searches by concept. "Not held" means neither
reading nor those searches found it. The history and record methods I did not reread.

**Probes today:** Bash tool of Claude Code 2.1.354 inside this session only. No other agent launched, no paid run, nothing on Codex.
Two read-only requests to the public issue tracker of Claude Code. My probe processes have ended.

**Doubts that could change something**
- F1's listing by `CLAUDE_CODE_SESSION_ID` was tried once with one child.
- F5's danger of a reused slot is inferred.
- F4's numbers come from separate `claude -p` processes. The trial of 23 December shows that finished native agents can be continued. Nobody has continued a native agent that was cut off.
- The upstream issues say nothing about whether 2.1.354 changed the behaviour. The reproduction was on earlier versions.
- F8: the issue itself says that the search of its first instance had been given the work, and that for one other nobody checked what the search had graded. Hence "nearly all".
