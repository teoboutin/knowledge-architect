# Does the removal keep what the rest of the deleted code knew?

Project record review, 23 December 2026. Branch at b12a4c8656a3 against
origin/main 3073f9161, read in pool slot 3.

**Questions.** Is each useful finding still held where a reader would look? Is
it accurate, with its version and limits? Which conclusions elsewhere no longer
hold, and which deleted reasons still apply to code that remains?

**Scope.** crates/orchestration, execution, journal, local-state, the cli's
operation, journal and capture modules, crates/testing/tests/ground.rs,
transcript, worktree-pool, docs/design/components.md, crates/cli/docs.
Adapters, crates/agents and the MCP server belong to another reader.

## Answer

The removal keeps nearly everything worth keeping, in places that outlive the
plan. I found one loss that matters. A known fact about Codex stayed in the plan
only, and the review method now gives advice that this fact breaks. Two smaller
corrections follow. The rest can go.

## 1. Defect: the check for leftover processes always passes inside Codex's sandbox

**Where.** crates/knowledge/methodology/src/handbook/bundle/review.md, "Collect the
report before releasing the checkout", published as
.knowledge-architect/handbook/methods/review.md:273. Also
docs/grounding/process-supervision.md, `termination-evidence`, and
crates/harnesses/docs/grounding/headless-runs.md, "What the Codex sandbox refused".

**What happens.** The method says to list what still runs in a slot with
`find /proc … -name cwd …` and then to release the slot. Codex runs a sandboxed
command in a process namespace of its own. The command sees only itself.

Reproduced with Codex 0.179.0, no model involved. A `sleep` of mine was running in
my scratch directory W. The search ran from `/`.

| Where the search ran | Processes visible | Did it list the sleep? | Exit status |
| --- | ---: | --- | ---: |
| Outside | 583 | Yes | not recorded |
| `codex sandbox -c 'sandbox_mode="read-only"' -- …` | 5 | No | 0 |
| `… "workspace-write"` | 5 | No | 0 |
| `… "danger-full-access"` | 606 | Yes | 1 |

In the two sandboxed rows the search listed only /proc/1/cwd, a process of the
sandbox itself. `systemctl --user is-active` failed there too, so the scope route
in the same grounding subject is also closed.

**Consequence.** A Codex main session follows the method, sees nothing of the
agent's, and releases a slot that a command may still be using. The next take
discards its contents. The empty result looks the same as a true one.

**We knew.** The deleted `design@orchestration@coordinator-recovery` said “The
installed Codex sandbox also hid the supervisor's process directory in a shell
probe” (commit f34e560dc). material/removal/execution.md, finding 2, drew the
right conclusion, “an agent inside it may find nothing”, and workers.md, F12, has
it too. Neither reached the grounding or the method. process-supervision.md
says only that the sandbox “may not reach the user manager”, about another
command.

**What limits it.** In one trial a background child, and one started with
`setsid`, did not outlive the sandboxed command that started them. So leftovers
of an ordinary sandboxed command may be rarer on Codex. The check still misses a
command that is running now, one approved to run outside the sandbox, and
anything another session runs in the slot. I used `codex sandbox` and not a
live `codex exec` session. The project's own probe of December met the same
hiding in a worker.

**What would settle it.** Say in the method that a sandboxed Codex command cannot
answer this, and what to do then, such as asking for the check to run outside
the sandbox. Record the fact under “What the Codex sandbox refused”. A quick
self-test is whether the search can see a process known to run outside.

### The same fact reaches code nobody touched

`process_is_alive` in crates/mutate/src/harness.rs:436 tests /proc/PID on Linux.
In the sandbox, the PID of a live outside process read as gone. `cargo x mutate
restore` run there would then put a file back under a run that is still going.
The reverse also follows: a sandboxed run records a small PID, which outside
belongs to a kernel thread and reads as alive. I tested the PID lookup, and
inferred what `restore` does from the code.

