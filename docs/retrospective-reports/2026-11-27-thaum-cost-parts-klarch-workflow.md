# 2026-11-27-thaum-cost-parts-klarch-workflow

- **Received file**: 2026-11-27-thaum-cost-parts-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "**Version:** knowledge-architect checker pinned at `0.10.0`.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@spec-or-milestone-leaves-at-landing` (seed): constrains, respect.
  - `design@agent-skills@owner-word-holds-as-far-as-its-premise`: constrains, respect.
  - `goal@the-owner-decides`: constrains, respect.
  - `design@query@worklist-writes-and-verifies-the-reports`: conflicts, check-reversal.
  - `issue@check@a-quotation-beside-a-reference-is-not-checked-against-its-entry`: touches, none.
  - `design@knowledge-architect@printed-output-internal-unless-named` (seed): constrains, respect.
  - `design@knowledge-architect@cause-text-by-fragment-unless-absence`: constrains, respect.
  - `issue@query@a-quotation-cut-from-its-punctuation-is-refused-as-out-of-order` (pull-in): touches, respect.
  - `design@query@clusters-packed-under-a-word-bound` (seed): conflicts, check-reversal.
  - `design@query@worklist-bound-is-40000-words`: conflicts, check-reversal.
  - `design@agent-skills@search-reads-the-draft`: constrains, respect.
  - `issue@agent-skills@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound` (pull-in): touches, none.
  - `rejected@agent-skills@design-listing-cut-in-groups-of-sixty`: constrains, respect.
  - `rejected@agent-skills@subject-groups-bounded-at-sixty`: constrains, respect.
  - `issue@query@a-register-home-given-as-work-is-read-twice-and-shrinks-every-agent-s-bound` (pull-in): touches, respect.
  - `issue@query@worklist-reports-no-slice-audit-work-above-half-its-bound` (pull-in): touches, respect.
  - `design@mutate@one-file-per-run` (seed): conflicts, check-reversal.
  - `issue@mutate@a-mutation-of-several-files` (pull-in): touches, respect.
  - `issue@mutate@a-mutation-that-creates-a-file-cannot-be-applied` (pull-in): touches, respect.
  - `design@mutate@restore-by-comparison`: constrains, respect.
  - `issue@git@tools-run-git-past-the-wrapper`: touches, none.
  - `design@agent-skills@hand-mutation-ask`: constrains, respect.
  - `issue@agent-skills@the-upstream-set-omits-the-published-libraries`: touches, respect.
  - `goal@the-workflow-leads-to-better-code`: constrains, respect.
  - `design@check@phases-gate-the-report`: conflicts, check-reversal.
  - `design@check@fix-before-the-checks`: conflicts, check-reversal.
  - `rejected@check@per-document-phase-gate`: constrains, respect.
  - `issue@check@core-heads-bundle-decisions-with-many-citing-sites`: touches, respect.
  - `design@check@index-takes-no-dry-run`: constrains, respect.
  - `design@knowledge-architect@a-stopped-rebase-keeps-its-message` (seed): constrains, respect.
  - `design@knowledge-architect@model-crate`: constrains, respect.
  - `design@model@assembled-file-not-overwritten` (seed): constrains, respect.
  - `principle@generated-files-are-pure`: constrains, respect.

## criterion-judged-after-merge: a criterion planned to be judged after the merge

Members: 2026-11-27-thaum-cost-parts-klarch-workflow W2.

- **a. What it says.** In a project that uses the workflow, a milestone's acceptance criterion,
  written in an earlier session, said it is judged at the last slice "after its merge, on `main`",
  and two harvest messages and the session repeated it. The standing-state reviewer reported it
  critical: the milestone document leaves on that branch, so nothing on the main branch would ask
  for the measurement. The criterion was judged on the branch, did not fire, and became a tripwire.
  The file blames `skill@knowledge-architect-planning@acceptance-criteria`, "the step or the slice
  that judges it", and `skill@knowledge-architect-planning@plan-document-leaves`, and proposes a
  restatement beside that list item, with its pointer: a slice judges its criteria on its branch,
  since the plan document can leave before the merge (+0 instructions).
- **b. Whether it still applies.** At `v0.10.0`, the file's pin,
  `path@agent-skills@content/skills/planning/SKILL.md` lists, under "Acceptance criteria", "the step
  or the slice that judges it;", and in the same section: "**At each landing**, the messages of the
  commits that land it report on every criterion judged there", and "**When the document leaves**,
  the landing that deletes it reports on every criterion once more." Main holds the three sentences
  unchanged in that section. The text applies as it did.
