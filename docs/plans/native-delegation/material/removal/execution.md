# What crates/execution and crates/local-state know that would be lost

Investigated on 23 December 2026 at main 3073f9161, slot 3.

**Question.** What do these crates, their history and the crate `work` before
them know that a future contributor could need once they are gone? What does
worktree-pool offer only for them? Do their open issues close?

**Labels.** *Observed* means a run, a test or a log shows it. *Tried here*
means I ran it for this report (commands in the appendix). *Documented*
means an external manual says so. *Assumed* means the code relies on it and
nothing I found shows it.

## Conclusions

1. **The most valuable knowledge was in no record.** Managed workers ran in a
   systemd scope of their own. When memory ran out, only that worker died.
   Harness agents and their builds share the main session's terminal scope,
   and systemd stops the whole scope after one process in it is killed. This
   has already ended the owner's terminals on 16 November and 23 December 2026
   (finding 1).
2. The crates' own design is brief and mostly describes the mechanism. The
   reusable part is about ten facts on process supervision, four on SQLite and
   files, and two on Claude Code. The surviving record holds little of it.
3. **One sentence must not be carried over as a harness fact.** "Two test
   workers reported the same session ID during a sandbox probe" describes a
   scripted stand-in (see "Corrections").
4. In worktree-pool, five items lose every caller. The compiler will not say
   so while they stay `pub`.
5. Both open issues close. Each leaves one fact worth moving.

I propose one new grounding file at the root,
**docs/grounding/process-supervision.md**, because worktree-pool, gates, mutate and
the review method all meet these facts and none owns them. Wording is below
each finding. It is a draft for the caller to edit.

## Findings, by value

### 1. Memory exhaustion takes the whole terminal session, unless the heavy process has its own scope

**Finding.** On a systemd desktop, a terminal tab is one scope. The harness,
its agents and every command they start are in it. Its `OOMPolicy` is `stop`,
the systemd default. If the kernel kills one process in the scope for
memory, systemd then terminates all the others, the main session included.
A command started with `systemd-run --user --scope` has a scope of its own and
dies alone.

**Evidence, observed** (user and kernel journals of this machine, Ubuntu, systemd
259, 30 GB of memory)

| When | What happened |
| --- | --- |
| 21 Dec 2026, 17:57 | Memory ran out machine-wide. Two rust-analyzer processes held 4.1 and 2.0 GB. systemd-oomd killed worker scope `klarch-c4aa4408…` (3 GB peak). The Codex session that launched it lived on and resumed the same conversation 18 seconds later. The store has it as "signal 9" (conversation 08320e16). Nobody had recorded the cause. |
| 23 Dec 2026, 13:54 | Two `klarch` processes held 14.8 and 11.4 GB. The kernel killed some processes in the terminal's scope. systemd then stopped the scope, waited 90 s and killed the shell. The scope had lived almost 27 hours. |
| 16 Nov 2026, 10:10 | Same sequence on two terminal scopes, a `claude` process among those killed. This is the incident the pool design knows as eleven cold builds. |
| 23 Dec 2026, 15:51 | A reviewer ran `cargo x transcript-kinds` in its own scope with `MemoryMax=6G`. It was killed after 3.6 s and nothing else was. |

- *Tried here.* In a scope limited to 150 MB, one Python process exceeded the
  limit. The sibling `sleep` and the parent shell were terminated too, and the
  scope exited 143. With `-p OOMPolicy=continue` the shell carried on.
- *Tried here.* `systemctl --user show <this terminal's scope>` prints
  `OOMPolicy=stop`. `/proc/self/cgroup` of an agent's shell names the terminal's scope.
- *Documented.* systemd.scope(5), `OOMPolicy=`, since version 253.
- **How much workers used**, observed on 76 worker scopes from 20 to 22
  December: median peak 1.0 GB, 30 above 1 GB, 3 above 4 GB, highest 6.5 GB.
  Builds are included.

