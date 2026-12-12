# Deliberation of the spec on operating conditions

## Threads

### Code is designed for the operating conditions its Component states, a principle shipped to target projects `##envelope-principle`

Proposed by the session, transcript 1, L159, from the owner's proposal of L7 (`argument@operating-conditions@arg-3`). Final state:
approved. Moved by `argument@operating-conditions@arg-7`, `argument@operating-conditions@arg-14`, `argument@operating-conditions@arg-24`, `argument@operating-conditions@arg-29`, `argument@operating-conditions@arg-48`, `argument@operating-conditions@arg-49`. The owner ruled at L162 that
it is a principle here that also ships, and that whether a project states any bound, and which, is
the project's choice; the owner confirmed it, after the record search, by the word at L531 on the
checkpoint table of L521. Its shape is in the README's decided design, "envelope-principle".

### Each Component states its operating conditions in one head of its own design home, and no root head states a shared condition `##envelope-home`

Proposed by the session, L159 (`argument@operating-conditions@arg-15`). Final state: approved. The owner agreed on the shape at
L162. The session moved the shared condition from the principle to a root head at L166 (`argument@operating-conditions@arg-29`),
reworded it after the seed review at L362 (`argument@operating-conditions@arg-37`), and dropped the root head after the record
search at L483 (`argument@operating-conditions@arg-40`). The owner approved the drop at L493 (Q2). Its shape is in the README's
decided design, "envelope-home".

### The line between static and concurrent cases is drawn per Component, never in the principle `##static-versus-concurrent`

Proposed by the session, L159 (`argument@operating-conditions@arg-10`, `argument@operating-conditions@arg-16`), as a question to the owner. Final state: approved.
The owner ruled at L162 (`argument@operating-conditions@arg-25`) that the static cases are the check-and-abort case of L7, covered
by one refusal, and that the line is decided per Component and per feature, with no global answer.
Its shape is in the README's decided design, "static-versus-concurrent".

### Outside the operating conditions, nothing is owed but guards of one check at a site that already performs the operation, and the report of an observed failure `##outside-floor`

Proposed by the session, L159 (`argument@operating-conditions@arg-9`, `argument@operating-conditions@arg-17`). Final state: approved. The owner agreed at L162,
adding `thread@operating-conditions@centralize-or-issue` (`argument@operating-conditions@arg-26`); the session added the exit-code clause after the record
search, L483 (`argument@operating-conditions@arg-44`). Its shape is in the README's decided design, "outside-floor".

### A case left to several sites gets a centralising shape at design, or a design issue at review `##centralize-or-issue`

Proposed by the owner, L162 (`argument@operating-conditions@arg-26`); made checkable by the session, L166 (`argument@operating-conditions@arg-30`); its re-entry
point narrowed after the record search, L483 (`argument@operating-conditions@arg-42`). Final state: approved, on the owner's
word at L176 and at L531. Its shape is in the README's decided design, "centralize-or-issue".

### Plan-then-write is the principle's example, not an instruction of its own `##plan-then-write`

Proposed by the owner, L7 (`argument@operating-conditions@arg-5`); the session proposed it as an example, L159 (`argument@operating-conditions@arg-18`). Final
state: approved: the owner ruled at L162 that it serves as an example. Its shape is in the README's
decided design, "plan-then-write".

### The adversarial reviewer reads the operating conditions heads and still attacks everywhere, and the dispatcher triages each failure `##review-scope`

Proposed by the session, L159 (`argument@operating-conditions@arg-12`, `argument@operating-conditions@arg-19`), with the reviewer barred from attacking outside
the operating conditions. The owner objected at L162 (`argument@operating-conditions@arg-27`); the session moved to the owner's
position at L166 (`argument@operating-conditions@arg-31`, `argument@operating-conditions@arg-32`), then reversed `argument@operating-conditions@arg-32` after the record search, on
`principle@reviews-judge-by-the-writer-s-criteria`, L483 (`argument@operating-conditions@arg-41`). Final state: approved by the
owner at L493 (Q3). Its shape is in the README's decided design, "review-scope".

### A situation is added to the operating conditions where it is outside the intended use and covering it needs more than one site `##exclusion-admission`

Proposed by the session, L166 (`argument@operating-conditions@arg-33`), from the owner's point of L162 (`argument@operating-conditions@arg-28`); revised after the
record search, L483 (`argument@operating-conditions@arg-43`, `argument@operating-conditions@arg-45`). Approved on the owner's word at L176 and at L531,
with the fork "only where nothing ranks the two". At the review of this spec the session found both
mixed cases ranked by the record, so the fork reaches no case (`argument@operating-conditions@arg-62`):
an application of the approved condition, closed by the session on that argument and reported to
the owner under "Decided". Final state: approved. Its shape is in the README's decided design,
"exclusion-admission".

### Operating conditions enter a project at design, where code touches state another actor can change, and at the triage `##target-projects`

Proposed by the session, L159 (`argument@operating-conditions@arg-20`); the owner set the two moments at L162 (`argument@operating-conditions@arg-28`); the
session set the trigger at L166 (`argument@operating-conditions@arg-34`). Final state: approved, on the owner's word at L176 and at
L531. Its shape is in the README's decided design, "target-projects".

### One fragment, hosted by the design and development skills, carries the rule; the triage stays in the development skill `##shipping-form`

Proposed by the session, L166 (`argument@operating-conditions@arg-35`); revised after the seed review, L362 (`argument@operating-conditions@arg-38`), and after
the record search, L483 (`argument@operating-conditions@arg-46`, `argument@operating-conditions@arg-47`). Final state: approved, on the owner's word at L176 and at
L531. Its shape is in the README's decided design, "shipping-form".

### No sweep of existing guards `##existing-guards`

Proposed by the session, L159 (`argument@operating-conditions@arg-21`). Final state: approved: the owner ruled at L162 "no sweep".
Its shape is in the README's decided design, "existing-guards".

