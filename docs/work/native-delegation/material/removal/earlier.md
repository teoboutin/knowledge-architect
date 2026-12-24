# What the deletion of `agent-skills` and `work` lost about harnesses and dispatched agents

Investigated on 23 December 2026, checkout slot 5 at 3073f9161, against tag v0.12.0 (496e6a506, 14 December 2026).

**Question given.** Which knowledge about harness behaviour, and about how dispatched agents behave in
practice, did the project hold at v0.12.0, shortly before the deletions, or in the commits that carried them,
that the present record lacks and that someone could need?

Paths marked `v0.12.0:` are relative to `crates/agent-skills/` at that tag unless they begin with `crates/` or
`docs/`. Read them with `git show v0.12.0:crates/agent-skills/<path>`. "Present" means 3073f9161.

Labels. **Observed**: someone ran it or it is in a transcript. **Documented**: read in the vendor's pages.
**Reported**: a session or the owner said so. **Assumed**: inferred.

"Documented today" means I downloaded the page on 23 December 2026. The copies are in `web/` beside this
report. The changelog there reaches 2.1.357. The installed version is 2.1.354. I launched no harness run. I did
read local transcripts of this project with two scripts, `scripts/scan.py` and `scripts/slotreads.py`.

## Summary

- The loss is smaller than "everything" for harness facts and larger for the reasons behind working practice.
  Most open issues about native agents survived, moved into other registers. But **four of the most valuable
  survivors sit in crates that this branch is about to delete** (section B).
- Two grounding files were the main store. `claude-code-worktrees.md` was condensed into
  crates/harnesses/docs/grounding/claude-worktrees.md. `claude-code-memory.md` was dropped (A4).
- Two questions v0.12.0 left open can be answered now, from transcripts already on this machine (A1).
- One old belief that the present handbook partly repeats is contradicted by documentation and by an old
  observation of our own (A2).

---

# A. Findings the present record lacks, by value

## A1. The first Read in a slot brings in that slot's AGENTS.md, and used to bring its skills

**Finding.** In Claude Code, an agent that opens a file of another checkout with the Read tool receives the
instruction files of that checkout, as an addition to those of its session.

| What arrived | Version | Evidence |
| --- | --- | --- |
| The slot's AGENTS.md, about 25 KB | 2.1.354, 23 December | 11 of 11 agents whose slot held a different AGENTS.md from their session's. It arrived two transcript lines after their first Read below the slot. |
| Nothing | 2.1.354, 22 and 23 December | 10 of 10 agents that also read in a slot, when the two files should have been the same |
| The slot's CLAUDE.md and the primer it imported | 2.1.337 and 2.1.346 | Many `nested_memory` attachments, after Read and after single-file shell reads such as `sed -n` |
| A listing of every skill in the slot | 2.1.337 and 2.1.346 | All 6 `dynamic_skill` attachments followed a Read of a file below that checkout, and all 6 are in a subagent's transcript |

**Evidence.**
- v0.12.0:docs/open-issues/a-session-whose-agents-work-in-slots-lists-every-skill-again.md records the symptom and
  says "Which act of the agents brings the listing is not established". The same words are open today in
  crates/worktree-pool/docs/open-issues/, same filename.
- New here: run `python3 -I scripts/slotreads.py` and `scan.py`. An example is
  subagents/agent-a38650f36cfd6e10a.jsonl of session c751a0e2, line 14 (Read) then line 16
  (`hook_additional_context`, `hookKinds: ['AgentsFileText']`). The user settings configure no hook, so the harness
  itself delivered it.
- Documented today: memory.md, "a subdirectory's `AGENTS.md`, when Claude opens a file there with the Read tool";
  skills.md, nested skills "load the first time Claude reads or edits a file in that subdirectory and stay available
  for the rest of the session".

**Status.** Observed (delivery). Two parts are inferred:
- *Identical text is not sent twice.* I confirmed that main and the feature worktree hold the same AGENTS.md today.
  For the 22 December agents I rely on the first change of AGENTS.md on that branch being authored the next morning
  (8758e83c6, 09:47). No documentation I read says this.
- *Why the main session saw the skills.* The records are in the agents' files. The old issue reports the listing in
  the dispatching session. I did not find that half in the transcripts.

**Limits.** All 21 agents were of type general-purpose. I saw no generated role read in a slot in this sample. The
documentation speaks of subdirectories, while these agents had a feature worktree as working directory and the slot
was no subdirectory of it. So the observed reach is wider than the documented one.