This was so before the branch. It bears on
`issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`, whose title and text
take Linux as sound, and on `issue@mutate@a-reused-pid-reads-as-a-live-run`, whose
lead, a file lock, would avoid it. A line in either issue is enough.

## 2. Inaccurate: who kills what when memory runs out

**Where.** docs/grounding/process-supervision.md, `memory-exhaustion`.

The page gives one mechanism. The kernel kills a process of a scope, and systemd
stops the rest because `OOMPolicy` defaults to `stop`. Its row for 21 December
illustrates this with a worker killed alone. The system journal says otherwise.

    17:57:14 klarch-c4aa….scope: systemd-oomd killed some process(es) in this unit.
    17:57:14 systemd-oomd: Considered 75 cgroups for killing, top candidates were: …

systemd-oomd is a second killer. It chooses a whole control group under memory
pressure. `oomctl` on this machine lists user@1000.service as monitored, with a
limit of 50% for 20 seconds, so a terminal's scope can be a candidate as well.
23 December does fit the page. The kernel killed a `klarch` process of 15.5 GB and
the terminal scope failed with `oom-kill` 90 seconds later.

**Consequence.** A reader who sets `OOMPolicy=continue`, which the page shows
working, would think the terminal safe. I expect that it does not stop
systemd-oomd, and have not tried it. The main advice, a limited scope for the
heavy command, helps against both. material/removal/execution.md, finding 1,
names systemd-oomd. The grounding dropped it.

**Repair.** Name the killer in the row and add a sentence on the second mechanism.

## 3. Small corrections

- **knowledge-architect.toml:51.** “Either adapter can carry a review or search
  here.” There are no adapters. The setting now chooses which harnesses get our
  definitions.
- **`systemctl --user is-active <name>.scope`** prints `inactive` for a scope that
  never existed, with exit status 4. A mistyped name looks like the end of the
  work. One clause in `termination-evidence` would do.

## 4. Held only in the plan

These are in docs/plans/native-delegation/material/removal/ and nowhere that
lasts. I give my view of each.

| What | Where in the plan | Worth moving? |
| --- | --- | --- |
| Codex's sandbox hides outside processes | execution.md 2, workers.md F12 | **Yes.** Finding 1 |
| systemd-oomd killed the worker on 21 December | execution.md 1 | **Yes.** Finding 2 |
| `worktree release` could itself name the processes still working in the slot | workers.md F1 | **Yes, as an issue of worktree-pool.** Our launcher was the only program that tied a release to evidence of termination. `principle@managed-resource-lifetime` asks this of the tool that controls a resource, and now only prose does it. It would meet finding 1 inside Codex. |
| A report that seems to confirm the caller's view may echo an assumption in its assignment | workers.md, on `visibility-of-investigator-context` | One sentence in `weighing-investigation-results`. `independent-scrutiny.md` covers what a harness adds to a reader, and not this misreading of the reply. |
| `RuntimeMaxSec=` ends a scope whose launcher has died | execution.md 5 | Optional, one row among the traps. No test ever reached it. |
| A killed Claude Code session, when resumed, gains a message on the user channel that nobody wrote | journal.md F10 | Optional. `headless-resumption` keeps the useful half, that the outcome of the last command is unknown. |
| /proc/self/exe still starts the original after a rebuild | journal.md F12 | No. The table of launcher lessons keeps the consequence. |
| Shared bytes under one name do not show who owns them | execution.md 9 | No, until something stores shared content again |

## 5. What I listed before opening the inventories, and where it went