**Does the record hold it?** In part. `design@worktree-pool@slot-persistence`
and `design@worktree-pool@build-jobs-bound` hold the November incident.
`design@transcript@one-file-in-memory` holds the December cause in `transcript
list`. None says why one process ends the whole session, or how to prevent it.
The plan's table of what the manager gave us does not list this protection.

**Who needs it.** Anyone running agents or builds in parallel, more now that
native agents are the usual route. Also whoever takes up
`issue@worktree-pool@the-job-count-divides-the-machine-among-one-take-not-among-every-live-lease`.

**Destination.** Grounding (new file), a link from that issue, whose stated reopening
condition is met by "a report of a machine run out of memory", and one line in setup or
the review method. Whether a slot's build should get a scope by default is a design
choice for the owner.

> ## What dies when memory runs out `subject:memory-exhaustion`
>
> On a systemd desktop a terminal tab is one scope. A harness, its agents
> and every build they start share it. After the kernel kills one process
> of a scope for memory, systemd stops the rest, because `OOMPolicy`
> defaults to `stop`. The main session ends with the build.
>
> We saw this on 16 November and 23 December 2026. On 21 December a worker
> with a scope of its own was killed and the session that launched it
> carried on.
>
> Give a heavy command its own scope and a limit.
>
> ```sh
> systemd-run --user --scope --expand-environment=no -p MemoryMax=8G -- cargo test
> ```
>
> Over 76 review and search workers, builds included, the median peak was
> 1 GB, three passed 4 GB and the highest reached 6.5 GB. Observed with
> systemd 259 on a machine with 30 GB. We have not tried this from inside
> the Codex sandbox, which may not reach the user manager.

### 2. How to tell that work has stopped

**Finding.** No single usual sign is enough.

| Sign | Why it can mislead | Basis |
| --- | --- | --- |
| The process exited 0 | A background child can go on using the checkout | Test `descendants_keep_the_scope_after_leader_exit`, execution/src/tests/linux.rs:248. Two incidents with native agents in `design@methodology@worker-lifetime-delivery` |
| The process group is empty | A child started with `setsid` has left it. *Tried here*: the group answered "no such process" while the scope stayed `active` | agents/src/process.rs:47 says so. Tried here |
| The PID is gone or alive | PIDs are reused. Compare the boot id and the start time too | scope.rs:29-65. *Assumed*, no reuse was seen |
| systemd says the scope is inactive or failed | The code also reads `cgroup.events` for `populated 0` before trusting it | scope.rs:66-102. *Assumed* necessary, no run shows a populated inactive scope |
| A search for the slot's path in command lines | A process can sit in the directory without naming it. *Tried here*: `pgrep -af <slot>` found nothing, the working directory search found it | Tried here |

A control group cannot be left by forking or `setsid`, which is why a scope
answers the question and a process group does not.

**Does the record hold it?** The review method says to check that the agent and its
commands have ended, and `design@methodology@worker-lifetime-delivery` says to
"examine the processes". The design knows that a clean exit is not enough. Neither
says how to look. The process group limit is only in crates/agents, which goes too.

**Who needs it.** Every main session, before `worktree release`.

**Destination.** Grounding, and the command in the review method beside "Collect the
report before releasing the checkout". Limits: Linux only, sees only your own
processes, and a process can use the slot from another directory. The Codex
sandbox hid outside processes in one probe (f34e560dc), so an agent inside it may
find nothing.

> ## Has the work really stopped? `subject:termination-evidence`
>
> A clean exit leaves background children running. A process group misses
> a child that called `setsid`. A PID can be reused, so compare the boot
> id and the start time in /proc/PID/stat as well. That file's second field
> can contain spaces and parentheses. Read from the last `)`.
>
> List the processes working in a slot with
>
> ```sh
> find /proc -maxdepth 2 -name cwd \( -lname '<slot>' -o -lname '<slot>/*' \) 2>/dev/null
> ```
>
> `pgrep -af <slot>` misses a process that never names the path. Neither
> sees a process that works on the slot from elsewhere. A systemd scope
> does account for every descendant. `systemctl --user is-active
> <name>.scope` stays `active` until the last one ends.