**Present record.** Absent. docs/plans/native-delegation/README.md:343-346 says the text "comes from the session's
directory. A branch that adds a method or a component is reviewed with the older map." That is incomplete for an
agent that uses Read. The opening of every role already asks the agent to read its checkout's AGENTS.md if in doubt,
so nothing is broken.

**Who needs it.** Whoever reasons about which edition a reviewer follows, about the context cost of slots
(a second 25 KB copy), or about a project's own skills in worktrees.

**Cheap check.** `scripts/slotreads.py` after the next review whose branch changed AGENTS.md.

**Destination.** `grounding@methodology@native-agent-definitions`, under "What else is in context at the start".

> **An agent can hold two editions of AGENTS.md.** It starts with the one of its session. In Claude Code 2.1.354,
> its first Read of a file in a pool slot added the slot's own AGENTS.md whenever the two differed, in 11 of 11
> agents on 23 December 2026. Ten others, whose copies were the same as far as we can tell, received nothing more.
> Shell reads were not separated out for this version. We have not checked an agent launched from a generated role.

Then update `issue@worktree-pool@a-session-whose-agents-work-in-slots-lists-every-skill-again`: name the act (a Read
of a file below a checkout that holds .claude/skills), cite skills.md, and keep open how the listing reaches the
main session. This repository no longer ships skills, so the cost now falls only on projects with their own.

## A2. Claude Code picks up a new or edited definition in a running session

**Finding.** The directory is fixed by where the session started. The *content* is not. Claude Code watches
`.claude/agents/` of that directory and uses an added or changed definition at the next launch.

**Evidence.**
- Documented today, sub-agents.md:251: "detects the change within a few seconds and the next delegation uses the
  updated definition, with no restart needed". Exceptions: directories given by `--add-dir`, and sessions started with
  `--disable-slash-commands`. Line 146 still suggests a restart if a new agent is not found.
- Observed, 30 October 2026, commit 519690cda: "the harness listed the goal reviewer as an agent type in the session
  that installed it". Version not recorded.
- Observed twice for saved workflows, v0.12.0:docs/open-issues/the-audit-skill-says-a-harness-lists-saved-workflows-only-at-session-start.md:
  one appeared after an install and one after a `git cherry-pick`.
- Against it: v0.12.0:content/skills/review/SKILL.md:112-119 told dispatchers that an agent runs "on its agent
  definition as the harness registered it when the session started". I found no measurement behind that. The
  measurement in v0.12.0:docs/grounding/claude-code-worktrees.md:39-52 compared *directories*, not edits.

**Present record.** docs/plans/native-delegation/material/harness-capabilities.md:22 has "Directories are watched",
from documentation. The lasting record does not. The table in the review method gives "The session started before the
definitions existed" as a cause and tells the reader to ask for a new session. If the documentation holds, that
advice costs a needless restart when the session started in the right directory. The third row of that table
("Your branch changes the role") is right about directories.

**Still true?** Likely. Not tried by us for an edit.

**Cheap check.** In a session, add a definition under its start directory's .claude/agents/ and ask it to list its
agent types. That needs a model turn, so I left it.

**Destination.** One row in the table of `grounding@methodology@native-agent-definitions`, and the review method's
table once checked.

> | Change during a session | Watched, and used at the next launch. Documented. In October 2026 a session saw an agent it had just installed. An edit is untried here. | Read again at each launch, from the source |

## A3. A launch above the limit is refused, and the agent is told not to retry

**Finding.** Claude Code does not queue agents above its limit. Every launch past it fails with "Concurrent subagent
limit reached. You can run 20 subagents at once. Do not retry. …". The session has to keep the remainder and launch
it as others finish. Agents an agent launches itself belong to the same session, so they presumably count too.

**Evidence.**
- Observed: commit 174f29a8b (14 November 2026), five sessions, "the harness refused every dispatch past its cap".
  The refusal text is in local transcripts.
- Documented: the limit appeared at 20 in 2.1.217 (21 July 2026) and became 64, or 32 with 4 GB of memory or less, in
  2.1.349 (16 December 2026). `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` changes it. Workflow runs have a separate limit,
  16 by default.

**Present record.** `native-agents.md` gives 64 and says nothing of refusal or of the earlier 20. The review method
says to launch the rest later, for Codex only.