- **c. Whether it is already recorded.** No entry records it. The verdict on
  `design@agent-skills@spec-or-milestone-leaves-at-landing` is `respect`: "is deleted, its whole
  directory, once its last harvest is complete, in a commit of its own after the review before the
  merge".
- **d. Its kind.** A lapse of the session that wrote the criterion. The section that the writer of a
  criterion reads already places every report in the commits that land the slice and in the landing
  that deletes the document, both on the branch, so a criterion judged "after its merge, on `main`"
  has no report the section admits. The instruction exists and is clear; the review before the
  merge, the standing-state axis, caught it, which is that procedure working. One instance shows no
  recurrence at one point of delivery, which the lapse rule of
  `skill@knowledge-architect-retrospective-intake@admission-rules` asks before a fix moves where an
  instruction is delivered.
- **e. Its scope.** The installed planning skill, owned by `agent-skills`; no goal is strained.
- **f. A better fix.** The proposal restates, inside the same section, what its last two bullets
  say: a duplicate inside one text, which the need test fails while its twin stays. Its nearest
  rival is no change, with the standing-state reviewer as the backstop it was here; the deciding
  fact is that the section already delivers the act at the moment the criterion is written.
- **g. Its route.** Nothing.
- **h. The proposal.** No change, a lapse.

Default: no change, a lapse.
Outcome: decided by the session: no change, a lapse. Ground: `skill@knowledge-architect-planning@acceptance-criteria` already places each criterion's report in the commits that land the slice and in the landing that deletes the document, and the proposed sentence would duplicate that inside one section, which the need test of `skill@knowledge-architect-retrospective-intake@admission-rules` fails.

## gap-after-audit-no-route: a gap met after the design audit

Members: 2026-11-27-thaum-cost-parts-klarch-workflow W3.

- **a. What it says.** In a project that uses the workflow, at step 1 of a slice, after the design
  audit's commit and the owner's rulings, the agent recording a reading found that the external
  specification's text defeats the premise of a thread the owner had approved. The session applied
  the text at once, citing `primer@owner-word-premise`, had the thread and two claims rewritten,
  kept an independent step running, and offered a full design session, which the owner did not
  answer. The thread was an approval of the session's default, "no ground: the session's decision"
  by `primer@design-heads`, and the file calls the route defensible, but says that neither
  `skill@knowledge-architect-planning@working-a-slice` point 2, whose sort is written for the audit
  ("A gap that defeats a reason, a premise or a criterion a thread closed `approved` or `argued`
  rests on needs the full session."), nor the primer says which applies once the audit is past. It
  proposes that point 2's "Sort each gap" cover a gap found at any later point of the slice (+1
  instruction; rival: leave it to judgement).
- **b. Whether it still applies.** At `v0.10.0`, the file's pin, and on main,
  `path@agent-skills@content/skills/planning/SKILL.md` holds the quoted sentence under point 2, "The
  design audit", and the sorts open "Sort each gap:" after the audit's dispatches; no sentence of
  point 3 or later sorts a gap. `primer@owner-word-premise` holds on main: "An answer of the owner
  on a reading or a fact gives way to its source. [...] the source applies at once: the work and the
  records follow it, and the owner is told at the top of the turn". Main adds one text the file's
  version did not hold: the section "A decision met during work" of
  `skill@knowledge-architect-design`, written by 46c1fb9d after `v0.10.0`, opens "**Inside work a
  plan document plans**, it lands in that work, as
  `skill@knowledge-architect-planning@working-a-slice` says", and the section it points to sorts a
  gap only at the design audit. The defect applies on main more sharply than at the file's version.
- **c. Whether it is already recorded.** No entry records it. The verdicts are `respect` on
  `design@agent-skills@owner-word-holds-as-far-as-its-premise`, "the part of the work that rests on
  it waits, the rest going on", and on `goal@the-owner-decides`.
- **d. Its kind.** A defect of the text, unclear, provable by reading. On main, the design skill
  sends a decision met inside planned work to the planning skill's section on working a slice, and
  that section sorts a gap only at point 2, the audit, under which a gap that defeats a premise of
  an `approved` thread is load-bearing: it stops the slice for a full design session. A session that
  meets the same gap at step 1 has two readings: the audit's sort applies, as the pointer suggests,
  or no sort applies and the session judges, as the reported session did with the primer's rules,
  applying the source at once and rewriting the thread with the work going on. The two readings
  change what the owner sees, as the file says. The primer's section on what is met outside the task
  does not settle it: a gap in the slice's own decided design is the task, not met outside it. At
  the file's version the case was judgement where no instruction covered it, per
  `skill@knowledge-architect-retrospective-intake@report-format`; the pointer added since makes it
  an instruction whose words allow two acts. One instance; a defect provable by reading needs no
  other evidence, per `skill@knowledge-architect-retrospective-intake@admission-rules`.