### 3. A child left in the background holds the output pipe open

**Finding.** Reading a child's output through a pipe ends only when every process
holding the pipe has closed it. One background grandchild delays the reader for as
long as it lives.

**Evidence.** *Tried here* against surviving code: `run_captured` of
crates/gates/src/process.rs, with `sh -c '(sleep 3; echo late) & echo early'`,
returned after 3.0 s with both lines. A gate whose tests leave a server running would
wait for ever, with no message. The deleted crates avoided it with files
(agents/src/process.rs:1, `former design cli-supervision (agents)`).

**Does the record hold it?** Only the other half. `design@gates@streams-through-two-pipes`
rejects a file because it drops a descendant's late output. It does not say that the
pipes wait for it. With both, a reader can weigh the choice.

**Who needs it.** gates, and any project command that uses its helper.

**Destination.** One paragraph in `design@gates@streams-through-two-pipes`. No defect
has been reported, so I propose no change in behaviour.

> The pipes have a cost of their own. The run waits until every process
> holding them has closed them. With `sh -c '(sleep 3; echo late) & echo
> early'` the helper returned after three seconds. A test that leaves a
> server running would hold its gate until someone stops the server.

### 4. What Claude Code does when stopped, and what a resumed session still has

**Finding, observed** with Claude Code 2.1.353, `claude -p --output-format stream-json`

- On SIGTERM it exits with code 143 and prints no `result` row (3 of 3). On
  SIGKILL there is no `result` row either (1 of 1). The session id is in the first
  row. In all four files the last row was complete.
- `--resume <id>` then worked after both signals (2 after SIGTERM, 1 after SIGKILL),
  from a new directory. The replies used evidence gathered before the interruption.
- `total_cost_usd` and `modelUsage` count the whole session after a resume, while
  `usage` counts only the last run. For 58abfb4c the total was 1.69, then 2.14.
  After SIGTERM the earlier cost was included (11.58 for a run of five turns).
  After SIGKILL it was missing (0.32, matching the second run alone).

**Evidence.** Local operation store, conversations 248ef7d0, 48440048, e311ab3a,
08320e16, 58abfb4c, 9b216dc0, b4868b4a. The store is private and ignored by Git, so
this report may be the last place that states it.

**Does the record hold it?** `issue@transcript@worker-activity-beside-reports` says two
timed-out searches continued under the same ids, and goes with its crate.
`grounding@methodology@native-agent-definitions` covers going back to a *finished* agent.
Exit codes, interruption by a signal and the meaning of the cost fields are nowhere.

**Who needs it.** Anyone running `claude -p` by hand, after a crash, or measuring cost.

**Destination.** `grounding-area@methodology@native-agents`, a new subject. The caller
should compare it with what the harness investigators propose.

> ## An interrupted `claude -p` run can be resumed `subject:interrupted-print-run`
>
> Observed with Claude Code 2.1.353 on Linux in December 2026.
>
> A run stopped with SIGTERM exits with code 143. Neither SIGTERM nor
> SIGKILL leaves a `result` row in the JSON stream. Take the session id
> from the first row. `--resume` recovered the conversation in three of
> three trials, one of them after SIGKILL, and the agent finished its report
> from what it had already found. Try this before paying for the work again.
>
> After a resume, `total_cost_usd` and `modelUsage` cover the whole session
> and `usage` covers the last run. Do not add up the totals of two runs.
> The cost of a run ended by SIGKILL was missing from the total.

### 5. Traps in `systemd-run --scope` and in capturing from a shell