**Who needs it.** A session on a small machine or an older version that sends an assessment to many readers. The
danger is silent: a dropped launch looks like a reader who found nothing.

**Still true?** The number changed. The refusal very likely remains.

**Destination.** "Scale and continuation" in `native-agents.md`.

> Claude Code documents 64 agents at once since 2.1.349, 32 on a machine with 4 GB or less, and 20 before. In
> November 2026 it refused every launch above the limit and said “Do not retry”. Five of our sessions met this.
> Nothing is queued. Keep a list of the readers you still owe.

In the review method, change "Codex runs few agents at once by default" to say that either harness refuses launches
above its limit.

## A4. Which instruction files reach a session in a nested worktree, and which agents get none

The whole file v0.12.0:docs/grounding/claude-code-memory.md has no successor.

| Finding | Status then | Today |
| --- | --- | --- |
| A session started in a worktree below the principal checkout held the principal's CLAUDE.local.md and its own CLAUDE.md, and **not** the principal's CLAUDE.md. Tried in .claude/worktrees/ and in a pool slot, 2.1.337 (lines 31-55, with the command). | Observed | Documentation says files in every directory above are loaded, and gives no exception for worktrees that I found. **Holds for AGENTS.md:** sessions started in slots 1 and 3 on 2.1.353 and 2.1.354 loaded the slot's AGENTS.md and not the principal's. |
| The built-in agents Explore and Plan start without the project's instruction files (lines 20-26). | Documented | Still documented, sub-agents.md:41 |
| `.worktreeinclude` copies ignored files into worktrees Claude creates. | Documented | Still documented. Our pool does not use it. |

**Why it matters now.**
1. A CLAUDE.local.md in the principal checkout counts as a CLAUDE.md, so it hides AGENTS.md. By the first row it does
   so in every feature worktree and slot of the clone. Setup says "or in a directory above it", which covers the rule
   and not that one personal file in the principal checkout reaches them all. Our own .gitignore still invites one
   ("loaded at launch", noted by material/review/work-instructions.md:139).
2. Explore receives neither the project map nor the methods. A session that sends Explore for an investigation gets a
   reader without them. The present record names no such exception. `git grep Explore` finds only the verb.

**How to check again.** Read the paths in the `instructions` attachment near the start of a session's transcript. I
did so for the sessions started in slots 1 to 3. The two on 2.1.337 show the CLAUDE.local.md case directly. Nobody
has tried a CLAUDE.local.md in the principal checkout together with AGENTS.md, so the hiding is inferred from the
documentation.

**Destination.** `native-agents.md`, new lines after "A CLAUDE.md in the project".

> **Worktrees below the principal checkout.** With Claude Code 2.1.337, a session started in a pool slot held the
> principal checkout's CLAUDE.local.md and the slot's CLAUDE.md, but not the principal's CLAUDE.md. On 2.1.354 a
> session in a slot loaded that slot's AGENTS.md alone. The documentation counts a CLAUDE.local.md as a CLAUDE.md,
> so a personal one in the principal checkout would hide AGENTS.md from every worktree of the clone. We have not
> tried that combination. See `git show v0.12.0:crates/agent-skills/docs/grounding/claude-code-memory.md`.
>
> **Explore and Plan**, the agents built into Claude Code, are documented as starting without the project's
> instructions. Use our investigator when the reader needs the project map.

## A5. Why reviewers write a file and reply briefly: both alternatives were tried and failed

The present roles prescribe exactly this. The evidence that led there is gone, so the rule looks like a preference.

| What was tried | What happened | Source |
| --- | --- | --- |
| The main session saves each report from the reply | It saved condensed copies, or none, in 7 of 12 sessions, against an instruction to save them whole | v0.12.0:docs/design/reviews.md:329-333 |
| A script extracts reports from the harness's files | Failed in 2 of the 5 sessions that used one. Two reports empty in one, the wrong text twice in the other | same, 333-336 |
| The reviewer writes the file and also replies with the whole text | 23 reports, about 316 KB, passed through one session on 25 November 2026. Four more sessions reported that returned reports took most or the largest share of their context | v0.12.0:docs/open-issues/a-review-run-by-a-workflow-keeps-no-report-in-the-transcript.md, around line 41 and the later list |
| A nested agent reports only to the agent that launched it | The transcript reviewer could not see three checking reports, only summaries | same, "The same loss by another path" |
| A report kept only in the conversation | One was lost to a container restart before anyone read it, 16 November 2026 | v0.12.0:docs/open-issues/dispatched-agents-write-their-report-as-they-work.md |