- **e. Its scope.** The installed planning and design skills, owned by `agent-skills`; it bears on
  `goal@the-owner-decides`, since one reading puts a full design session to the owner and the other
  does not. A fix changes what agents are told, so it is a decision, read against the record before
  it is written.
- **f. A better fix.** The file's fix, point 2's sorts covering a gap found at any later point of
  the slice, delivers the rule where the design skill's pointer already sends the session, and adds
  one instruction. Its nearest rival narrows the design skill's pointer instead, so that a decision
  met after the audit takes the primer's routing, `primer@question-authority` and
  `primer@owner-word-premise`, with no sort; it keeps the reported session's route and leaves an
  approved thread's defeated premise without the full session the audit would give it. What decides
  between them is whether a premise defeated after the audit owes the same full session as one
  defeated at it, which `design@agent-skills@design-audit-checks-fit` and the head behind the
  pointer, `design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path`, bear on, and
  which a record search on the fix reads; the intake did not run that search. A third rival, no
  change, leaves the two readings.
- **g. Its route.** A decision: `skill@knowledge-architect-design`, then
  `skill@knowledge-architect-agent-configuration` for the installed text's source; an issue now.
- **h. The proposal.** Open a `design` issue in `agent-skills`, as the edit file says.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: on main the section "A decision met during work" of `skill@knowledge-architect-design` sends a decision met inside planned work to `skill@knowledge-architect-planning@working-a-slice`, whose sorts are stated for the audit alone, so the text allows two acts, and each fix changes what agents are told and needs the record check and a design discussion, per `skill@knowledge-architect-retrospective-intake@what-to-establish` item g.

## quotation-check-punctuation: quotations cut beside punctuation refused, and repaired by script

Members: 2026-11-27-thaum-cost-parts-klarch-workflow C1, 2026-11-27-thaum-cost-parts-klarch-workflow
S-mechanical, 2026-12-01-thaum-invariant-checks-klarch-workflow C1,
2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow C3.

- **a. What it says.** Three sessions report that `cargo klarch worklist --check` refuses a
  searcher's quotation cut beside punctuation or an emphasis mark, often with the message "each of
  its words is in the text, but not in this order", and that searchers repair their reports with
  scripts of their own. In one project, every one of 18 searchers' first check failed on quotations,
  5 to 103 findings each, over all runs 171 messages naming a word and its punctuated form, 164 "not
  in this order" and 28 on a quote too short; one checked "not in this order" case stopped at "one
  library" where the text reads "one library, as". The second file adds three shapes refused as "not
  in this order" though copied verbatim, which its writer did not reproduce: a run ending in a
  superscript, a run with a code span followed by a comma, and a run right after a rule block
  quotation that ends in an elision, the last marked by its agent as an assumption. The proposals:
  compare the edge tokens with their attached punctuation and emphasis marks stripped, and name the
  punctuation rather than the order; print the nearest verbatim run of the entry. The third file
  says the defect is recorded as an issue of the query Component.
- **c. Whether it is already recorded.** It is:
  `issue@query@a-quotation-cut-from-its-punctuation-is-refused-as-out-of-order` holds the refusal,
  its message, the recurrence of scripts over twelve sessions and more, and the three shapes of a
  fix, the printed run among them; the search's verdict is `respect`. Accepting a quotation that
  differs by its edge punctuation changes `design@query@worklist-writes-and-verifies-the-reports`,
  "a quotation it does not find as a run of whole words of the entry's own text", on which the
  verdict is `check-reversal`, and the entry sends that shape to `skill@knowledge-architect-design`.
  None of the three sessions is among the entry's instances: its instances of 2026-12-05 are the
  searches on the history commands and on how a split keeps visibility, and none is from the other
  project. The superscript, the code span with a comma and the elision are shapes the entry does not
  name; the emphasis mark, named "its word `Where` is part of the word `**Where`", is the case the
  entry says is named right.
- **h. The proposal.** Add the three sessions to the entry as instances, with the three new shapes
  marked as not reproduced, as the edit file says.