| Fact | Basis |
| --- | --- |
| `systemd-run` expands `$HOME`, `${HOME}` and `$$` in arguments, even inside single quotes and even with `--scope`. Pass `--expand-environment=no`. | Documented in systemd-run(1). Test `separate_runner`, linux.rs:65. Tried here. It also spoiled one of my own trials. |
| Stopping a scope kills everything in it, including helpers that save the output. The bytes already written stay, and a completion marker never appears. | Observed: all four interrupted workers were reported as "incomplete (capture limit 16777216 bytes)" with files of 0.5 to 2.4 MB. The wording misled a reader. Tried here. |
| A pipe to the launcher breaks if the launcher dies. Writing to files from inside the scope survives. | Test `runner_loss_does_not_lose_the_live_session_or_launch_again`, linux.rs:91 |
| `RuntimeMaxSec=` works on a scope and bounds a worker whose supervisor has died. | scope.rs:155. Assumed, no test reaches it |
| `flock FILE command` passes the lock to background children. With `-o` the lock ends with the foreground command. | scope.rs:134. Tried here: 3.0 s against 0.0 s |
| A scope needs the systemd user manager. Without the session bus nothing starts. | Test `unavailable_manager_refuses_before_claim`, linux.rs:187 |

**Does the record hold it?** No. **Who needs it.** Anyone following finding 1, and
people who run agents by hand. **Destination.** Grounding, third subject.

> ## Running a command in its own scope `subject:scope-traps`
>
> - `systemd-run` expands `$VARIABLES` in the arguments, even in single
>   quotes. Pass `--expand-environment=no`.
> - Stopping the scope kills every process in it, including one that was
>   saving output. What was written stays. A missing end marker then says
>   that the run was interrupted, and nothing about the size of the output.
> - Write output to files from inside the scope if the launcher may die.
> - `flock` hands its lock to background children. `flock -o` does not.
> - A scope needs the systemd user manager, reached through the session bus.

### 6. Decide, save, then act: starting something you must not start twice

**Finding.** Save the intention before an effect that costs money or cannot be
repeated. After a crash an intention without a result means "unknown". Neither a
timeout nor silence shows that nothing happened. Only outside evidence permits
a second try. A read can simply be repeated. Two identical requests may be two real
requests, so equal content does not identify a retry.

A second race remains. A launcher can be delayed between being started and
entering its scope, so a recovery that finds no scope could be too early. The code
gave each launch a permit file, consumed inside the scope, and recovery removed the
permit *before* looking for the scope.

**Evidence, observed.** `only_an_uncommitted_claim_allows_another_runner`
(contention.rs:64) exits a process before commit, after commit and after a stand-in launch.
Eight competing processes then start one, zero and one worker. For the permit,
`a_delayed_helper_cannot_start_after_revocation` (scope.rs:201). Reasoning in
`design@work@dispatch-intent` (`git show 5f883f650^:crates/work/docs/design.md`), which
has the only table of states and permitted recovery.

**Does the record hold it?** `design@methodology@worker-lifetime-delivery` tells the 2.1
million token story and then cites `former design conditional-launch (execution)` for the reason,
which disappears. `principle@managed-resource-lifetime` covers resources, and its last
paragraph cites the two execution subjects.

**Who needs it.** Main sessions after a lost reply. Any tool of ours that publishes
or releases.

**Destination.** Replace the citation in "Look for the first attempt before paying for a
second" with the reason, and rewrite the last paragraph of `subject:resource-handoff`.

> A launch that got no answer has an unknown outcome. A timeout or a
> missing file cannot show that nothing ran. Look for the session, its
> processes or its report first. Repeating a read costs little. Repeating
> a paid or irreversible action needs evidence that the first one never
> happened.

and for the principle

> Order matters when recovering. A worker can be started and not yet be
> visible. First take away its permission to start, then look for it. A
> check made in the other order can find nothing a moment before the
> worker appears.

### 7. SQLite between processes