**Status.** Observed or reported by the sessions. No rate can be inferred.

**Present record.** The rule is in the roles and in plan `native-delegation`, "Short replies and full reports". I
found the 7 of 12 nowhere. The 23 reports appear only in
docs/plans/engineering-knowledge/material/review/history.md:342. Both plans will be retired.

**Destination.** A subject in `grounding@methodology@workflow-experience`, cited from
`design@methodology@agent-definitions`.

> ## What happened to reviewers' reports `subject:report-custody`
> Before agents wrote their own files, the main session was told to save each report whole. In 7 of 12 sessions it
> saved condensed copies or none. Scripts that recovered reports from the harness's files failed in 2 of 5 sessions.
> Having reviewers also return the whole text kept it in the transcript and filled the main session: 23 reports came
> to about 316 KB on 25 November 2026. See `git show v0.12.0:crates/agent-skills/docs/design/reviews.md`. These are
> counts from our own sessions under earlier instructions.

## A6. Check the live checkout after the reviewers return

**Finding.** Reviewers wrote in the live checkout before December 2026 too. The old skill drew a conclusion the
present method lacks: "a reviewer that writes into the live tree does so by accident, as an unquoted path in its own
script can, so a stronger brief to it does not reach the cause; the dispatcher's check sees every cause before a
commit records what it did not write."

**Evidence.** v0.12.0:content/skills/review/SKILL.md:192-200. The instruction was: after the reviewers return, compare
`git status --short` with your own changes, and ask the reviewer about anything else before touching it. It entered as
an outcome of the retrospective analyses. I did not find the original incident, so treat the unquoted path as reported.

**Present record.** `grounding@methodology@failed-directory-changes` has two more incidents with *different* causes,
which supports the old conclusion. The roles warn the agent. `issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout`
looks for a tool. No text asks the main session to look.

**Who needs it.** Every session that commits after a review. `git add -A` by the author would record the stray edit.

**Destination.** Review method, "Collect the report before releasing the checkout".

> Look at `git status --short` in your own worktree and in the principal checkout before you commit again. An agent
> can write there by accident, whatever its instructions said. Ask it about anything you did not write before
> removing it.

## A7. Saved and dynamic workflows of Claude Code

Nothing about the Workflow tool remains outside the transcript reader. The owner's personal instructions authorise
its use, and a review with many readers is a natural case. What we had learnt, with today's documentation:

| Fact | Basis then | Today |
| --- | --- | --- |
| A saved workflow is called by the `name` in its `meta`, not its filename, and only files directly in .claude/workflows/ are found | Probed, commit 3fde06b66, 10 October 2026 | Not rechecked |
| The script has no filesystem or shell access. A slot must be taken before the run and passed through `args`, or by one of its agents | Read, v0.12.0:docs/design/reviews.md "dispatch-shape" | Documented, workflows.md:375 |
| A general-purpose subagent had the Agent tool and no Workflow tool | Observed once, 2.1.321, v0.12.0:docs/design/record-search.md:173 and dispatching.md:57 | Not rechecked. Nesting is documented to depth 3. |
| **Reports go to the script, not the conversation.** `transcript show` did not print them, and a transcript reviewer said it could not check their outcomes | Observed in several sessions, issue cited in A5 | Documented: "Intermediate results stay in script variables" |
| Long joined results arrived cut, ending "truncated <n> chars" | Observed, v0.12.0:docs/design/audit-method.md:205-211 | The transcript reader still recognises this form |
| Whether the default permission mode prompts | Open question, v0.12.0:docs/open-issues/whether-a-saved-workflow-run-needs-a-permission-rule.md | **Answered by documentation**, workflows.md:187-202. Manual mode asks at every run unless told otherwise for that workflow. Auto asks once. Allow rules are `Workflow` and `Workflow(<name>)`. |
| It saved one turn of the main session per agent, 394 turns over 37 searches | Counted, record-search.md:62-66 | Holds as arithmetic |

**Destination.** A short subject in `native-agents.md`, `subject:claude-workflows`. The bold row matters most:

> A workflow hands its agents' replies to the script. The main session sees only what the script returns, and a
> transcript reviewer may see less. If you run a review this way, have each reviewer write its report file and return
> its path. Take the slots first, because the script cannot run a command.

I would add no method for workflows. This is one warning for people who already choose them.

## A8. Agents that share a scratch directory overwrite each other

**Finding.** Parallel searchers in one session overwrote one another's files, and one repeated its work. Reviewers in
another could not tell whether same-named files had been replaced. Telling agents to write nothing did not help:
they wrote anyway, because the task needed a file.

**Evidence.** v0.12.0:docs/design/reviews.md:290-307. Reported by sessions in October 2026, made a rule in aa1c0ebb5.

**Present record.** The rule survives: the pool gives one scratch each and the investigation method says "a scratch
directory of its own". The reason does not. It matters more now, since every role writes a file called `report.md`:
two agents given one directory would replace each other's report without any error.

**Destination.** One sentence in the investigation and review methods where the scratch directory is named, or the
rationale in `design@methodology@agent-definitions`:

> Every agent writes `report.md`. Two agents sharing a directory would replace each other's report. This happened to
> parallel searchers here in October 2026.

## A9. Withholding a file tool prevents nothing

**Finding.** A reviewer without `Write` still has the shell. One auditor was told to write drafts and had a tool list
without `Write`. "A restriction that prevents no action only surprises the agent it applies to."

**Evidence.** v0.12.0:docs/design/reviews.md:309-321. Argued from one observed mismatch.

**Present record.** The plan records the owner's preference for no limits. `design@methodology@agent-definitions` is
the place where someone will next propose "make reviewers read-only". I did not find the argument in the design
registers.

**Destination.** Two sentences in that subject. For Codex the argument differs: a definition's sandbox setting is
ignored in favour of the parent's (already in `native-agents.md`).

## A10. The harness discourages launching agents, so our methods have to ask

**Finding.** Claude Code's Agent tool tells the model "Do the work yourself when it is a handful of tool calls …
When in doubt, don't spawn." Read in 2.1.321 and 2.1.322. The description I was given today under 2.1.354 has the
same advice. The owner separately reported that sessions nearly never dispatched when no text asked them to
(v0.12.0:docs/rejected.md, `work-divided-by-judgement`). Codex's tool text says to omit the agent type unless asked
(plan material harness-capabilities.md, "Needs a live paid probe", item 2).

**Present record.** The effect is handled: methods authorise and name agents. The reason is absent, so a later
economy pass could remove the authorisation as obvious.

**Destination.** One line in `design@methodology@agent-definitions` or beside the authorisation sentence as a source
comment.

## A11. `SHELLOPTS=pipefail` works only as an inherited variable

**Finding.** `SHELLOPTS=pipefail bash -c …` does not work: Bash refuses the assignment because the variable is
read-only, and **the command then runs without the option**. Put it in the environment the harness gives its shells.
Its two false alarms fail safe: a producer cut short by `head` exits 141, and a `grep` with no match fails its pipeline.

**Evidence.** v0.12.0:docs/design/project-configuration.md:5-38. Measured. The need came from commits or pushes chained
on a piped check in 5 of 9 sessions of one project.

**Present record.** Setup teaches the settings.json form and the broken pipe. It misses the prefix form's silent
failure and the `grep` case. The counts of chained commands survive in
`issue@methodology@a-command-chained-after-a-failing-check-recurs`.

**Destination.** Setup, after the `SHELLOPTS` paragraph: "Setting it in front of a single command does not work. Bash
refuses the assignment and runs the command without it. A `grep` that finds nothing also fails its pipeline."

**Still true.** Rerun today with the inherited option removed first (`env -u SHELLOPTS bash -c '…'`). The prefix form printed
"SHELLOPTS: readonly variable" and the pipeline returned 0. `env SHELLOPTS=pipefail bash -c …` returned 1.
Relevant beside the recorded surprise that
`set -e` is ignored: neither protection can be assumed from inside a command.

## A12. Smaller facts

