# Project record review, 63a6d5231..9ebdc7d66

Question given: which conclusions elsewhere no longer hold, and what could readers no longer find?
Checkout: .git/klarch/worktrees/3 at 9ebdc7d66, not edited. Trials t1, t1c and t2 are beside this file.
I started without the authoring conversation. I received AGENTS.md, the owner's personal instructions
and the assignment. I read work-record.md early, after the diff and the plan, so only findings 2 and 7 clearly precede it. For finding 1, I
read the tool calls of two earlier reviewers in session c751a0e2 (inc.py and inc2.py extract them).

## Findings

### 1. The grounding explains the live checkout incidents by the wrong mechanism, and the new rule leaves it open (defect, demonstrated)

`grounding@harnesses@failed-directory-changes`, "What this shows": the agent's shell "starts in the
directory of the session that launched it and returns there", so a failed `cd` "acts on live work".
`design@methodology@agent-definitions` relies on it, and agent-conditions.md draws its rule from it.

The transcripts show something else for the Git commands in both incidents.

| Incident | Where the shell was when Git ran |
| --- | --- |
| Architecture reviewer, 22 December 18:35 UTC | `cd <scratch>/architecture; mkdir -p trial && cd trial && klarch init p; cd p`. `init` refused, `cd p` failed, and Git ran in <scratch>/architecture/trial. |
| Record reviewer, 23 December 08:50 UTC, first attempt | `cd $S && ... init trial`; `cd $S/trial` failed, and Git ran in its scratch directory $S. |
| Record reviewer, second attempt | Shell in the author's feature worktree. The recorded explanation is right for this one. |

In the first two the agent was in its own scratch directory. That directory lies inside the principal
checkout and is no repository, so Git walks up and acts on the principal checkout.