### In knowledge-architect, an operating condition of a shipped tool is an ask of the second source, argued by its head `##guarantee-reading`

Opened by the session after the record search, L483 (`argument@operating-conditions@arg-39`), on a
verdict citing `goal@serves-one-kind-of-project` and `goal@the-owner-decides`. The owner took reading
A at L493 (`argument@operating-conditions@arg-51`), as an ask of target projects in
knowledge-architect only; the session corrected the premise at L513 on `principle@ask-by-reliance`
(`argument@operating-conditions@arg-52` to `argument@operating-conditions@arg-56`); at L517 the owner
declined A′, the reservation of each condition to the owner's word, and confirmed the session's
reading that such a condition is a second-source ask, argued by its head. Final state: approved. At the first transcript review of this spec the session took the sentence on asks of
`principle@workflow-designed-within-expectations` to defeat the ruling's premise and recorded the
condition as no ask; the design-conformance and decision-record reviews showed the condition meets
every term of the second source, and that sentence speaks of an expectation, which an operating
condition is not; the reading the owner confirmed stands, and the setup skill lists such an ask, per
`design@agent-skills@asks-stated-in-installed-text` (`argument@operating-conditions@arg-61`). Its
shape is in the README's decided design, "guarantee-reading".

## Arguments

### Adversarial reviews of pure code lead to real fixes `##arg-1`

L7, owner; `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@target-projects`, transcript 1.

The owner reported an observation: on code of pure functions with no side effects or large untrusted boundaries, adversarial reviews always lead to real fixes and better code, citing the engine of thaum and, as the owner thinks, the checks over the model here.

### Past a large untrusted surface, the adversarial cases have no limit and their repairs degrade the code `##arg-2`

L7, owner; `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@outside-floor`, `thread@operating-conditions@centralize-or-issue`, transcript 1.