Default: open an issue.
Outcome: decided by the session: open an issue, the instances added to `issue@query@a-quotation-cut-from-its-punctuation-is-refused-as-out-of-order`. Ground: the entry records the refusal and the scripts and names the shapes of its fix, and the three sessions are new instances of its recurrence, which a discussion under `skill@knowledge-architect-design` weighs, as its closing condition says.

## worklist-bound-counts-work: the worklist's bound counts the work against every agent

Members: 2026-11-27-thaum-cost-parts-klarch-workflow C2,
2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow C1,
2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow W1.

- **a. What it says.** In a project that uses the workflow, a slice's design audit gave the search
  two plan documents of 36102 words as its work, which left each agent 3898 of the 40000-word bound;
  the default gave 66 agents, and the session raised the bound to 75000 for 18, with no text telling
  how to choose it. In this repository, the session of the release of 0.11.0 passed, beside a draft
  commit message, a design home document, a `rejected` home and a skill's source as the work: 27205
  words, 62 cluster agents where the owner reports about 35 as usual. Its W1 blames two names of the
  work: the design skill's "with the draft as its work" and the record searcher's description,
  "`work`, the files of the work", which the session read as the files the change would touch.
  Proposals: bound the entries alone, the work's words added to each agent's bound; print the bound
  that would give a stated number of agents; name the work one way.
- **b. Whether it still applies.** On main, `path@agent-skills@content/skills/design/SKILL.md` says
  twice "with the draft as its work", and the description of
  `path@agent-skills@content/agents/record-searcher.md` says "`work`, the files of the work"; at
  `v0.10.0-540-gf8c0066b`, the release's version, both held the same words. The bound counts the
  work against every agent on main, per `design@query@clusters-packed-under-a-word-bound`: "The
  bound left is the bound less the words of the work." It still applies.
- **c. Whether it is already recorded.** The release's C1 and W1 are recorded:
  `issue@query@a-register-home-given-as-work-is-read-twice-and-shrinks-every-agent-s-bound` takes
  that occasion, the 27205 words and the 62 agents, as its source, names the searcher's "the files
  of the work" with no exclusion, and leaves to the work that closes it "whether the record
  searcher's description or the dispatching skills state the rule as well"; the verdict is
  `respect`. The other project's C2 is the work of a slice's audit, the subject of
  `issue@agent-skills@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound`, which asks
  whether the work stays at or under 20000 words under
  `design@agent-skills@milestone-split-by-lifetime` and
  `design@agent-skills@slice-built-design-leaves-the-milestone`; `git grep` finds the second in
  neither `v0.10.0`, that file's pin, nor `v0.11.0`, so the instance neither closes nor reopens the
  question, as the verdict on it says;
  `issue@query@worklist-reports-no-slice-audit-work-above-half-its-bound`, verdict `touches` with
  the action `respect`, holds the notice that would have named its 36102 words at the audit. Its
  first proposal, the entries bounded alone, is argued against by
  `design@query@clusters-packed-under-a-word-bound` and
  `design@query@worklist-bound-is-40000-words`, whose verdicts are `check-reversal`: every agent
  reads the work whole, and the bound "keeps a searcher's peak below that point" of 250,000 tokens,
  which a full bound of entries with the work added on top would raise. Its second, a bound computed
  for a target agent count, chooses a larger bound per agent by another route, against the same
  head.
- **h. The proposal.** No change: the release's two findings are recorded in the query issue, whose
  closing condition takes the naming of the work; the other project's is the case the milestone
  split answers, the question issue watches and the query issue's notice would report, and its first
  two proposals lose to the recorded reason of the bound.

Default: no change, already recorded.
Outcome: decided by the session: no change, already recorded. Ground: `issue@query@a-register-home-given-as-work-is-read-twice-and-shrinks-every-agent-s-bound` records the release's C1 and W1, `issue@agent-skills@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound` watches a slice audit's work size, and the entries-alone bound loses to the searcher's peak that `design@query@worklist-bound-is-40000-words` keeps.

## mutate-run-gaps: gaps of `cargo x mutate run` met by reviewers and sessions

Members: 2026-11-27-thaum-cost-parts-klarch-workflow C3,
2026-12-01-ventus-protocol-slice-1-klarch-workflow S-rule-too-strict,
2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow C3,
2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow C4,
2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow C2.

