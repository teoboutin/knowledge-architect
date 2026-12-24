# Project record review, origin/main..63a6d5231

Role: project record reviewer. Checkout: .git/klarch/worktrees/3 at 63a6d5231.
Started fresh. I received the project and personal instructions and none of
the conversation that produced the work.

## Incident: I wrote in the author's feature worktree, then reverted it

While setting up a trial, a failed `cd` made my script run elsewhere, twice.

1. In the principal checkout, `git add -A`, `git rm --cached` and
   `git commit` ran. The pathspecs matched nothing and Git answered "nothing
   to commit". Afterwards status was clean, the index was empty and the reflog
   had no new entry.
2. In .knowledge-architect/worktrees/features/native-delegation I appended a
   line to .claude/agents/knowledge-architect/knowledge-architect-general-reviewer.md,
   appended `[agents] harness = []` to knowledge-architect.toml, and created
   .claude/agents/knowledge-architect/calibration.md. `git status` was clean
   just before. I read the diff, which held only those edits, and undid
   exactly them. `git status` and `git diff` are empty again at 63a6d5231.

If a session generated, committed or launched an agent there around 09:51 to
09:55 CET on 23 December, check that it did not pick these up. The working
conditions warn about `git -C`. My second failure was ordinary file writes
after the failed `cd`, which that wording does not cover.

## Findings

Findings 1 to 4 are statements a reader would act on wrongly today.

### 1. The record says `init` never installs harness files. It now does. (defect, demonstrated)

`design@create@init-keeps-existing-files`, crates/create/docs/design/general.md:151:
"Never install, rewrite or remove harness files during initialization, even
outside a Git worktree." Untouched by the range.

`klarch init --docs-only` in a disposable project created 11 definitions in
.claude/agents/knowledge-architect/. The range changed the assertion in
crates/cli/tests/init.rs that no .claude directory exists. A maintainer
following the design would treat the new output as a bug.
crates/cli/README.md:386 ("Harness files ... stay intact") is still true of
existing files. The surviving promise seems to be that a project's own
harness files are never touched.

### 2. Two accounts of whether an essential responsibility can have a standing departure (defect, contradiction in text)

- New: "Only the owner can waive one, for the case at hand." It is in
  AGENTS.md, in the methods through mandatory.md, and in
  `design@methodology@configured-workflow`.
- Same subject, untouched: "A standing departure needs to identify the
  owner's ruling and its scope where later readers encounter the conflict."
- The Author method (bundle/author.md:32) and the handbook reference
  (bundle/authoring.md:159) teach how to write such a departure.

Case: a project whose owner ruled that generated calculations need no
independent review, and wrote it as an addition the way Author teaches. A
session reads at entry that a waiver covers only the case at hand, and can
disregard the ruling or ask again every time. Another session honours it.
I cannot tell whether the owner meant to end standing departures. The plan's
reason (the owner doubted "essential" was plain) does not mention them. Ask,
or reconcile the wording.

### 3. The record understates what the generator may delete (defect, demonstrated)

The generator now owns .claude/agents/knowledge-architect/ and
.codex/agents/knowledge-architect/. An untracked calibration.md I put in the
first was removed by `check --fix`. Git could not have recovered it. Passages
that still name only the handbook directory and AGENTS.md:

| Passage | What it says |
| --- | --- |
| `design@check@shared-entry`, "Ownership is declared" | The manifest gives the generator AGENTS.md and the whole handbook directory |
| `design@check@index-takes-no-dry-run`, "A stray file in the handbook directory is removed" | Location of the deletion hazard. Also "The handbook's directories are the exception" for creating directories |
| `design@check@fix-scope`, "Two kinds are admitted today" | Removal is admitted only for the handbook directory |
| `design@check@one-list-of-generated-files` | Pages to remove are "the files in its directory" |
| crates/knowledge/check/README.md:188 | "Keep notes and other working files outside it" |
| bundle/setup.md, "Upgrade deliberately" | "The generator owns the whole handbook directory and root entry" |

The new facts are in `design@check@agents-table`,
`design@create@setup-ownership`, the changelog and an earlier part of setup.md.
Someone asking "what can regeneration replace?" lands on
`index-takes-no-dry-run`, which cites none of them. This matters more here
than for the handbook, because .claude/agents/ is where people put their own
agents. The finding printed for the stray agent also says it "no longer
belongs to the handbook edition" and advises moving it to handbook-src/. The
right place is beside the directory.