I met it today. `klarch init` refused in t1, a directory that existed. There,
`git -C <scratch>/t1 rev-parse --show-toplevel` printed /home/teo/dev/knowledge-architect. So an agent that
follows every new sentence (`cd <absolute directory> || exit 1`, `git -C <directory>`, "check that its
directory exists") and then runs `git -C <trial> add -A` stages the owner's unfinished work in the principal checkout.
What helps is checking that `git -C <trial> rev-parse --show-toplevel` prints the trial, or running `git init` first.
The harm was nil both times only because the principal checkout was clean.

The second attempt also shows something the grounding omits. It began with `set -eu` and tested the top level.
Those tests failed and the script carried on. I reproduced this in Claude Code's Bash tool here:
`set -eu; false; echo survived` prints "survived", and so does a failed `cd` under `set -e`.
An author who trusts `set -e` as a guard is unprotected. I did not establish the cause or test Codex.

The plan repeats the explanation ("the command ran where the shell happened to be"), which is literally true but
does not name the place.

### 2. `design@knowledge-architect@supported-clients` says the usual route is untried (defect, demonstrated)

docs/design/agent-configuration.md: "The usual route has yet to be tried from the definitions." c9b07ce4b wrote it.
25402b51e then recorded a trial on Claude Code in the plan (33 of 33 deliveries, three real reviews) and left this
subject alone. True today: tried on Claude Code 2.1.354, untried on Codex. A reader deciding whether the managed
route can go would take the evidence to be missing for both.

### 3. What the trial established lives only in the plan, and the grounding points the other way on one point (knowledge at risk)

- `grounding@harnesses@native-agent-definitions` rests on a scripted server and says so. The results with real models
  are only in the plan, "What the trial showed": the role, the project context and a fresh start in 33 of 33 runs,
  all 83 directory changes guarded, and the limits (eight roles only delivered, continuation and a transcript review untried).
  `agent-definitions` argues for certain delivery and would lose its best evidence when the plan retires.
- Every role says to write the report "even if your other instructions discourage writing reports". The reason is in the plan alone:
  "Claude Code's own instructions tell agents not to write report files". The grounding says only that Claude Code
  "once refused" and that 2.1.347 fixed it. Someone tidying the roles would conclude the sentence is obsolete.
  It is needed. My own instructions in this run say "Do NOT Write report/summary/findings/analysis .md files".
  trial-instructions.md reports the same.
- `former issue dispatched-agents-write-their-report-as-they-work (orchestration)` still says that the harness can refuse `report.md`
  and that reports therefore go through the shell. The new grounding contradicts it. The earlier review raised this (its 11).

### 4. The transcript review subject still allows only case by case exceptions (defect, contradiction in text)

`design@methodology@check-the-account-the-owner-received`, "Does a short exchange need its own reader?":
"Departing from that responsibility requires a deliberate owner decision for the case." The owner has since ruled that
an exception can stand if its scope is recorded (Q1472). AGENTS.md, the methods and
`design@methodology@configured-workflow` were changed. This passage was not. It is where someone would look before
recording a standing exception for one-word agreements, the very case it discusses, and it says none is possible.

### 5. An open question for the owner is recorded nowhere a reader would look (knowledge at risk)

Two trial reports (trial-instructions.md finding 3, trial-general.md finding 7) ask whether a session may launch an
investigator without permission. AGENTS.md says "Other paid workers still need permission", and Investigate tells the
session to launch one and says nothing of permission. The text at 9ebdc7d66 is unchanged. The plan says the faults the trial found
"have been corrected" and mentions neither this question nor a decision to leave it. No issue holds it. It could be
missed when the owner is next consulted.

### 6. Component creation: a new refusal without its reason, and an issue whose premise reversed

- `design@create@component-command` lists the directories `new-component` and `init --component` refuse. f477a5094 added
  the handbook, its sources and the agent definitions, compared without case. The subject does not mention them. The reason, that the
  next generation deletes the component's documents, is only in a code comment and the commit message. (Gap)
- `issue@create@a-component-in-a-harness-directory-is-accepted` opens "The handbook now uses a different directory". We generate
  into .claude/agents/ again. I tried it: `new-component .claude/agents` still succeeds and the check passes, while our own
  directory below it is refused. "Nothing refuses a directory the harness reads whole" is still right. The new grounding
  answers part of its question (recursive scan, identity by `name`) and is not cited. The earlier review raised this too. (Defect)

### 7. The account of `generate --staged` omits its new refusal (defect, demonstrated)

crates/cli/README.md, "It refuses with exit 2, having staged nothing, when ...", is an exhaustive list without ignored pages.
In t1 the command exits 2 for that reason. `design@check@index-staged-write`, "Change all the entries or none", has the same
list. The behaviour is described only in `design@check@agents-table`, under which definitions exist, where a reader
of the staged command would not look.

### 8. The record argues for optional timing and the instructions now give an order (risk)

`design@methodology@early-scrutiny`, "Why offer the occasion without requiring it?", says to leave the timing to the circumstances
and accepts that a contributor may pass over an occasion. AGENTS.md and the review method now say "Have a plan examined before
building on it", beside "A plan and the work that carries it out are examined separately". The sentence sits outside the essential
responsibilities, so the subject is not false. But it never mentions plans, and a maintainer cannot tell whether
skipping a plan's review is permitted. The owner's position should be stated there.

### 9. Earlier findings only partly followed

- `assumption@cooperative-participants` still says without qualification that we "can give reviewers the instructions from the revision
  under review". `agent-definitions` now explains when Claude Code does not. The assumption neither says so nor points there.
- `former design launching-routes-say-so (cli)` is titled "on every route that can launch one". The usual route launches paid agents with no such
  notice. Saying it covers our own commands would settle it. (Minor)

### 10. The plan contradicts itself (minor)

- "Nobody else has read" the repairs made after the review of the work. The trial's three reviewers read them. What
  nobody had read is the last repair, 25402b51e and 9ebdc7d66.
- Step 3 is "Done and reviewed, apart from the open questions". Q1470 to Q1472 settled those, and finding 5 is the one left.
- "Say plainly that an essential responsibility is mandatory" still gives "Only the owner can waive it, for the case at hand"
  as agreed text. Q1472 replaced it, which only the opening says.

## Earlier findings this range resolved

From work-record.md: 1 (`init` and harness files), 2 (standing departures, apart from finding 4 above), 3 (what the generator may delete, in every
passage I rechecked except the general sentence "the files in its directory" in `one-list-of-generated-files`), 4 (CLAUDE.md
in the README), 6 (who accounts for native agents), 7 (`supported-clients`, apart from finding 2), 8 (`orchestration-ownership`),
9 (integration.md) and the main part of 10 (harness evidence moved to grounding with versions and reliance).

## What withstood examination

- The new grounding against the capability study: versions, documented versus probed, the two Codex agent versions, sandbox results,
  450 encrypted messages and 52 of 144 forks all agree.
- "Read the scratch report after release": the worktree-pool record confirms that only `prune` deletes scratch.
- `generate --staged` with a corrected but unstaged ignore rule still yields a commit whose clone fails (11 findings in t1c) while
  `check --staged` and `commits` pass. crates/knowledge/check/docs/design/git-and-the-walk.md already records that limit, and the message now says to stage the rule.
- The goal's new wording has one citing subject, `independent-judgement`, whose use of it still holds.
- `cargo klarch check` passes.

## Coverage and gaps

Read in full: every record, changelog, README and bundle change in the range, the plan, the recording method and the repository guide.
Read in part: the subjects around each change, the trial reports and earlier reports, and about ten untouched issues. Other untouched
records I searched by term only, so one that uses none of those words could have escaped me.
I read only the tool calls around the two incidents, not the authoring conversation. I did not verify what the owner
ruled at Q1470 to Q1472. Codex was not run. No process of mine is running.