- **a. What it says.** Four sessions, in this repository and two projects that use the workflow, met
  limits of the hand mutation's run. `--file` is required even with `--patch`, so a patch over
  another file or several still names one (thaum C3, proposing `--file` optional with `--patch`). A
  mutation spanning two files cannot be run: a manifest feature and a call (a project's
  S-rule-too-strict, recorded as not shown instead), and a workflow with a test's expected text, or
  a mutation creating a file (dev-profile-and-ci C3). A mutation that only appends lines is reported
  with no first changed line (C4). The two of this repository say both are recorded in the mutation
  library's issues. And a mutation of a `Cargo.toml` that adds a dependency leaves `Cargo.lock`
  rewritten by the probe's build, since the restore writes back only the mutated file; the session
  restored the lock file by hand, and the file proposes snapshotting `Cargo.lock` with the target,
  restoring both and reporting it (ventus-backend C2).
- **b. Whether it still applies.** On main, `path@mutate@src/lib.rs` declares `pub file: String`,
  required, beside the group that makes one of `--replace` and `--patch` required, so `--file` is
  owed with `--patch`. `unwind` in `path@mutate@src/run.rs` compares and writes back the one target,
  and no line of the crate's source names `Cargo.lock`, by `grep -n -i lock` over
  `path@mutate@src/run.rs`. Each gap still applies.
- **c. Whether it is already recorded.** The several-file gap is
  `issue@mutate@a-mutation-of-several-files`, whose instance is the dev-profile-and-ci branch's
  workflow and expected text; the verdict is `respect`, and `design@mutate@one-file-per-run`, whose
  rewrite that issue's closing names, takes `check-reversal`, which the issue's closing already
  carries. `--file` optional with `--patch` is one shape of that closing, since a patch naming
  several files is its subject. The file created and the append with no first line are
  `issue@mutate@a-mutation-that-creates-a-file-cannot-be-applied`, verdict `respect`. The two other
  projects' instances are in neither entry. The `Cargo.lock` left rewritten is recorded nowhere:
  `issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run` is another side
  effect of a run, on the build directory, not on a tracked file.
- **d. Its kind.** Defects of the mutation library's command, the `Cargo.lock` case a defect that
  leaves the tree dirty after a run whose restore reports success, by the file's account.
- **e. Its scope.** The `mutate` Component, a published library the projects pin; it serves
  `goal@the-workflow-leads-to-better-code`, and `design@agent-skills@hand-mutation-ask` sends every
  hand mutation through this command, so a gap is repaired in the command, not by a hand mode.
- **f. A better fix.** For `Cargo.lock`, the file's shape, a snapshot restored by comparison, keeps
  within `design@mutate@restore-by-comparison`, "The restore can never remove content the run did
  not itself put there", provided the lock file is compared with what the run left before it is
  written back. Its nearest rival, the command run with cargo's `--locked`, makes the build that
  adds a dependency fail, and a failed command reads as caught, as
  `issue@mutate@an-environment-failure-reads-as-caught` records of an environment failure; the
  deciding fact is that the verdict would then be false. That design is the issue's work.
- **g. Its route.** An issue: the instances added to the two entries, and a new `defect` entry for
  `Cargo.lock`, each worked under `skill@klarch-development` on a branch of its own.
- **h. The proposal.** Add thaum C3 and the project's two-file mutation to
  `issue@mutate@a-mutation-of-several-files`, and open a `defect` in `mutate` for the lock file left
  rewritten, as the edit file says.

Default: open an issue.
Outcome: decided by the session: open an issue, two instances added to `issue@mutate@a-mutation-of-several-files` and a new defect entry in `mutate`. Ground: the several-file and creating-file gaps are recorded, the two projects' instances are new, and the lock file left rewritten is recorded nowhere and needs work under `skill@klarch-development`.

## index-regeneration-in-rebase: a generated index at a rebase stop cannot always be regenerated

Members: 2026-11-27-thaum-cost-parts-klarch-workflow C5,
2026-12-05-knowledge-architect-history-milestone-plan P1,
2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow C1.