The owner argued that once the untrusted surface grows (here, the tools driving git, the tools writing files, and to a degree the model's reading) the adversarial cases are near infinite and often unlikely, and repairing them yields slower code with special cases handled at several places, and, as the owner believes, code that may be less robust in the intended and likelier environment.

### State the situations code is designed for, and accept errors outside them `##arg-3`

L7, owner; `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@outside-floor`, transcript 1.

The owner proposed stating a clear scope of the situations under which code is expected to work, accepting errors outside it while still trying to detect them and react in advance, by analogy with the workflow's expectation set.

### History may assume no other user of git on the refs it rewrites `##arg-4`

L7, owner; `thread@operating-conditions@envelope-home`, `thread@operating-conditions@static-versus-concurrent`, `thread@operating-conditions@outside-floor`, transcript 1.

The owner's example: `history` can expect that nobody else uses git on the refs it is rewriting; some effort to detect such use and abort early is worth it, perfect recovery is not owed, and leaving a wrong state under such adversarial conditions is, in the owner's view, defensible.

### Plan-then-write: accumulate the writes, check once, write all `##arg-5`

L7, owner; `thread@operating-conditions@plan-then-write`, `thread@operating-conditions@outside-floor`, transcript 1.

The owner's second example: to write many files without overwriting and without partial files on failure, pure functions return paths and contents accumulated in a struct, one check of the destination, then one write of everything; a concurrent writer in that window is unlikely and accepted as a failure with an uncleaned state, left to the user, since no tool can handle everything an adversary can do on a unix filesystem during its run.

### The repairs an adversarial review asks stay inside the intended use, and target projects are warned `##arg-6`

L7, owner; `thread@operating-conditions@review-scope`, `thread@operating-conditions@target-projects`, transcript 1.

The owner concluded that adversarial reviews, or at least the repairs they ask for, stay bounded to the intended use cases, and that target projects should be warned of the principle and asked to define their bounds, if any.

### The expectations principle is the same mechanism, for instructions and checks `##arg-7`

L159, session; `thread@operating-conditions@envelope-principle`, transcript 1.

"`principle@workflow-designed-within-expectations` is the same mechanism you describe, applied to the workflow and the checker." Its argument quoted: "The situations an adversarial owner, an environment or a project's shape can create have no limit, so without a bound on the situations served, the instructions and the checks grow with each one found." Its expectations only cover "how the owner drives the sessions of the agents, or the shape of the project"; "No text tells a target project to bound its own code this way."

### The lose-nothing rule states no bound `##arg-8`

L159, session; `thread@operating-conditions@existing-guards`, `thread@operating-conditions@envelope-principle`, transcript 1.

"`principle@a-tool-s-writes-lose-nothing-the-project-wrote` has no bound." "\"Refuses before its first write\" is a check followed by a write. A concurrent writer can act between the two, and the principle does not say whether that case is covered."

### The compare-and-swap of a ref write is a guard at no extra cost `##arg-9`

L159, session; `thread@operating-conditions@outside-floor`, transcript 1.

"`design@git@ref-writes-never-overwrite-another-writer` serves the concurrent case on purpose." "This guard is nearly free, because git's `update-ref <new> <old>` does it in one call at the one site that writes."

### The history holder heads handle static hand-made states, not concurrency `##arg-10`

L159, session; `thread@operating-conditions@static-versus-concurrent`, transcript 1.

"The `history` heads show the cost you describe, but it is not concurrency." `design@history@a-holder-reaches-the-commits-through-no-backup-ref` "handles a symbolic ref that points into `refs/klarch-history/`, a chain of two such refs, and a locked worktree whose directory was deleted"; "None of these states arises from a concurrent run. They are hand-made states that exist before the run starts."

### A guard against an unusual case refused the intended use of reword `##arg-11`

L159, session; `thread@operating-conditions@envelope-principle`, later `thread@operating-conditions@exclusion-admission`, transcript 1.

"The record also holds evidence for your \"less robust in intended use\" claim." `design@history@reword-refuses-no-range-another-ref-points-into` records that the rival guard "refuses every reword of a branch reviewed in the pool". "That is a guard against an unusual case that breaks the intended case."

### The adversarial reviewer has no notion of the intended situations `##arg-12`

L159, session; `thread@operating-conditions@review-scope`, transcript 1.

"The adversarial reviewer's only scope rule today is \"An input the code refuses is no finding; an input it accepts and mishandles is.\" It has no notion of a situation outside the code's intended conditions."

### Open issues sourced from adversarial reviews, counted per Component `##arg-13`

L159, session; `thread@operating-conditions@envelope-principle`, transcript 1.

Measurement: "Open issues that name an adversarial reviewer as their source (`grep -lis adversarial`, open entries only): check 7, agent-skills 7, mutate 6, create 3, git 3, model 3, worktree-pool 2, transcript 1, root 1."

### Widening the expectations principle to code puts per-Component machine conditions into a text about the owner `##arg-14`

L159, session; `thread@operating-conditions@envelope-principle`, transcript 1.

Rival "widen `principle@workflow-designed-within-expectations` to cover tools" defeated: "that principle ships its expectations to every installing project as one fragment, and uses them as the scope test for edits of the installed text. Its subject is the owner's behaviour. Operating conditions differ by Component, and they bound code rather than instructions. Merging the two would put per-Component machine conditions into a fragment about the owner."

### Operating conditions earn a head per Component; one principle per condition is defeated `##arg-15`

L159, session; `thread@operating-conditions@envelope-home`, transcript 1.

Each Component's conditions "earn a head by test 2 of what earns a head, then in the primer, now `skill@knowledge-architect-decision-recording@what-earns-a-head`, because they are a decision about an absence, respected at every site." Rival "one principle per condition" defeated: "a principle constrains every Component it names, while \"refs under the backup prefix are history's\" only means something to `history`." (The shared condition then proposed in the principle: "while a command runs, no other process writes the refs, the index or the files it reads or writes".)

### Concurrent cases are unbounded; static cases are detected by one read before the first write `##arg-16`

L159, session; `thread@operating-conditions@static-versus-concurrent`, transcript 1.

"Concurrent: another actor changes the state during the run. This case is unbounded, and is mostly undetectable short of locks." "Static: an unusual state exists before the run starts ... A single read before the first write detects this case." Default: "a static case that the plan already reads costs one refusal, so I would keep cheap refusals of static states and drop only the recovery from them."

### Owing nothing outside drops a free guard `##arg-17`

L159, session; `thread@operating-conditions@outside-floor`, transcript 1.

Rival "outside, nothing at all": "It drops the compare-and-swap and gains nothing measurable, since the call costs the same."

### Plan-then-write is the default code shape applied to writes `##arg-18`

L159, session; `thread@operating-conditions@plan-then-write`, transcript 1.

"The development skill already states \"the logic pure and tested without its side effects\", and this shape is that rule applied to writes." Rival "a default shape in the development skill for every command that writes more than one file" left open "until I have checked whether `create` already writes this way (not checked yet). If several writers do it differently, that is an argument for the instruction."

### Neither an untold reviewer nor a forbidden one serves the bound `##arg-19`

L159, session; `thread@operating-conditions@review-scope`, transcript 1.

"Rival A: the reviewer is not told, and the dispatcher filters. This keeps the cost you observe: the reviewer still spends its run on excluded cases." "Rival B: the reviewer reports nothing outside the conditions. This loses the only evidence that conditions were drawn too narrowly: an excluded case that turns up in intended use."

### Optional operating conditions are no ask, and the setup gains no step `##arg-20`

L159, session; `thread@operating-conditions@target-projects`, transcript 1.

"Because another mode ships, this is no ask under `principle@ask-by-reliance`, and the setup skill gains no step." Rival setup step: "It puts a question per Component to an owner who has not yet met a case."

### A sweep now reviews code nobody is changing `##arg-21`

L159, session; `thread@operating-conditions@existing-guards`, transcript 1.

Rival "a sweep now, with an issue listing candidates. It spends a review pass on code nobody is changing."

### The robustness claim is qualitative; one checkable instance exists `##arg-22`

L159, session; all threads, the robustness claim, transcript 1.

"\"Code that handles adversarial cases is less robust in intended use\" is a qualitative claim, so it can open a thread but not close one. Point 5 of the grounding is one checkable instance."

### The work fails the contract test of bounded work `##arg-23`

L159, session; the class of the work, transcript 1.

"The work adds a principle, changes installed text that target projects receive, and gives them a new kind of thing to rely on (declared conditions), which fails test 2 of bounded work."

### The principle ships, and stating operating conditions is each project's choice `##arg-24`

L162, owner; `thread@operating-conditions@envelope-principle`, transcript 1.

The owner held that the rule is a principle here and must also ship to target projects, since it applies everywhere, while whether to state any bound, and which, is each project's choice.

### The static and concurrent line is decided per Component, never in the principle `##arg-25`

L162, owner; `thread@operating-conditions@static-versus-concurrent`, transcript 1.

The owner said the static cases fall under the easy check-and-abort-before-acting case of the first message, covered by a refusal at one point, and that the static/concurrent distinction belongs in no general principle, has no global answer, and is decided per Component and per feature, by this repository or by a target project.

### A centralising shape at design, or a design issue when the repair needs a large refactor `##arg-26`

L162, owner; `thread@operating-conditions@outside-floor`, `thread@operating-conditions@centralize-or-issue`, transcript 1.

The owner added that a larger design of the code be considered that removes the need to handle the case at several places, for instance by centralising it as the plan then write shape partly does: either at design time, or, where an adversarial review finds it and it needs a large refactor, recorded as an open issue, probably a design issue.

### The cost is in the repairs, a real defect can lie outside the bounds, and the bounds can be wrong `##arg-27`

L162, owner; `thread@operating-conditions@review-scope`, transcript 1.

The owner objected to the session's position: in the owner's opinion most of the cost lies in the repairs, not in the reviewer's run; a real issue could be found by attacking outside the stated bounds, which the owner is not fully certain of; limiting the attack defeats the point of the adversarial reviewer; and recorded bounds may exclude cases meant to be covered without anyone noticing at the time they were written.

### Operating conditions enter at design and at the triage of adversarial findings `##arg-28`

L162, owner; `thread@operating-conditions@target-projects`, `thread@operating-conditions@review-scope`, `thread@operating-conditions@exclusion-admission`, transcript 1.

The owner said bounds need a moment to enter a project, which should be feature design, so the design skill should ask to discuss the intended conditions of use; and that the adversarial reviewer also surfaces uncovered conditions, so each adversarial finding is handled by deciding whether the case is added to the excluded conditions or repaired.

### A shared condition cannot sit in a shipped principle `##arg-29`

L166, session; `thread@operating-conditions@envelope-home`, `thread@operating-conditions@envelope-principle`, transcript 1.

"You said the principle ships to target projects, and that which bounds to state is each project's choice. So that condition cannot be in the principle: a target project would receive a bound it never chose." It "moves to one head in the root's design home, `register@knowledge-architect@design`."

### More than one site, or an extra pass, is the checkable form of a large refactor `##arg-30`

L166, session; `thread@operating-conditions@centralize-or-issue`, transcript 1.

"\"Large refactor\" needs a checkable form. I propose the floor's own test, \"more than one site, or an extra pass\"." Rival "repair it in place, at every site. This is what produces the code you described, with special cases spread over several functions."

### The reviewer's scope stays, and the triage sorts its findings `##arg-31`

L166, session; `thread@operating-conditions@review-scope`, transcript 1.

"I move to your position. You argued that the cost is in the repairs, that a real defect can be found outside the bounds, and that the bounds can exclude a case we meant to cover. My earlier position had no answer to the last two. So the reviewer's scope stays as it is today, and the change is in how its findings are handled." (Followed by the four-outcome triage table, part 2.)

### A reviewer's label duplicates the dispatcher's judgement `##arg-32`

L166, session; `thread@operating-conditions@review-scope`, transcript 1.

Rival "the brief gives the reviewer the conditions, and the reviewer labels each failure" defeated: "the dispatcher still has to judge whether each exclusion is intended, so a label from the reviewer does work that is done again. Giving the reviewer the conditions could also steer it away from excluded cases. That second effect is my assumption, not a measurement." (Overtaken by `argument@operating-conditions@arg-41`.)

### The admission test mirrors the expectations principle's `##arg-33`

L166, session; `thread@operating-conditions@exclusion-admission`, transcript 1.

"It mirrors the admission test of the expectations principle": "the situation is outside the intended use, and covering it needs handling at more than one site, or an extra pass." "When only one holds, the choice between repairing and excluding is a fork that no goal ranks, and it goes to you." Rival "every exclusion goes to the owner. That puts a question to you on each finding the test already settles."

### The conditions thread opens only for code that touches state another actor can change `##arg-34`

L166, session; `thread@operating-conditions@target-projects`, transcript 1.

"To stay within `goal@only-needed-instructions`, the design skill opens that thread only where the work's code reads or writes state that another actor can change: files, git, processes, the network. A pure function gets no such thread." Rival "a thread in every design discussion. For pure code, which your observation says adversarial review already serves well, it would produce no bound."

### One fragment hosted by the design and development skills `##arg-35`

L166, session; `thread@operating-conditions@shipping-form`, transcript 1.

One fragment hosted by the design and development skills, "This is how the expectations ship, per `design@agent-skills@expectation-set-bounds-scope`." "Rival A, the primer: every session would load it, and most never design such code or triage such a finding. That is the size cost described in `primer@where-knowledge-goes`." "Rival B, one host plus a pointer from the other: the pointer is followed at the moment of triage, which is the cost the same section counts."

### No split is needed in the one Rust unit the work writes `##arg-36`

L290 scout report, L311 session's check; no thread, the work's code, transcript 1.

"No split is needed before this work. No split signal holds for the one Rust unit it writes into, and all of its code belongs to an existing crate." Session at L311: "`FRAGMENT_HOSTS` sits inside the test module (`#[cfg(test)] mod tests` opens at line 42, and the list starts at line 182), and the file has 617 lines."

### A shared condition as worded puts the worktree pool outside its own purpose `##arg-37`

L316 seed reviewer, L362 session; `thread@operating-conditions@envelope-home`, transcript 1.

Seed reviewer: "Read whole, that condition would place the pool's own purpose outside its conditions." Session: "that wording would put the worktree pool outside its own conditions, because the pool exists so that concurrent agents of one clone can share slots, through exclusive lease files (`design@worktree-pool@slot-lease`). I reworded the condition in the draft: \"…other than through a coordination the tool itself provides, such as the leases of the worktree pool\"." (Overtaken by `argument@operating-conditions@arg-40`.)

### The host list is the session's, so no head records it `##arg-38`

L316 seed reviewer, L362 session; `thread@operating-conditions@shipping-form`, transcript 1.

"Which installed texts host a fragment is decided by the session (`design@agent-skills@host-lists-are-the-session-s`), so no head records the host list. A head records only the triage and the trigger for the design skill's conditions thread, and only where an entry test admits it." Also: 63 entries added to the search, none as a seed, "because the work changes none of them."

### Reading A: an operating condition of a shipped tool narrows the guarantee `##arg-39`

L483, session; `thread@operating-conditions@guarantee-reading`, `thread@operating-conditions@exclusion-admission`, transcript 1.

The goal's words "knowledge-architect guarantees its working only as far as a project follows what knowledge-architect asks"; `goal@the-owner-decides` reserves "each addition, tightening or removal of a condition of `goal@serves-one-kind-of-project` or of an ask that goal names". "This repository's tools (`history`, `create`, `mutate`, the worktree pool, the checker) run in target projects. So an operating condition of one of those tools limits what knowledge-architect guarantees to every target project." Default A: "The goal's sentence is about what a target project can rely on, and \"do not run git against the refs a rewrite moves while it runs\" is something knowledge-architect then asks of how a project uses the tool." (Premise corrected by `argument@operating-conditions@arg-52`.)

### The shared root condition does not hold for every tool, and is dropped `##arg-40`

L483, session; `thread@operating-conditions@envelope-home`, `thread@operating-conditions@existing-guards`, transcript 1.

Material finding 2, the shared root condition dropped: "Read whole, the \"shared\" condition does not hold for every tool": the pool (`design@worktree-pool@slot-lease`); `mutate` (`design@mutate@restore-by-comparison`, `design@mutate@hard-kill-leaves-the-command`); parallel agents on disjoint files (`issue@agent-skills@how-parallel-work-is-partitioned-among-agents`). "A shared condition with one carve-out per tool is per-Component conditions written in one place. It would also state bounds for Components that no design or triage needed yet, which is the sweep you refused under `thread@operating-conditions@existing-guards`." With no root head "the two `check-reversal` verdicts disappear (`design@git@ref-writes-never-overwrite-another-writer`, `design@mutate@hard-kill-leaves-the-command`)". "Each Component's conditions are written when a design or a triage first needs them."

### A reviewer that does not know the writer's operating conditions raises excluded failures at every round `##arg-41`

L483, session; `thread@operating-conditions@review-scope`, transcript 1.

Material finding 3, reviewer labelling on `principle@reviews-judge-by-the-writer-s-criteria`: "A finding it raises has no repair that the writer's instructions give, so the next round raises it again." "A reviewer that does not know the operating conditions reports, as findings, failures that the writer's criteria exclude, and does so again at every checkpoint." The reviewer still attacks everywhere (keeping the owner's point of `argument@operating-conditions@arg-27` that a real issue can be found outside the bounds) and the dispatcher still checks each exclusion (keeping the owner's point that bounds may exclude an intended case). "The rival I defeated last round, \"the reviewer labels\", lost only on duplicated judgement and on an assumption about anchoring. The principle outranks both." (Reverses `argument@operating-conditions@arg-32`.)

### The re-entry point names a design that writes the handling `##arg-42`

L483, session; `thread@operating-conditions@centralize-or-issue`, transcript 1.

Re-entry point becomes "the next design whose work writes the handling of that case", not "the next design of that code". "Any edit meets the second, which is the failure `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` records."

### An exclusion is a fork only where nothing ranks repairing against excluding `##arg-43`

L483, session; `thread@operating-conditions@exclusion-admission`, transcript 1.

"`thread@operating-conditions@exclusion-admission` is a fork only where no goal or decision ranks repair against exclusion (`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`)."

### An observed failure is still reported by the exit code `##arg-44`

L483, session; `thread@operating-conditions@outside-floor`, transcript 1.

"The floor keeps reporting a failure the code itself observes through its exit code (`design@check@fix-exit-code-after-a-write`). What is not owed is detecting a concurrent writer that the code cannot see."

### Ordinary use of a target project's system is never excluded `##arg-45`

L483, session; `thread@operating-conditions@exclusion-admission`, transcript 1.

"The admission test gains one limb: a situation that a system a target project uses produces in ordinary use is intended use, and is never excluded (`principle@no-system-a-target-project-uses-is-excluded`)."

### The triage table lives in the development skill alone `##arg-46`

L483, session; `thread@operating-conditions@shipping-form`, transcript 1.

"The fragment holds the principle, the floor, the admission test and the centralise rule, and is hosted by the design and development skills. The triage table lives in the development skill alone, since a host must apply the whole fragment (`design@agent-skills@shared-text-fragment`)."

(Refined at the review of this spec: the fragment holds the design half of the centralise rule alone, its review half going to the development skill.)

### No new agent-skills head is needed `##arg-47`

L483, session; `thread@operating-conditions@shipping-form`, transcript 1.

"The draft's item 7 is dropped. No new agent-skills head is needed: the fragment is one more member of `design@agent-skills@shared-text-fragment`, and the triage has one site. So the work does not depend on `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, which stays unruled."

### The term is always operating conditions in full `##arg-48`

L483, session, from searcher agent-1's "Met outside the task" in L415; `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@shipping-form`, transcript 1.

"The term is always \"operating conditions\" in full, never \"conditions\" alone, so it does not collide with the conditions of a target project in `goal@serves-one-kind-of-project`."

### The evidence for the new instructions is the owner's report and the history holder heads `##arg-49`

L483, session; `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@review-scope`, `thread@operating-conditions@shipping-form`, transcript 1.

"The evidence for adding these instructions (`design@agent-skills@behaviour-additions-need-real-use`) is your report in your first message: the repairs \"with many specific cases handled at multiple places\". The `history` holder heads are the measured instance. The mechanism, in one sentence: a review finding's outcomes have no \"outside the intended use\", so each failure from an accepted input is repaired at the site where it was found."

### The work takes the full path, a spec on one branch `##arg-50`

L483, session; the class of the work, transcript 1.

"Class: full path, a spec on one branch. Target projects gain a new kind of thing to rely on, the operating conditions heads, which fails test 2 of bounded work."

### The owner takes reading A, as an ask of target projects, in knowledge-architect only `##arg-51`

L493, owner; `thread@operating-conditions@guarantee-reading`, transcript 1.

The owner took reading A on the ground that such an operating condition of the shipped tools amounts to an ask of target projects, that they operate within those conditions, and limited this to knowledge-architect itself. (The premise "A means each condition is the owner's to add" is defeated by `argument@operating-conditions@arg-52`.)

### Under the principle on asks by reliance, such an ask is the second source, argued by its head `##arg-52`

L513, session; `thread@operating-conditions@guarantee-reading`, transcript 1.

The Q1 premise corrected by `principle@ask-by-reliance`: "Under the record, an ask of that kind is not yours to add." Its second source, "a property of a target project that an instruction of the installed text, or a tool of knowledge-architect, needs, where knowledge-architect ships no other mode that serves its absence", and "Those are added, changed or removed on their head's argument, and the change reaches the owner as every decision of the agents does." "An operating condition of `history` or `create` is a situation that a tool needs, with no other mode shipped. So if it is an ask, as you said, it is an ask of the second source ... That is reading B, not A. I put A to you without reading this principle, which `primer@owner-word-premise` makes my job before you rule."

### Nothing the work builds waits on the reading `##arg-53`

L513, session; `thread@operating-conditions@guarantee-reading`, `thread@operating-conditions@existing-guards`, transcript 1.

"What rests on this: only whether an exclusion in a tool this repository ships needs your word. This work writes no operating conditions head, since there is no sweep. So nothing it builds waits on the answer."

### B prime and A prime, with their costs `##arg-54`

L513, session; `thread@operating-conditions@guarantee-reading`, transcript 1.

B′: the head states it "and holds it on the admission test's argument", the README lists it "per the README row of the knowledge table", each reaches the owner under "Decided"; "Cost: you see each exclusion after it is decided, not before." A′: "needs either a new sentence in `goal@the-owner-decides`, which is a goal change and yours to draft, or a reversal of `principle@ask-by-reliance` for this kind of ask." "Cost: one ruling per exclusion, and a third category of ask in the record."

### The shipped fragment says nothing about asks `##arg-55`

L513, session; `thread@operating-conditions@shipping-form`, `thread@operating-conditions@target-projects`, transcript 1.

"The shipped fragment says nothing about asks: in a target project, whether to state operating conditions for its own code, and which ones, stays that project's choice."

### These asks are stated, never verified `##arg-56`

L513, session; `thread@operating-conditions@guarantee-reading`, transcript 1.

"these asks cannot be checked at adoption. A tool cannot verify that nobody runs git against its refs. They are stated, never verified, the way the expectations are." `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` "already records that asks do not reach adopters, and the README listing is the part of that gap this work closes for these asks."

### Nothing has opened a thread since the last new argument `##arg-57`

L521, session; convergence, transcript 1.

"The last new argument I brought was checking your Q1 ruling against `principle@ask-by-reliance`. It produced the B′ correction, and nothing since has opened a thread."

### The premortem's causes, each stressing a thread `##arg-58`

L521, session; premortem causes, each stressing a thread, transcript 1.

1. `thread@operating-conditions@exclusion-admission`: "Exclusions become an escape from real defects. Both limbs of the admission test are judged by the session, so a failure inside the intended use gets excluded." Evidence: "an operating conditions head later reversed because the intended use met the excluded situation."
2. `thread@operating-conditions@review-scope`: "The reviewer stops attacking outside the operating conditions once it is told what they are." "I named this anchoring risk earlier, as an assumption."
3. `thread@operating-conditions@target-projects`: "The design skill's trigger matches nearly every tool, since most of this repository's code reads files or git. The conditions thread then opens in every design and gets answered by rote."
4. `thread@operating-conditions@centralize-or-issue`: "`design` issues from `thread@operating-conditions@centralize-or-issue` pile up and are never re-entered." Same mechanism as `issue@agent-skills@a-split-issue-met-by-bounded-work-is-weighed-by-no-work`.
5. `thread@operating-conditions@guarantee-reading`: "A second-source ask in a README never reaches an adopter." Part of `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter`.
6. `thread@operating-conditions@shipping-form`, `thread@operating-conditions@envelope-principle`: "The fragment's admission test drifts from the expectations principle's test, though the two argue the same bound."

### No acceptance criterion is proposed `##arg-59`

L521, session; acceptance criteria, transcript 1.

"I propose no acceptance criterion. The work builds text, not code, and no cause above has an observable that the built code alone can show."

### The outcome of each verdict of the record search that asks the work to act or to respect a sentence `##arg-60`

Session, at the review of this spec: this item gives every verdict whose action is not `none` its
outcome, those the round after the search, transcript 1, L483, named included. The
verdicts are the lines of the search, which the README links.

| entry | verdict, action | outcome |
| --- | --- | --- |
| `design@agent-skills@behaviour-additions-need-real-use` | constrains, respect | respected: `argument@operating-conditions@arg-49` names the real use, the owner's report and the holder heads of `history`, and the one-sentence mechanism |
| `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` | worsens, respect | answered: the re-entry point names a design that writes the handling, `argument@operating-conditions@arg-42` |
| `design@agent-skills@capabilities-not-structure` | constrains, respect | respected: the conditions thread and the triage are argued as structure the work needs, by `argument@operating-conditions@arg-49`, and the thread opens a question with no answer fixed |
| `issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause` | touches, respect | respected: the fragment asks for no code change outside a design or a triage that weighs it, and the plan then write shape stays an example |
| `design@agent-skills@moving-unwritten-code-is-a-split` | constrains, respect | respected: a centralising shape that moves code a change does not write between modules is a split, stated in the decided design of `thread@operating-conditions@centralize-or-issue` |
| `design@agent-skills@split-issue-reenters-at-planning` | constrains, respect | respected: where the centralising shape moves code, the issue is a split issue, and its re-entry point is the one this head fixes |
| `issue@agent-skills@a-split-issue-met-by-bounded-work-is-weighed-by-no-work` | touches, respect | respected: the re-entry point names a design whose work writes the handling, which bounded work that only touches the code does not meet; the gap the issue records stays its own, named as a premortem cause |
| `design@agent-skills@undesigned-work-is-an-issue` | constrains, respect | respected: the centralise rule's issue is no work known and not designed, since its shape is still to be designed; it takes kind `design`, as a split not carried out does |
| `goal@design-is-recorded-with-its-arguments` | constrains, respect | respected: each exclusion is argued and recorded in an operating conditions head, and a guard leaves by a reversal |
| `goal@design-with-agents-as-counterparts` | constrains, respect | respected: the conditions thread is a thread of the discussion, argued as any other |
| `goal@the-workflow-leads-to-better-code` | constrains, respect | respected: the floor keeps the one-site guards, and the centralise rule moves handling to one site |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | constrains, respect | repaired at this review: in this repository, the one site of a guard or a centralising shape that is an operation in git's terms is the `git` library |
| `design@git@ref-writes-never-overwrite-another-writer` | conflicts, check-reversal | answered at L483: no root head excludes the writer it argues from, so its argument stands unchanged |
| `design@mutate@hard-kill-leaves-the-command` | conflicts, check-reversal | answered at L483: the same |
| `goal@serves-one-kind-of-project` | conflicts, goal-setting | answered by `thread@operating-conditions@guarantee-reading`: an operating condition of a shipped tool is an ask, listed by the setup skill, so the guarantee holds as far as a project follows the asks, the reading the decided design names; and "intended use" is bounded by the goal's conditions and asks, never by what current target projects do; no goal changes |
| `goal@the-owner-decides` | constrains, respect | respected: the same thread; an exclusion reaches the owner under "Decided" |
| `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | conflicts, check-reversal | answered: the rule gains its bound, its list keeps every member, and with no root head no member's guard falls outside a stated operating condition; whether an edit during `cargo x mutate` is intended use waits for a head of `mutate` |
| `design@git@lease-file-owner` | constrains, respect | respected: no root head is written, so the lease needs no exception |
| `design@history@reword-refuses-no-range-another-ref-points-into` | constrains, respect | respected: a future head of `history` keeps another ref pointing into the range inside its operating conditions, since the head shows it is intended use |
| `design@mutate@restore-by-comparison` | constrains, respect | respected: its comparison is a one-site guard the floor keeps |
| `design@worktree-pool@slot-lease` | constrains, respect | respected: no root head is written |
| `design@worktree-pool@no-timeout-frees-a-lease` | constrains, respect | respected: no root head is written |
| `design@agent-skills@a-head-is-owed-by-an-entry-test` | constrains, respect | respected: each operating conditions head is written only where an entry test admits it, and no new agent-skills head is written |
| `design@agent-skills@shipped-text-cites-no-entry` | constrains, respect | respected: the fragment cites no entry |
| `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` | touches, respect | respected: no root head excludes agents working in one tree |
| `goal@every-target-project-can-adopt-it` | constrains, respect | respected: the fragment holds nothing particular to this repository |
| `goal@records-reach-their-reader` | constrains, respect | respected: a triage outcome and a guard left out cite the operating conditions head |
| `goal@the-owner-s-word-is-verified` | constrains, respect | respected: the threads held for the search closed after it, and the owner's Q1 answer was checked against the record at L513, and its classification checked again at the reviews of this spec, which kept it |
| `principle@ask-by-reliance` | constrains, respect | answered by `thread@operating-conditions@guarantee-reading`: an operating condition of a shipped tool is an ask of its second source |
| `principle@no-system-a-target-project-uses-is-excluded` | constrains, respect | respected: a limb of the admission test, `argument@operating-conditions@arg-45` |
| `principle@reviews-judge-by-the-writer-s-criteria` | conflicts, check-reversal | answered at L483: the reviewer reads the operating conditions heads, `argument@operating-conditions@arg-41` |
| `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently` | touches, respect | respected: a leftover owned file is a static state that one refusal covers, so the added sentence leaves that refusal owed |
| `design@model@design-principles` | constrains, respect | respected: the principle sits in `register@principle`, cited with no anchor, with its `**Constrains:**` list |
| `design@agent-skills@expectation-set-bounds-scope` | constrains, respect | respected: the design skill hosts the new fragment because it applies it in the conditions thread, which the expectations' reason for keeping them out of the design skill, checking the owner against a list, does not reach |
| `design@agent-skills@principle-standard` | constrains, respect | respected: the principle argues its rule, and the plan then write shape stays an example |
| `rejected@agent-skills@directive-restated-everywhere` | constrains, respect | respected: one fragment copied by the build, no restatement |
| `principle@workflow-designed-within-expectations` | constrains, respect | respected: the two bounds stay apart, and its sentence on asks speaks of an expectation, which an operating condition is not |
| `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list` | worsens, respect | answered: a fork only where nothing ranks repairing against excluding, `argument@operating-conditions@arg-43` |
| `design@agent-skills@no-two-installed-instructions-contradict` | constrains, respect | respected: the triage's rows are disjoint, and their outcomes are the review skill's three, a repair, an issue or nothing, an added exclusion being a repair of the record |
| `design@agent-skills@no-security-axis` | constrains, respect | repaired at this review: an exclusion of a situation an actor reaches through an input the code accepts is argued against this head in the operating conditions head |
| `design@create@init-asks-no-confirmation` | constrains, respect | respected: its guard is one check at the site that creates the file, kept by the floor |
| `goal@agents-work-without-drift` | constrains, respect | respected: a guard leaves only by the reversal of its head |
| `design@check@fixes-after-a-full-check` | constrains, respect | respected: the principle's example agrees with it, a built instance |
| `design@check@fix-exit-code-after-a-write` | constrains, respect | respected: a clause of the floor, `argument@operating-conditions@arg-44` |
| `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` | constrains, respect | respected: each of its two refusals, of a tree that is not clean and of an untracked entry at a destination, is one check at the site that performs the operation, kept by the floor |
| `design@agent-skills@default-code-shape` | constrains, respect | respected: the plan then write shape is cited as an instance of it |
| `design@agent-skills@instruction-record-is-minimal` | constrains, respect | respected: no new agent-skills head; the triage's reason is a `%%` comment at its one site |
| `design@agent-skills@admission-rules-home` | constrains, respect | respected: the agent-text axis judges the added statements by the admission standard, a claim of step 3 |
| `issue@agent-skills@no-head-argues-where-the-rule-against-unneeded-structure-applies` | touches, respect | respected: the conditions thread and the triage are argued as needed, `argument@operating-conditions@arg-49`; the issue's question stays its own |
| `issue@agent-skills@whether-a-step-a-recorded-decision-adds-is-an-instruction-about-how-an-agent-behaves` | touches, respect | respected: the work carries the real-use evidence either reading asks |
| `design@agent-skills@development-skill` | constrains, respect | respected: the triage is generic, and this repository's operating conditions stay in its own heads |
| `design@agent-skills@adversarial-scoping` | constrains, respect | respected: the brief names the operating conditions heads and limits no mutation |
| `design@agent-skills@review-cadence` | constrains, respect | respected: the triage sits in the development skill, loaded at each checkpoint |
| `design@agent-skills@code-axes-rows-home` | constrains, respect | respected: the triage sits beside the adversarial row |
| `design@agent-skills@root-cause-repair` | constrains, respect | respected: each addition is argued by the real-use evidence, and none states a moment another text states |
| `design@agent-skills@instruction-count-reported-to-the-owner` | constrains, respect | respected: a claim of step 3 |
| `goal@agents-get-a-complete-workflow` | constrains, respect | respected: each host delivers what its act applies |
| `goal@only-needed-instructions` | constrains, respect | respected: the conditions thread opens only for code that touches state another actor can change |
| `principle@installed-text-works-with-what-an-installing-project-holds` | constrains, respect | respected: with no operating conditions head, every situation stays in scope and the triage's excluded row never applies |
| `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2` | depends-on, rule-before-work | answered: no head the work writes rests on its question, `argument@operating-conditions@arg-47` |
| `design@knowledge-architect@versioning-policy` | constrains, respect | respected: the entry is a patch, step 4 |
| `design@knowledge-architect@skill-change-is-a-patch` | constrains, respect | respected: the same |
| `design@agent-skills@statement-names-an-act` | constrains, respect | respected: each statement of the fragment names an act of the design or the development skill, judged by the agent-text axis |
| `rejected@agent-skills@separate-expectation-sets-file` | constrains, respect | respected: a fragment copied into its hosts, no file read by a pointer |
| `design@agent-skills@shared-text-fragment` | constrains, respect | repaired at this review: the triage table and the review half of the centralise rule are in the development skill alone; the development skill applies the fragment's design half when the session writes code, and the head's list gains the fragment |
| `design@agent-skills@host-lists-are-the-session-s` | constrains, respect | respected: the host list is reported under "Decided" |
| the issue on the bundling of `design@agent-skills@shared-text-fragment`, closed by the commit "[agent-skills] The head on a shared text fragment states the rule alone: its list of fragments leaves, and each fragment's own argument goes to the head of that fragment" | touches, respect | respected: the head's list is brought true and gains the new fragment, and its bundling stays deferred on the owner's word |
| `goal@generic-tools-and-procedures-are-shipped` | constrains, respect | respected: the generic part ships, this repository's part stays in its heads |
| `design@agent-skills@structure-the-flow` | constrains, respect | respected: the thread opens a question and fixes no answer |
| `goal@adoption-is-easy` | constrains, respect | respected: no adoption step |

### The condition meets every term of the second source, and the sentence on asks speaks of expectations `##arg-61`

Design-conformance and decision-record reviews of this spec, relayed by the session. The second
source of `principle@ask-by-reliance` reads "a property of a target project that an instruction of
the installed text, or a tool of knowledge-architect, needs, where knowledge-architect ships no
other mode that serves its absence: in a project that lacks it, the instruction fails or the tool
gives a wrong result", which an operating condition of a shipped tool meets in every term. The
sentence of `principle@workflow-designed-within-expectations` on asks speaks of an expectation, and
the spec keeps operating conditions apart from expectations, so it does not reach them.
`design@agent-skills@asks-stated-in-installed-text` has the setup skill list each ask, so the reading
of `goal@serves-one-kind-of-project` that an operating condition bounds the guarantee unlisted loses:
a project that follows every ask would lose the guarantee without being told at adoption. The
reading the owner confirmed at L517 stands.

### The admission test's mixed cases are each ranked by the record, so its fork reaches no case `##arg-62`

Session, at the review of this spec, on finding 4 of the self-consistency review. Where only one
limb of the admission test holds, the record ranks the outcome: a situation inside the intended use
is never excluded, since excluding it would leave the intended use failing against
`goal@agents-work-without-drift`, so its multi-site repair is a `design` issue by the centralise
rule; a situation outside the intended use whose cover fits one site is a guard of one check at one
site, which the floor keeps, so it is repaired. The approved fork stood "only where nothing ranks
the two", so it reaches no case, per
`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`.

### An operating condition is how an agent uses a shipped tool, which the agents can follow, where an expectation is how the owner acts `##arg-63`

The owner, after the review of this spec, in a message that no committed transcript holds, recorded
by the commit "[plans] The owner's argument on what makes an operating condition an ask"; bears on
`thread@operating-conditions@guarantee-reading`. The owner argued that what makes an operating
condition an ask is that, unlike the expectation set, which concerns how the owner uses the agents,
it concerns how an agent uses the tools knowledge-architect ships in a target project: the agents
doing the work can follow it, while they cannot affect how the owner chooses to act. The session
took it as the ground that sets an operating condition apart from an expectation, and drew its
consequence: the agents that follow a condition must learn it from the installed text that has them
run the tool, which the design writing the first operating conditions head of a shipped tool
decides.