| From the deleted code | Now |
| --- | --- |
| A descendant outlives its leader. A scope accounts for it. | `termination-evidence`. Retried with `setsid`: `active`, then `inactive`. |
| `systemd-run` expands variables, `flock` passes its lock on, a pipe to a lost launcher breaks | The scope traps and `termination-evidence`. I retried the first two and both hold. |
| Permission to start is withdrawn before looking for the worker | The launcher table, and the principle on managed resources |
| Save the intention, never relaunch on silence, identical requests can both be meant | `lessons-of-our-launcher`, `worker-lifetime-delivery` |
| Release the coordinator's lock, then look once more | Dropped. Specific to that code. |
| SQLite: a journal with no link, an orphaned journal deleted, `BEGIN IMMEDIATE` on a read-only connection | `sqlite-between-processes`. I retried the last two on 3.46.1 and both hold. |
| Bytes before the reference to them | `design@create@replace-input` |
| Both session variables can be present | `session-identity`, with counts |
| Three of six runs cut off at 900 seconds, and what resuming them took | `headless-resumption`. The figures match the source. |
| Reading a transcript while it grows, half-written last lines | `issue@transcript@a-live-session-reports-its-unfinished-end-as-a-gap`, with a pointer to live.rs |
| A recorded `user` role is no attribution | The transcript design, and a new test |
| One Codex answer in three event types, and a whole MCP call | A new test. Ours in live/tests.rs was the only one before. |
| A take warns even when it fails | A new test in take.rs |
| `partition` needs no harness | partition.rs |
| A lease can exist before Git has finished | leases.md |
| “Two test workers reported the same session ID” | Rightly dropped. The inventory found that both were scripted stand-ins. |
| Default of twenty workers, capture limits, checkpoints, the old Work reader | Rightly dropped |

## 6. Issues and design subjects

I compared each deleted issue of these components with what replaced it.

| Deleted | Verdict |
| --- | --- |
| a-record-search-misses-what-is-added-after-it | 2, 4, 3, 4 and 12 cases make the 25 now claimed. “In nearly all” respects the source's doubt about the first. The full list has a working `git show`. |
| a-searcher-takes-a-truncated-shell-read… | Accurate. The untried remedies went. They concerned a tool that is gone. |
| a-dispatched-agent-can-hand-back… | Moved. Dates, costs and both upstream reports match. |
| worker-activity-beside-reports | Split well between an issue and grounding |
| review-input-can-exceed-a-workers-context | Moved, still true |
| review-briefs-recur… | Now evidence, plus advice in the review method |
| visibility-of-investigator-context | Closed. One sentence is missing, see section 4. |
| dispatched-agents-write-their-report-as-they-work | Answered by “ask for sections to be saved”. The idea of a verifier annotating the report is gone. Nobody tried it. |
| disappearing-sqlite-journal | Closed with a stronger measurement. Its warning reached crates/knowledge/check/src/commands/apply.rs, the one surviving check of the kind. |
| orchestration-ownership, lost-launch-responses, a-failed-worker-s-error…, additional-investigation-questions, retaining-local-evidence, both cli issues | Nothing remains to act on |

The design subjects removed from components.md, crates/cli/docs and the transcript
design argue for parts that are gone. Where a reason also served something that
stays, it moved. The help of `worktree take`, `release` and `prune` still has its
test, in crates/cli/src/main.rs:304, as leases.md says. `design@knowledge-architect@supported-clients`
keeps why we stopped launching workers, so that does not depend on the plan.

`cargo klarch check` passes in this checkout.

## Coverage and limits

- I read the sources of execution, journal and local-state, the designs and issues
  of all four crates, the operation, journal and capture modules, and the diffs of
  transcript and worktree-pool. In four places I read less. For ground.rs and
  operation.rs I read most and not the end. For the tests of execution's
  contention, and of orchestration, I read names and comments only.
- I read execution.md nearly whole, and most of workers.md, journal.md and
  earlier.md. I left adapters.md to the other reader.
- I confirmed the memory incidents of 21 and 23 December in the system journal.
  I did not check 16 November, the peaks of the 76 workers, or the counts taken
  from the old journal database.
- I ran no test suite.
- Commits cited as `git show` in the grounding are ancestors of 3073f9161.
- My context held a summary of the branch's recent commit titles at the start, and
  I read the commit messages before the deleted sources. The titles name what was
  kept. That limits how unaided the list in section 5 is. It held none of the
  author's conversation.
- All processes I started have ended. The slot has no changes.