- **a. What it says.** In a project that uses the workflow, a session rebased four side branches,
  and a generated index conflicted at several commits of two rebases; it regenerated it at each
  stop, then rebased again with `git rebase --exec` running `cargo klarch index`, `git add` and an
  amend, so every commit carried a current index, and checked each result with `git range-diff`. It
  proposes a shipped form usable as a rebase step or a merge driver, such as an amending `index`,
  named in one sentence of the primer (+1 instruction). In this repository, the history milestone's
  branch was rebased over a main that had renamed or split entries its commits cite; at the second
  stop `cargo klarch index` refused, "the model is incomplete: phase 3: 78 finding(s) ... Nothing
  was written.", so the procedure of point 3 of `instructions@git-workflow`, "resolved by
  regenerating it: `cargo klarch index`, then `git add` on the file", could not be followed. The
  session resolved the register index by hand and took the wrong side of its count line, 29 entries
  where 26 were listed; only `cargo klarch commits` found it, in eight commits. C1 proposes that
  `index` write each generated file whose inputs are complete once phases 1 and 2 pass (0
  instructions); P1 proposes, until then, a fallback in point 3 (+1 instruction).
- **b. Whether it still applies.** On main, the root `CLAUDE.md`, point 3 of
  `instructions@git-workflow`, holds the procedure as the file quotes it, unchanged since
  `v0.11.0-116-ge6f9e18b`. `design@check@phases-gate-the-report` holds on main: "A writer refuses
  over an incomplete model: `index`, `new-component` and a writing command of an extension [...] run
  the first three phases before touching anything and exit 2 naming the phase, since an index
  generated over such a model lists rows nobody asked for." Which phase-3 findings the 78 were is
  not established; the file names the references to entries main had renamed or split. It still
  applies.
- **c. Whether it is already recorded.** No entry records the rebase stop. The search gives
  `check-reversal` on `design@check@phases-gate-the-report` and
  `design@check@fix-before-the-checks`, which C1's proposal reverses for `index`, and `respect` on
  `rejected@check@per-document-phase-gate`, whose reason, "the tree-level facts of phase 2 [...]
  have no per-file scope to trace", limits any gate scoped past phase 2, on
  `design@check@index-takes-no-dry-run`, `design@model@assembled-file-not-overwritten`,
  `principle@generated-files-are-pure` and
  `design@knowledge-architect@a-stopped-rebase-keeps-its-message`, which an amending form must keep.
  `issue@check@core-heads-bundle-decisions-with-many-citing-sites` names the writer's refusal as one
  of the decisions bundled in that head.
- **d. Its kind.** A defect of the checker's usability at a rebase, in this repository's procedure
  and in the other project's session alike: the procedure the root instructions give cannot run when
  the rebased commit's model is incomplete, and a hand resolution then took a wrong count. The thaum
  case is a task with no judgement carried by a script.
- **e. Its scope.** The checker, `check` and `model`, and point 3 of the root instructions, which
  restate `design@model@assembled-file-not-overwritten`. The fixes proposed reverse the writer's
  refusal of `design@check@phases-gate-the-report`, or add a printed form, so they go through
  `skill@knowledge-architect-design`.
- **f. A better fix.** The two proposals are rivals for one cluster: an `index` that writes what
  phase 2 completes, which makes the root procedure work as written and needs no new instruction,
  against an amending form for a rebase step, which removes the hand work at every stop but still
  refuses over the incomplete model the history branch met. The head's argument, rows nobody asked
  for, is the fact a discussion weighs against the first: a phase-3 finding such as an id defined
  twice can make a register index list two rows. P1's fallback adds an instruction for a case the
  per-commit gate already caught, as it did here, at the cost of one repair; no change on the
  project side.
- **g. Its route.** A decision, under `skill@knowledge-architect-design`, then
  `skill@klarch-development`; an issue now.
- **h. The proposal.** Open a `design` issue in `check` holding both instances, the two shapes and
  the head the first reverses, as the edit file says; P1 takes no change meanwhile.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: both proposed fixes change what `design@check@phases-gate-the-report` decides for a writer or add a printed form, so they need a design discussion, and the per-commit gate caught the hand resolution's error, so no fallback instruction is owed meanwhile.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tool-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## report-file-redirect-for-every-dispatch: the shell write of a report file reaches reviewers only

Members in this file: W1. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow.

## agent-returns-with-background-work: agents hand back while their background work runs

Members in this file: W5, S-unfinished. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## tripwire-horizon-counted-by-hand: a tripwire's horizon is counted by hand

Members in this file: C6. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C4. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## project-module-split-before-review-missed: a project's own skill addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## milestone-document-too-large: a milestone document read whole at every slice

Members in this file: W7, S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: O-net-count. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## light-verdict-demand-unanswered: a light verdict's demand is left unanswered until a review finds it

Members in this file: W6. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## code-repair-not-re-reviewed: a review repair that changes code is read by no code axis again

Members in this file: W4. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-changelog-checks-slice.