Nothing left uses SQLite. This costs little to keep and was expensive to learn.

| Fact | Basis |
| --- | --- |
| **A journal can be seen with zero links.** In rollback mode SQLite deletes the journal at each commit. A process that calls `lstat` on it at that moment can get a link count of 0. "Not one link" does not mean "hard-linked". | Issue `disappearing-sqlite-journal`: 39,249 of 2.8 million with `synchronous=off`. *Tried here*, 5 s on ext4, SQLite 3.46.1: 16,989 of 2.5 million with `off`, and **4,514 of 4.9 million with `full`**, which the issue left open. |
| **Creating a database beside an orphaned journal deletes the journal.** After losing the main file, the journal may be the only evidence. | `design@work@revision-commit` claimed it. *Tried here*: `-journal` and `-wal` both vanished after one `CREATE TABLE`. |
| **A read-only connection accepts `BEGIN IMMEDIATE`.** Only the write fails. Code that creates files inside the transaction creates them first. | `design@work@work-discovery` reports the fixture that did. Tried here. |
| Two hard links to one database get two journals. | Assumed (local-state/src/tests.rs:208). SQLite documents it as a way to corrupt a database. I did not check its page. |
| `application_id` and `user_version` tell another program's file from an older schema. Set both, and upgrade in one immediate transaction. | execution/src/database.rs:15, tests/database.rs:111-155 |

**Destination.** Grounding, fourth subject. The first row also applies to
crates/knowledge/check/src/commands/apply.rs:202, the only surviving `nlink != 1` test.
If another process replaces that file at that instant, the message about "multiple
names" could be wrong. I infer this and have not seen it. A comment there is enough.

> ## SQLite shared by several processes `subject:sqlite-between-processes`
>
> - In rollback mode a journal comes and goes with each commit. Another
>   process can see it with a link count of zero. We counted 4,514 such
>   readings in 4.9 million with full synchronisation. A check for hard
>   links has to accept zero as “being deleted”.
> - Opening a new database beside a journal that outlived its database
>   deletes the journal on the first write. Check for `-journal`, `-wal`
>   and `-shm` first and stop if one stands alone.
> - A read-only connection accepts `BEGIN IMMEDIATE`. Check that you can
>   write before creating files inside a transaction.
>
> Measured with SQLite 3.46.1 on ext4. The former execution store has
> worked examples. Try `git show 3073f9161:crates/execution/src/database.rs`.

### 8. Publishing a file so that a crash cannot leave a broken reference

**Finding.** Write a temporary file in the same directory, sync it, rename it into
place without replacing, sync the directory (Unix), and only then save the
reference to it. An unreferenced file is harmless. A reference to missing bytes is
beyond repair. If the name is taken, verify what is there and never overwrite a
damaged copy.

**Evidence.** local-state/src/artifact.rs:67-96 and its three tests. The protection
against power loss is *assumed*. No test cuts power.

**Does the record hold it?** Partly. crates/create/src/setup.rs (`apply_edit`) does the
temporary file, the sync and the no-replace rename. check's `replace_page` renames
without a sync, which suits files that can be regenerated. The order "bytes before
reference" is stated only in `former design immutable-publication (local-state)`.

**Destination.** Two sentences in `design@create@replace-input`, or the grounding file
if the caller prefers one place. Medium to low value.

> Our writers sync the temporary file but not its directory. That suits
> files Git can restore. If something else will refer to the new file,
> sync the directory too and save the reference last. A file nobody refers
> to is harmless, and a reference to lost bytes cannot be repaired.

### 9. Equal bytes prove neither ownership nor permission to delete

**Finding.** In a store shared by several projects or tools, no user of a file can tell
from its own references that deleting it is safe. The first `work` cleanup had
this fault three ways: ownership passed to another project with the same content, file
names differing by case, and one digest recorded with two lengths.