### 4. Opposite advice about an existing CLAUDE.md (defect)

- crates/cli/README.md:413: "If Claude loads a separate CLAUDE.md, import
  AGENTS.md from it."
- setup.md now: move its content into the handbook sources and remove it.
  The import advice was deleted there.

`design@create@setup-ownership` and `setup --migrate` still write an
`@AGENTS.md` pointer and keep the rest of the file. That may be a deliberate
transition, but nothing says how it fits the new advice. The plan intends to
retire `--migrate`, so the README line is the one to fix now.

### 5. "Give reviewers the brief at the revision under review" no longer holds by construction (defect in the record, consequence untried)

`assumption@cooperative-participants` says we can give reviewers the
instructions from the revision under review, and
`former design review-scope (orchestration)` argues why. The managed route does this.
A native Claude Code reviewer gets the definition from the directory where
the session started, whatever its slot holds. The method says so in one
paragraph of review.md, with the remedy of starting the session in the
feature worktree.

`design@methodology@agent-definitions` never mentions the edition. It is
explained only in the plan ("What we know about each harness", "Branches that
change a role", Q551), which will retire. A maintainer of definitions would
think the guarantee is complete, because the role arrives whole, and miss
that it can be the wrong edition. When orchestration goes, `review-scope`
goes too, and this reasoning has no other home.

### 6. Who accounts for native agents' processes has changed, and the subject was not revised (defect)

`design@methodology@worker-lifetime-delivery`, "Some activity stays out of our
sight": an agent started through the harness "can escape that inspection. The
operator provides the isolation and accounts for those processes." review.md
now gives this to the main session ("Check that the agent and the commands it
started have ended") before it releases a slot. The plan notes that the
incidents behind this subject happened with native agents, "which now become
the usual route". The subject still treats them as the exception. Relatedly,
`former design launching-routes-say-so (cli)` says every launching route names its
cost. A native launch is a route that carries no such notice. Say that this
covers our own commands.

### 7. `design@knowledge-architect@supported-clients` argues both ways (defect)

Two paragraphs were inserted and the old ones left. The subject now says each
harness launches its own agents for reviews, and also that

- "the shared entry and operations supply discovery, guidance, execution and
  recovery", and independently installed native skills and nested agent
  dispatch are unnecessary;
- "Main support alone promises neither native worker continuation" and
  capabilities must be verified separately before being offered. review.md
  already offers continuation through `SendMessage` and `followup_task`. The
  harness study has probes for both. The planned trial has not run.

The plan names two statements here to revise, and step 3 lists the subject
while its status reads "Written". The managed route still exists, so
describing it is right. What is missing is which route is usual, which is
secondary and what is untried. The same subject declares reliance on
`worker-selection` and `adapter-boundary` alone. Those support only the
managed half.

### 8. An open issue reports a settled question as open (defect)

`former issue orchestration-ownership (orchestration)`: "The owner deferred the
question while we worked on knowledge. No goal has been withdrawn." The owner
has since agreed to remove the manager and both goals (Q1448 to Q1460). It is
right that the issue and goals remain until the removal. But a reader of
`klarch issues`, or of the two goals it cites, finds no pointer to
`plan@plans@native-delegation` and could reopen the discussion or invest in
the manager. A sentence and a citation would do.

### 9. This repository's merge instructions weaken the new requirement (defect)

.knowledge-architect/handbook-src/integration.md:17, published in Contribute:
"For gaps, ask readers directly or use the managed review operation. Choose
coverage according to the consequences." The range edited another line of this
file. The method now fixes the questions and says the managed route remains
only for a worker from another harness. A contributor following the local
procedure at merge time could conclude coverage is a matter of choice.
Replacing mentions of managed operations is planned for step 5. The coverage
sentence need not wait.

### 10. Evidence for the harness claims lives only in the plan (knowledge at risk)

`agent-definitions` and `independent-judgement` state as plain fact that
neither harness can import a role, that Claude Code silently loads one of two
agents with the same name, and that Codex copies the whole conversation by
default and a definition cannot prevent it. They give no version, source or
reliance. The evidence (Claude Code 2.1.354, Codex 0.179.0, documented versus
probed, and a difference between Codex agent versions) is in
docs/plans/native-delegation/material/harness-capabilities.md. That Codex
default depends on the agent version, so the design's unqualified statement
is also too broad.

These are the premises whose change would justify dropping the generated
copies. Someone revisiting that choice would have to repeat the probes. The
plan's rehoming step (6) covers existing grounding under harnesses, not this
study. `grounding@methodology@handbook-file-reads` already covers the
32 KiB limit and is not cited from here.

The study also says that Claude Code 2.1.337 refusals about paths outside the
worktree were partly relaxed. `grounding@harnesses@claude-worktree-entry`
reports those refusals against reviewers writing to scratch, and native
reviewers now depend on that. It needs a pointer or a rerun.

### 11. Issues whose occasion has arrived (improvement)

- `issue@methodology@startup-instructions-by-role`: its re-entry point is
  "the next design of subagent startup". This was it. `agent-definitions`
  accepts that agents receive all of AGENTS.md and never cites the issue. The
  issue's lead, `omitClaudeMd`, was not addressed in the design either.
- `issue@create@a-component-in-a-harness-directory-is-accepted`: opens with
  "The handbook now uses a different directory." We generate into
  .claude/agents/ again. `init` refuses our own subdirectory. The general
  case is still open. The harness study partly answers its question
  (recursive scan, identity by `name`).
- `former issue visibility-of-investigator-context (orchestration)` and
  `a-dispatched-agent-can-hand-back-while-its-own-agents-run` treat native
  agents as the residual case.
- `former issue dispatched-agents-write-their-report-as-they-work (orchestration)`
  says the harness can refuse writing report.md. The study reports that fixed
  in Claude Code 2.1.347. Every role now depends on that file. My own write
  of this report with the file tool succeeded.

### 12. The plan contradicts its own status in places (minor)

- "Short replies and full reports" is "Agreed, wording to discuss", with
  "Proposed text" and "Points to settle". Step 1 says the reporting text is
  done, and agent-conditions.md contains it. One listed point, where to save
  a report when there is no plan, is answered in review.md.
- "Say plainly that an essential responsibility is mandatory" says the
  instructions "do not" make it clear and that "mandatory appears nowhere".
  Step 3 changed that.
- "Branches that change a role" ends "Teach this in step 3". It is taught.
- The quoted review text differs slightly from what was published (for
  example the added "Never review from a fork"). Say which is authoritative.

### 13. Smaller points

- crates/cli/README.md:340 describes `harness = []` as "no independent worker
  launches". It also deletes every definition: my trial retired all of them.
  The README's account of the setting never mentions definitions.
- `design@check@only-check-compares-installed-files` lists what `commits`
  requires. In my trial `commits` passed a commit that hand-edited one
  definition and dropped another, while `check` reported the edit. That fits
  the subject's reasoning, but it does not say definitions are included.

## Was anything lost from the plan?

No. I compared docs/plans at fe8491e4f and HEAD. Only the README differs, by
33 insertions and 48 deletions. The one heading that disappeared, "Still to
design", became "Settled while generating them". I followed each of its ten
items to the new section, a design subject, the code or the method. The
proposed reviewer opening was replaced by a pointer to agent-opening.md. The
review text, the trial criteria, the reports and the order of work are all
present.

## What withstood examination

- The goal's wording matches the text the plan records as approved. I did
  not check that against the conversation.
- `goal@independent-review` against early scrutiny: `early-scrutiny` still
  holds. Timing stays free and early answers count.
- One mandatory round against the evidence on repairs: the subject keeps both
  sets of figures and states the accepted cost.
- `repair-decisions` and `session-carries-its-own-work` remain sound.
- Records of managed workers starting without AGENTS.md, and published roles
  keeping the project context, describe what exists.
- The changelog entries match the behaviour I tried: ownership, deletion and
  selection by `harness`.
- The new exception in `setup-ownership` is implemented and tested.
- `cargo klarch check` passes.

## Coverage and gaps

Read in full: the recording and review methods, the plan, goals, assumptions,
the harness study, independent-scrutiny.md, delivering-instructions.md, both
agent-configuration.md design files, the model's one, and the orchestration,
agents and harnesses design. Read in part: the principles, create and
worktree-pool design, generated-files-and-fixes.md, the CLI and check
READMEs, and about 20 issues. I searched the rest by term only, so an
untouched passage using none of those words could have escaped me.

I launched no agent, so nothing here says whether a harness behaves as
described. I did not read the transcript or check the Q numbers. The trial
used the release binary built from this checkout, in a disposable project.