| Finding | Source and status | Present record | Proposal |
| --- | --- | --- | --- |
| Record the harness and its version with any report about agents. Only 3 of 164 retrospective files did, and an upstream report on hand-backs had to guess. | v0.12.0:docs/open-issues/a-retrospective-s-version-line-names-no-harness.md, counted 26 November | The retrospective reference does not mention it | One question there: "Which harness and version? `claude --version` names what is installed, the transcript names what ran." |
| The installed version can differ from the running one. A transcript said 2.1.321 throughout while `claude --version` said 2.1.323. | Commit 03ca0ec23, observed | Absent | Same place |
| Read with `allow_large` can still cut. On 2.1.321 it returned 1,145 of 3,904 lines, *fewer* than the plain read's 1,348, because it is sized by the room left in context. | Commit 153506539, observed. Option added in 2.1.296. | `handbook-reads.md` covers the plain cap only | One line there |
| Do not build assignments by text substitution. A placeholder `TARGET` also matched inside `CARGO_TARGET_DIR` and corrupted seven briefs. `worktree take --json` avoids it. | v0.12.0:docs/open-issues/a-saved-workflow-runs-the-review-before-a-merge.md:31-39, observed 6 December | The orchestration issue on briefs mentions a corrupted copy without the cause | Add the cause when that issue moves |
| Without a standing authorisation the harness asks before a merge to a shared branch, so sessions paused with nothing to decide. | v0.12.0:docs CLAUDE.md "Git" point 4 and commit f643c9f7b, owner's report | The authorisation survives in handbook-src/integration.md:28, without its reason | A source comment |
| Reviewers who share a list of findings converge on it. | v0.12.0:content/skills/review/SKILL.md:93-96, stated without a source | `design@methodology@independent-judgement` argues the wider case | None |
| `EnterWorktree` isolates subagents too. Edits and redirected Git to the main checkout are blocked, and writes by shell redirect may pass. | Observed on 2.1.337. Now documented, worktrees.md:120-138 | Held in crates/harnesses grounding | Move it (section B) and cite the documentation |

---

# B. Held today, but only in crates this branch will delete

These need a new home before the removals. All are in the present tree.

| Entry | Why it still matters | Suggested home |
| --- | --- | --- |
| `issue@harnesses@a-dispatched-agent-can-hand-back-while-its-own-agents-run` | Native agents are now the usual route. Upstream reports anthropics/claude-code#108513 and #103605 are both still **open** (queried today, last updated 26 November). New information: sub-agents.md now says that in an interactive session a subagent waits for its background agents, while under `claude -p` a background nested agent outlives it and reports to the main conversation. That is documentation, and the open issues contradict the first half. `working-with-owners-and-agents.md:110` cites this entry. | methodology issues |
| `former issue a-subagent-hung-on-a-command-reading-stdin-with-nothing-feeding-it (agents)` | 53 minutes lost, 5 December. Foreground commands now have a default timeout of two minutes and a ceiling of ten, background ones 30 minutes (tools.md). So a repeat would probably end by itself. Verify or close. | methodology issues, or close with this reason |
| `former issue a-searcher-takes-a-truncated-shell-read-for-its-whole-work-list (orchestration)` | Two of 25 searchers judged a whole list after seeing 30 to 40% of it, and the form check passed. It is the best evidence for putting the role in the definition, and it holds for any long file an agent is told to read. Cited by a query issue. | `handbook-reads.md` as an incident |
| `grounding@harnesses@claude-worktree-entry` and `claude-worktree-transcript` | How `cd` persists. Documentation now confirms the main points: it must be a foreground command that exits 0 and ends inside the working directories, and subagents never carry it over (tools.md:170-175). The rule that a call sent beside the `cd` runs in the old directory is only in our measurement. | methodology or worktree-pool grounding |
| `grounding@harnesses@worker-web-access` | A fetched page can be a 2 KB preview with the answer missing. The investigator role teaches the lesson. | methodology grounding |
| `former issue dispatched-agents-write-their-report-as-they-work (orchestration)`, `review-briefs-recur-against-the-review-invariants`, `visibility-of-investigator-context` | Describe native agents as much as managed ones | methodology issues |

The plan's own study, material/harness-capabilities.md, also holds facts the lasting grounding lacks: a 300,000
character report lost about 200,000 from its middle, `codex exec` ends when the main agent answers even if a child is
running, and depth limits. They will go with the plan unless moved.

---

# C. Checked and already held