**Evidence, observed** in review and tests: commit 47c593fda, and
`git show 5f883f650^:crates/work/src/store/tests/cleanup.rs`.

**Does the record hold it?** The principle on protecting project work covers the
attitude, and `design@worktree-pool@pool-location` the same idea for directories ("a
detached checkout alone could belong to someone else"). The shared-content case is
only in `former design immutable-publication (local-state)`.

**Destination.** One row in the design subject on writes that lose nothing. Low to
medium value until someone builds a cache again.

> **Shared content.** Two users can hold the same bytes under one name.
> A tool that sees no reference of its own cannot conclude that the file
> is unused.

### 10. One project seen from several checkouts

**Finding.** The repository alone does not identify a project, since one can hold
several. The principal checkout plus the project's path from the top does. That path must be valid
UTF-8, because a lossy conversion can merge two projects. Moving a project changes its
identity.

**Does the record hold it?** Mostly. `design@worktree-pool@pool-location` holds the
principal checkout, and gates and worktree-pool use `worktree_prefix`. The identity
of nested projects, the UTF-8 reason and case variants of tracked paths are in
`former design shared-location (local-state)`. The case rule is in the code of `indexed_under`
(crates/git/src/listing.rs:247, test at 448).

**Destination.** Two sentences in `design@worktree-pool@pool-location`, for whoever next
shares state across a clone. Low value.

## Corrections to material that others may copy

- **The shared session id was scripted.** `former design conversation-order (execution)` says
  "Two test workers reported the same session ID during a sandbox probe". The saved
  output of both (conversations 33725a4b and fc6f57fb) has `"thread_id":"trial"` and
  the reply "read report list". Neither ran a model. This says nothing about Codex.
  The lesson that survives is about our code: a uniqueness error during recovery
  can block recovery for ever.
- **"Signal 9" was memory.** The usage study counts one worker ended by signal 9
  without a cause. It was systemd-oomd (finding 1).
- **Codex evidence is nearly absent here.** All three Codex attempts in the store were
  scripted. Every observation of a supervised harness in this report concerns Claude Code.
- **execution/README.md is wrong.** It says the library "does not launch a process".
  supervision.rs does. `issue@knowledge-architect@shared-knowledge-of-git-and-agent-operations`
  noticed this and needs editing when the crate goes.
- **The plan asks about placeholders.** crates.io has knowledge-architect-execution and
  knowledge-architect-local-state at 0.0.0, created on 19 December 2026.

## worktree-pool: what becomes dead code

I removed the re-exports in the slot, made the items crate-private and ran
`cargo check -p knowledge-architect-worktree-pool --all-targets`. The slot is restored.

| Item | Callers today | After the removal |
| --- | --- | --- |
| `active_leases` (list.rs:228) | orchestration/src/legacy.rs, `worker_leases` | **Dead** |
| `worker_leases` (list.rs:217) | execution checkout.rs and tests | **Dead** |
| `WorkerLease` (list.rs:201) | the two above | **Dead** |
| `release_take` (release.rs:83) | execution, one test here | **Dead.** `release` uses `release_leases` |
| `lease` (take.rs:92) | execution, orchestration tests, tests here | **Dead.** `take` uses `allocate` |
| `LeaseOutcome`, `Taken`, `Leased` | `take` itself | Used, but no longer need to be public |
| `feature_path` | tests and feature.rs only | Already has no outside caller. Unrelated to this removal |
| `parse_agent`, `parse_take_id`, `AgentEntry`, `feature_paths` | cli | Stay |

- **The compiler stays silent** while they are `pub` and re-exported.
- **Two tests in `mod orchestration` of lib.rs use the dead functions.** Move them, do
  not delete them. `failure_retains_prior_warnings` protects `take`, which prints
  warnings before an error, and I found no other test of a *failed* take keeping its
  warnings. `release_is_scoped_to_the_take_and_slots` checks a refusal and an
  idempotent release. release.rs tests cover most of it through `release_leases`.
- **Text to edit.** README "Programmatic leases". The opening of lib.rs, and its
  "managed dispatch". take.rs:71 and 88-91. `design@worktree-pool@take-deletes-no-scratch`
  ("Managed workers preserve reports … through execution"), `build-jobs-bound` ("Managed
  workers leave Cargo parallelism alone. A driver can serialize …"),
  `release-relinquishes-the-slot` and `clean-needs-no-owner-word` ("managed").
- **Advice in the README worth keeping for people.** Save the take id before
  starting anyone. A missing reply does not authorise reclaiming a lease.
- **A limit of the lease that remains.** `take` writes the lease and then runs Git in
  the slot (take.rs, `reset_slot`). If `take` is killed, Git can still be working
  there. Execution refused to release in that case (checkout.rs:30). The pool guards the
  next take in part, since it skips a slot that holds a Git lock. *Assumed*, no test
  shows the race. Proposed for `design@worktree-pool@no-timeout-frees-a-lease`:

  > If `take` itself was interrupted, check that Git has finished with the
  > slot before releasing it. The lease is written before the checkout.

- **git crate.** `registered_worktrees`, `worktree_prefix`, `anchored_ignore_rule` and
  `indexed_under` all keep other callers.
- **Dependencies.** rusqlite leaves with execution, orchestration and journal, rustix with
  agents. sha2 and winapi-util stay through other crates.

## Citations that break outside the two crates

- docs/design/tools-and-workflow/what-the-tools-and-the-workflow-hold-to-together.md:337-338
- crates/knowledge/methodology/docs/design/participation/working-with-owners-and-agents.md:157
- docs/open-issues/shared-knowledge-of-git-and-agent-operations.md:21
- crates/journal/docs/design/general.md:24, which goes too
- docs/plans/engineering-knowledge/design.md:200

Without a citation, so the checker stays silent: docs/design/components.md
(`local-state-component`, `execution-component`), docs/design/naming-and-packaging.md:54
and 139, docs/design/build-and-tests.md ("Linux worker supervision, for example"),
README.md:85, crates/cli/README.md:508 on, CHANGELOG.md:151-155, knowledge-architect.toml:46-47,
.github/workflows/release.yml:44, 83 and 90, tools/xtask/tests/workflows.rs:380 and 408,
crates/testing/tests/binary.rs:90 and 1108.

**The ignore rule for .knowledge-architect/state/ has to stay.** setup writes its recovery
directories there, and existing clones keep 305 MB of private data in ours. The changelog
could tell adopters that `state/operations/` can be deleted once they have saved what they want.

## Open issues

| Issue | Verdict |
| --- | --- |
| `former issue lost-launch-responses (execution)` | **Closes.** Request identifiers, native notifications and polling all concerned `operation`. Its advice to look before repeating a paid launch survives through finding 6. The note on shared prefix caching is a lead without evidence. |
| `former issue disappearing-sqlite-journal (local-state)` | **Closes** with the code and the test that failed. Its cause was never confirmed. Finding 7 keeps the measurement and answers its question about ordinary durability. |

**Not mine, but they must survive the removal.** They describe native agents.
`issue@harnesses@a-dispatched-agent-can-hand-back-while-its-own-agents-run`, cited by
`design@methodology@worker-lifetime-delivery`, and the agents issue on a subagent hung on stdin.

## Considered and judged not worth keeping

| What | Why |
| --- | --- |
| Checkpoints, revisions, drivers, exchanges, positions, attempts, sealing a report | Only meaningful for our own manager. Git keeps design, schema and tests. |
| Capacity of twenty workers | An owner preference for our launcher. Never changed in use. Harnesses set their own. The memory figures in finding 1 are the useful part. |
| Coordinator election by file lock and an abstract socket, with lost wakeups | Sound but specific. No surviving component has a coordinator. The one general point, release the lock and then look once more, is in `former design coordinator-recovery (orchestration)` for its investigator to judge. |
| 16 MiB capture limit plus one byte | Largest real output was 2.5 MB. Any reader can choose a limit. |
| Serial builds per operation | `--prepare` was never used (usage study). |
| Work's concerns, verification records, question authority, invalidation of coverage | Retired on purpose in 5f883f650, with the reason in the message. The rule that only the owner settles an owner's question lives in AGENTS.md. |
| Canonical JSON compared byte for byte in updates | A consequence of storing snapshots. Execution dropped it. |
| Refusing symlinks on each path component | Held by worktree-pool (`unredirected`), check and create. |
| Windows link count through winapi-util, reparse point bit 0x400 | Both still in surviving code (apply.rs:204, and the redirection checks). |
| Windows "access denied" for exclusive creation over a directory | Held by `design@worktree-pool@slot-naming`. |
| Expiry of a lease by time | Held by `design@worktree-pool@no-timeout-frees-a-lease`. |
| Tests that re-run the test binary as a child to simulate a crash | Useful, and closed_stdout.rs in worktree-pool already shows the pattern. |
| Skipping scope tests when no manager is available | Goes with the tests. A green run did not show they had run. |

The two I would reconsider first are the coordinator's lost wakeup and the capacity
figure, if someone plans a queue across sessions.

## What I examined and what I could not

- **Read whole.** All source, SQL, tests, READMEs, design and issues of both crates
  (licences excepted). `work` at 5f883f650^, source, tests and design. All commit
  messages on the three paths. The later diffs in full. For earlier ones, the
  removed lines, since the final text holds the rest.
- **worktree-pool.** lib, lease, agent and list in full. release.rs and take.rs without all their tests.
  README, and the design of leases, taking, scratch and placement.
- **Beyond the code.** The local operation store, through a copy, and the systemd and
  kernel journals. Nothing in the store was changed. I
  deleted my copy. q.py to q4.py here read a copy named `ex.sqlite` beside them. The
  extracts in this directory are private. Do not commit them.
- **Search of the surviving record.** By concept, with grep over docs, crates, tools and the handbook. A
  passage in quite different words could have escaped me.
- **Not established.** macOS and Windows behaviour. Nothing here was run on either, and
  supervision never supported them. Whether `systemd-run` works inside the Codex sandbox.
  Whether an agent's leftover commands outlive the harness when it ends normally. How a
  native subagent behaves when only its own process is killed. The manager being
  replaced within a boot, which the code refuses and nobody has seen.
- No paid run was launched. All processes I started have ended.

## Appendix: commands to repeat

```sh
# Finding 1: one kill ends the scope. Add -p OOMPolicy=continue to compare.
systemd-run --user --scope -p MemoryMax=150M -p MemorySwapMax=0 bash -c \
  'sleep 60 & python3 -c "x=bytearray(400*10**6)"; echo after; sleep 5; echo never printed'
journalctl --user -o short-iso | grep -E 'oomd killed|OOM killer killed|oom-kill'

# Finding 2: the group is empty, the scope is active.
systemd-run --user --scope --expand-environment=no --unit=t bash -c \
  'echo $$ >lead; setsid -f sleep 20 </dev/null >/dev/null 2>&1'
python3 -c "import os; os.killpg($(cat lead), 0)"   # ProcessLookupError
systemctl --user is-active t.scope                  # active

# Finding 5: expansion, and the lock kept by a background child.
systemd-run --user --scope --quiet echo '$HOME'
time (flock L bash -c 'sleep 3 & exit 0'; flock L true)      # 3 s
time (flock -o L bash -c 'sleep 3 & exit 0'; flock -o L true) # 0 s
```

Finding 3 was a temporary test in crates/gates/src/process.rs calling `run_captured`.
Finding 7 used exp/nl.py in this directory, one writer committing in a loop and one
process calling `lstat` on the journal for five seconds.