| Knowledge | Where now |
| --- | --- |
| Definitions tied to the directory where the session started | `native-agents.md`, `delivering-instructions.md` |
| Refusal of report files by name, fixed in 2.1.347 | `native-agents.md`. The changelog confirms it (14 December 2026). |
| Reviewers never start from a fork | `goal@independent-review`, review method |
| Cargo reads configuration above a slot, so a slot cannot test it | worktree-pool, `pool-location` |
| Memory and disk costs of parallel reviewers | worktree-pool, `slot-persistence` |
| Codex cannot edit below the Git directory | `design@methodology@routine-tool-permissions` |
| Foreground `sleep` refused | docs/design/reaching-main.md:251 |
| Auto mode refused the push of a release tag | docs/design/versions-and-releases.md:490 |
| Transcripts deleted after 30 days, `/clear` keeps the old identifier in paths | `native-agents.md`, crates/cli/README.md, transcript design |
| Partition of parallel work, compaction, `omitClaudeMd`, POSIX shell, a misinformed session | methodology open issues |
| Why we judge agent quality from real use | `design@methodology@evidence-scope` |
| Audit, search and review-cost counts | `workflow-experience.md` and its issues |

---

# D. Set aside, and why

Challenge any of these.

- **Record search, worklists, grades, seeds, calibration, audit axes and lenses.** They served the old suite. Their
  counts are in `workflow-experience.md`.
- **Tripwires, decided sections, slip tallies, entry tests and head rules.** Same. Their reopening conditions name
  procedures that no longer exist.
- **Rules on skills:** naming, `MUST` descriptions, plugin skills listed beside ours, comments in shipped text. We ship
  no skills. The plugin observation could matter if we did again (v0.12.0:docs/design/project-configuration.md,
  `installed-skill-takes-precedence`).
- **Testing a workflow script under Node** (src/workflow_parse.rs and the issue `no-test-runs-a-saved-workflow-s-logic`).
  A useful recipe if we ever ship one: wrap the body in an async function, run `node --check`, stub `agent`,
  `parallel` and `phase`. Git keeps it.
- **"A dispatched agent carries its own commit."** The owner's personal instructions hold it.
- **A subagent refused a transcript read.** Not reproduced on 2.1.310 (67aa3a94a).
- **Lapses in loading a skill at the right moment.** Summarised in `workflow-experience.md`, "nested-activities".
- **Counts of defects found in unreviewed repairs** (three sessions in
  `a-review-repair-that-changes-code-is-read-by-no-code-axis-again`: a first repair commit held five new failures and
  eight surviving mutations). The owner has decided that reviewing repairs is a judgement, knowing similar evidence.
  This is the item I am least sure about. It concerns *code* repairs, while the plan's 99 of 129 concerned text.
  Consider adding it to `design@methodology@review-repair-appended-or-folded`.
- **The crate `work`** (5f883f650). I read its commits by subject only. It stored state of our own tool. The commits
  that mention a harness (e3204012a, 5d7cc192e, 8f71557b9) concern managed workers. One fact there may outlive them:
  a session started under Remote Control passes `CLAUDE_CODE_ENVIRONMENT_KIND=bridge` to a `claude -p` it launches,
  which then writes one extra `task_summary` row *after* the result (2.1.347, 11 of 11 streams with a tool call).
  Someone who parses that stream in a script would need it.

---

# E. Coverage

**Read whole:** the two harness grounding files, docs/design/dispatching.md and where-a-session-works.md, CLAUDE.md,
the record-search workflow, about twenty open issues on agents and harnesses, .claude/settings.json, one .claude issue.

**Read in part, by search for harness terms:** docs/design/audit-method.md, reviews.md, project-configuration.md,
record-search.md, shipped-set.md, how-installed-text-changes.md, development.md, docs/rejected.md, docs/tripwires.md,
content/PRIMER.md, the review, setup and agent-configuration skills, the transcript reviewer, root CLAUDE.md, root
docs/design/agent-configuration.md.

**Seen by title or search hit only:** the remaining agents and skills, the three audit workflow scripts, about 75 open
issues, fragments, the other design files, grounding on goals and crates, CHANGELOG.md, src/render.rs, build.rs, the
root goals and plans. A fact stated without a harness word there would have escaped me.

**History:** commit messages up to 3073f9161 searched for harness versions and phrases, about fifteen opened. The
agent-skills changes between v0.12.0 and its deletion were read as added lines in four design files.

**Not done:** no harness run. The unquoted-path incident (A6) was not traced. Codex claims come from the present
record, since v0.12.0 held almost nothing on Codex.

**Working files.** `v0.12.0/` is the unpacked tag and `web/` the vendor pages. Both can be deleted.
