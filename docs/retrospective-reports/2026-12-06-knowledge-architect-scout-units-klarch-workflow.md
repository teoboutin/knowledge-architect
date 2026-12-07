# 2026-12-06-knowledge-architect-scout-units-klarch-workflow

- **Received file**: 2026-12-06-knowledge-architect-scout-units-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from source: main at `v0.11.0-390-g65a3caa8` when the work began, branch `scout-units-in-rust-terms`, tree clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@losing-alternatives-filter` (seed): conflicts, check-reversal.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `rejected@agent-skills@two-readings-left-to-judgement`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `rejected@agent-skills@every-losing-thread-recorded`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `goal@the-workflow-improves-through-real-use`: constrains, respect.
  - `design@agent-skills@term-defined-at-first-load`: constrains, respect.
  - `rejected@agent-skills@primer-glossary`: constrains, respect.
  - `rejected@agent-skills@terms-used-by-two-installed-texts`: constrains, respect.
  - `design@agent-skills@component-crate-mapping`: constrains, respect.
  - `goal@only-needed-instructions`: constrains, respect.
  - `design@worktree-pool@take-output` (seed): conflicts, check-reversal.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@worktree-pool@build-jobs-bound`: constrains, respect.
  - `design@agent-skills@a-scratch-directory-per-subagent`: constrains, respect.
  - `design@agent-skills@dispatch-shape`: constrains, respect.
  - `design@knowledge-architect@this-repository-s-consumer-interface`: constrains, respect.
  - `design@knowledge-architect@printed-output-internal-unless-named` (seed): constrains, respect.
  - `issue@knowledge-architect@command-output-is-not-declared-a-contract`: touches, respect.
  - `principle@printed-paths-with-slashes`: constrains, respect.
  - `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: conflicts, check-reversal.
  - `design@worktree-pool@no-timeout-frees-a-lease`: constrains, respect.
  - `design@worktree-pool@take-resets-slot` (seed): constrains, respect.
  - `design@worktree-pool@slot-pruning`: constrains, respect.
  - `design@agent-skills@branch-work-takes-no-slot`: constrains, respect.
  - `design@agent-skills@pool-deletions-are-the-owner-s` (seed): constrains, respect.
  - `design@knowledge-architect@one-program-for-the-tools`: constrains, respect.
  - `rejected@knowledge-architect@one-program-per-tool`: constrains, respect.
  - `design@knowledge-architect@api-facade`: constrains, respect.
  - `goal@the-owner-decides`: constrains, respect.
  - `principle@exit-code-ladder` (seed): constrains, respect.
  - `principle@a-refusal-by-arguments-writes-nothing`: constrains, respect.
  - `principle@an-operation-in-git-s-terms-is-the-library-s`: constrains, respect.

## observed-use-as-test-3-evidence: whether a refutation by observed real use passes test 3 of a rejected design

Members: 2026-12-06-knowledge-architect-scout-units-klarch-workflow W1.

- **a. What it says.** The session reversed the code-split scout's units. The rival it gave up,
  "module and Component", undefined, had been refuted by two recorded dispatches of real use. The
  decision-record and design-conformance reviewers read those dispatches as test 3 of
  `skill@knowledge-architect-decision-recording@losing-alternatives`, "it was refuted by **evidence
  that cost work to obtain**: a measurement, a prototype, a survey of other projects", and asked
  for a `rejected` entry. The session read the next paragraph as deciding, "What decides an entry
  is whether the refutation can be derived again inside that round. Reasoning derives again for
  free", and wrote none. Each side cited the same section. The file adds that the list names built
  evidence and is silent on observed use. It proposes no fix.
- **b. Whether it still applies.** At v0.11.0-390-g65a3caa8 and at v0.11.0-412-g5c7aed39 the
  section reads the same, in the installed copy
  `path@agent-config@skills/knowledge-architect-decision-recording/SKILL.md`, test 3
  at its line 622 and the derivation sentences at its lines 625 to 628 in both trees; `git diff
  65a3caa8 origin/main` on the file prints nothing. The session's reading is in
  the message of fd460e3c, "No rejected entry: test 3 of
  `skill@knowledge-architect-decision-recording@losing-alternatives` admits a refutation that
  reasoning cannot derive again, and reasoning derives this one". The two readings are confirmed by
  reading: where a refutation both rests on evidence that cost work and can be derived again by a
  reader of the head, test 3's own words admit it and the derivation sentence excludes it. The
  list's omission of observed use is the smaller half: the list is given as examples, and an
  observed failure of a dispatch is a measurement of the agent's behaviour.
- **c. Whether it is already recorded.** In part. The verdict
  `design@agent-skills@losing-alternatives-filter`, conflicts, check-reversal: the head lists the
  tests and argues from derivation alone, "an alternative refuted by reasoning is derived again in
  the one round its proposal costs, and one refuted by evidence is not", and states nothing of a
  refutation that is both. The open entry
  `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`
  records the same derivation sentence read two ways, "can be read to bind every test or test 3
  alone", over test 1; its close condition is "A discussion under
  `skill@knowledge-architect-design` that states which tests the derivation limits, in the skill
  and in `design@agent-skills@losing-alternatives-filter`". This finding is the same question asked
  of test 3's own letter. The verdicts
  `design@agent-skills@no-two-installed-instructions-contradict` and
  `design@agent-skills@confirmed-finding-never-left-to-judgement`, respect: an instruction a reading
  confirms is read two ways is repaired, so "no change" is out.
  `rejected@agent-skills@two-readings-left-to-judgement` and
  `rejected@agent-skills@every-losing-thread-recorded`, respect: the repair must not leave the
  question to judgement, nor widen test 3 toward recording every losing thread.
- **d. Its kind.** A defect of the text: unclear, two readings confirmed by reading.
- **e. Its scope.** The installed text, in `path@agent-skills@content/`; the fix changes what
  `design@agent-skills@losing-alternatives-filter` admits, so it goes through
  `skill@knowledge-architect-decision-recording@reversal-check`.
- **f. A better fix.** The rivals: test 3 reworded to name the derivation as its test, with
  observed use among its examples, which narrows test 3 to its argument; or the derivation sentence
  dropped, which widens test 3 to every refutation by evidence. Which one fits is the question the
  open entry already sends to a design discussion over every test; settling test 3 alone here would
  answer half of it apart from the other half, and the narrowing rival proposed in that entry for
  test 1 is the same shape. The fact that decides: the entry's close condition names this question,
  so one discussion answers both.
- **g. Its route.** An issue only: a further instance of the open entry.
- **h. The proposal.** Add the instance to the open entry, in the intake's branch; the session
  holds the outcome.

Default: open an issue, a further instance of `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`.
Outcome: decided by the session: open an issue, a further instance of `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`. Ground: the two readings are confirmed by reading, so `design@agent-skills@confirmed-finding-never-left-to-judgement` owes a repair; the repair changes `design@agent-skills@losing-alternatives-filter` and is the question that entry's close condition sends to one design discussion.

## crate-two-meanings: "crate" in two senses across the installed text

Members: 2026-12-06-knowledge-architect-scout-units-klarch-workflow W2.

- **a. What it says.** Asked for exact Rust terms for the code-split scout's units, the session had
  to choose between "crate" and "package", and claimed in its first commit that every installed
  text uses "crate" for the package; two reviewers refuted the claim. The file blames two texts:
  `skill@knowledge-architect-component-creation@component-crates`, "A Component that holds Rust
  code in its own files is one crate" (the package), and the development skill, "in a package with
  no library target, at the top of each binary's crate root" (Rust's compilation unit). It proposes
  no fix; the scout now defines the word.
- **b. Whether it still applies.** Yes. Both sentences read the same at v0.11.0-390-g65a3caa8 and
  at v0.11.0-412-g5c7aed39: in
  `path@agent-config@skills/knowledge-architect-component-creation/SKILL.md`, line 75
  in both trees; in
  `path@agent-config@skills/knowledge-architect-development/SKILL.md`, lines 199 to
  201 on main, the subsection "Internal code: its status line, and no shim", which opens "**Each
  crate states its status in one line**" and places the line "at the top of the library's crate
  root, src/lib.rs by default, or, in a package with no library target, at the top of each
  binary's crate root". The second sense is fixed in Rust's syntax too: the same skill writes
  `pub(crate)`, at its line 177. The primer uses both senses: its line 571 lists "a crate, a
  package, a library, a module others import" as distinct units, and its lines 744 and 745 say
  "an adopting project's crates are mapped to Components", the package. The scout units branch
  defined the word in the scout alone, in fd460e3c,
  `path@agent-skills@content/agents/code-split-scout.md`, "a crate, meaning the package one
  `Cargo.toml` declares". An instruction the word lets read two ways: in a package with a library
  and binaries, "Each crate states its status in one line" asks one line if a crate is the package,
  and a line per target if it is Rust's crate.
- **c. Whether it is already recorded.** No issue records it. The verdicts, all respect:
  `design@agent-skills@term-defined-at-first-load` places in `primer@coined-terms` "one sentence
  that separates the senses of each word the workflow uses in more than one", and counts such a word
  as a defect provable by reading, "which lets an instruction that uses it allow two acts";
  `rejected@agent-skills@primer-glossary` and
  `rejected@agent-skills@terms-used-by-two-installed-texts`
  rule out a definition of every term, which one sentence for one word of two senses does not bring
  back; `design@agent-skills@component-crate-mapping` keeps "one crate" naming the package;
  `design@agent-skills@no-two-installed-instructions-contradict` owes the repair;
  `goal@only-needed-instructions` admits a definition, which adds no instruction.
- **d. Its kind.** A defect of the text: unclear, a word of two senses, provable by reading. The
  session's false claim is a lapse of `primer@verify-before-relying`, already in the file's caught
  slips.
- **e. Its scope.** The installed text: the primer's source, `path@agent-skills@content/PRIMER.md`.
  No head is reversed: "crate" is a new member of the rule of
  `design@agent-skills@term-defined-at-first-load`, which its words admit and its argument covers,
  so it is recorded directly, per `primer@design-heads`.
- **f. A better fix.** The nearest rival: reword the development skill so that "crate" holds the
  package sense alone, "the library target's root file" for "the library's crate root". The fact
  that decides: `pub(crate)` is Rust's syntax and cannot be reworded, and the primer's own unit list
  names "a crate" beside "a package", so the second sense stays in the set, and the head places its
  separation in the primer. A second rival, no change, leaves an instruction read two ways, against
  `design@agent-skills@confirmed-finding-never-left-to-judgement`.
- **g. Its route.** A fix in the installed text: edited at its source, as
  `path@agent-skills@CLAUDE.md`, section "Editing an installed skill or agent", says.
- **h. The proposal.** One entry in `primer@coined-terms` separating the two senses, and a pointer
  to it beside the scout's definition; 0 instructions added, 0 removed. The exact edit is in the
  edits file of this subject.

Default: handle now: one entry for "crate" in the primer's section of terms, and a pointer beside the scout's definition.
Outcome: decided by the session: handle now, one entry for "crate" in the primer's section of terms, and a pointer beside the scout's definition. Ground: a word of two senses is a defect provable by reading, and `design@agent-skills@term-defined-at-first-load` makes `primer@coined-terms` the home of its separation; the rival rewording fails on `pub(crate)`.

## take-output-for-briefs: the briefs of a review built from the text output of a take by hand

Members: 2026-12-06-knowledge-architect-scout-units-klarch-workflow C1, 2026-12-06-knowledge-architect-scout-units-klarch-workflow S-hand-tasks.

- **a. What it says.** The session built seven reviewers' briefs from the text output of `cargo
  klarch worktree take` with a `sed` template whose placeholder `TARGET` also matched inside
  `CARGO_TARGET_DIR`, so every brief carried a corrupted export line, which every reviewer repaired
  by hand and reported. The text blamed is the invariant of
  `skill@knowledge-architect-review@review-invariants`, "The dispatcher copies each subagent's slot,
  target directory, scratch directory and job count into its brief", and the line the subagent
  runs, "export CARGO_TARGET_DIR=<target> CARGO_BUILD_JOBS=<jobs>". The values follow from the
  take's output with no judgement. The file proposes an output form of `take` with one block per
  agent, the `cd` and the export line ready to paste, named in that invariant. The standing answer
  on hand tasks lists this task and the clean of dirty slots; the second is analysed in
  dirty-slot-clean-command.
- **b. Whether it still applies.** Yes. The invariant reads the same at v0.11.0-390-g65a3caa8 and
  on main, line 161 of
  `path@agent-config@skills/knowledge-architect-review/SKILL.md` in both trees for
  the export line. The take's text form is unchanged: `taken_text` in
  `path@worktree-pool@src/take.rs` prints "take <id> at commit <commit>", then per agent "<agent>  slot
  <n>  <path>  target <dir>  scratch <dir>  jobs <n>", and `git diff 65a3caa8 origin/main` on
  the file touches only the refusal on an unignored build directory. The `--json` form already gives each value by key, `agent`,
  `slot`, `path`, `target`, `scratch`, `jobs`, per `design@worktree-pool@take-output`, which a
  script reads with no text substitution.
- **c. Whether it is already recorded.** Yes, as the task: the open entry
  `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge` says that a session "takes
  every reviewer's worktree and scratch directory with one `klarch worktree take` per review,
  copies each into its reviewer's brief", a task a tool does better, taken in by the owner, closed
  by a saved workflow that takes the take's output as its arguments, per
  `design@agent-skills@dispatch-shape`. The verdict `design@worktree-pool@take-output`, conflicts,
  check-reversal: a third output form widens the two forms that head fixes, and its rival argument
  stands on readers that parse the output whole.
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, touches, respect;
  `design@knowledge-architect@printed-output-internal-unless-named`, respect: a paste form the
  installed text names would join the consumer interface.
- **d. Its kind.** A missing tool: a task carried by hand with no judgement, which a recorded entry
  holds for the review before a merge alone; the corrupted copy is
  the session's own script defect, listed in the file's caught slips.
- **e. Its scope.** The tool `worktree-pool`, with its verb in `cli`. The review before a merge is
  not the only hand dispatch into slots: `skill@knowledge-architect-development@code-review-axes` has
  each adversarial reviewer's brief name "its own slot, from the one `cargo klarch worktree take` of
  the reviewers dispatched together", at the checkpoints of a unit of work, which the open entry's
  saved workflow does not run. So the copy of a take's values into briefs outlasts that workflow,
  and whether the owner takes in a tool for it is the question of
  `goal@tasks-a-tool-does-better-are-the-tool-s`, which the verdict on that goal lists as "take
  output": "A task is taken in by a decision of knowledge-architect's owner, never because the
  workflow asks it."
- **f. A better fix.** The rivals: the paste form the file proposes; and no change of `take`, its
  `--json` form read by a script. The paste form changes `design@worktree-pool@take-output` and the
  consumer interface, per `design@knowledge-architect@printed-output-internal-unless-named`, and
  needs a design under the check-reversal verdict on that head. The `--json` form already carries
  every value the brief copies, by key, so the corruption came from substituting into the text form;
  a brief built from the JSON form still substitutes values into a template, so the JSON form does
  not by itself retire the hand task. Nothing in the record ranks a tool against no tool until the
  owner says whether the task is taken in.
- **g. Its route.** For the review before a merge, an instance of the open entry; for the other
  hand dispatches, an issue of kind `design` in `worktree-pool` if the owner takes the task in,
  nothing otherwise.
- **h. The proposal.** Add the instance to the open entry in any case. Put to the owner whether the
  copy of a take's values into briefs, beyond the review before a merge, is a task taken in; the
  default is that it is not, and `take` keeps its two forms.

Default: open an issue, a further instance of `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge`, and `take` keeps its two output forms, the task beyond the review before a merge not taken in.
Outcome: for the owner (whether the owner takes in the copy of a take's values into briefs beyond the review before a merge, which `goal@tasks-a-tool-does-better-are-the-tool-s` reserves to the owner): open an issue, a further instance of `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge`, and `take` keeps its two output forms, the task beyond the review before a merge not taken in. The owner: "Agreed on the others."

## dirty-slot-clean-command: no command cleans a free slot whose tracked files differ from its head

Members: 2026-12-06-knowledge-architect-scout-units-klarch-workflow C3.

- **a. What it says.** A take skips a slot whose tracked files differ from its HEAD, with a warning
  naming it, and offers no repair. The owner asked the session to clean three such slots. The file
  says that `prune --unused-for <days>` would remove every free slot with its build, and that
  `release --force` ends leases only; the session saved each slot's diff and ran `git reset --hard
  HEAD` in each slot by hand. It proposes an owner-reserved subcommand that saves the slot's diff to
  its take directory and resets it, keeping the build.
- **b. Whether it still applies.** Yes, and wider than the file says. On main, `klarch worktree
  --help` lists five verbs, `take`, `release`, `list`, `prune` and `feature`, none of which resets a
  slot. The file's account of `prune` is wrong: `design@worktree-pool@slot-pruning` says "It skips a
  free slot whose tracked files differ from its HEAD", at line 405 of
  `register@worktree-pool@design` at v0.11.0-390-g65a3caa8 and at its line 420 on main, the
  same words, and the test
  `prune_skips_a_slot_with_tracked_changes_a_mutation_record_or_an_unreached_commit` in
  `path@worktree-pool@src/prune.rs` holds it. So no verb of the pool reaches such a slot: every take
  skips it and makes or takes another, and its disk and its build stay until someone resets it by
  hand. That a take skips it is `design@worktree-pool@take-resets-slot`: "A tracked change is work
  no commit holds".
- **c. Whether it is already recorded.** No issue records it. The verdicts:
  `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, conflicts, check-reversal: a command
  "neither overwrites nor removes content the project wrote", and a slot's tracked change is not
  among the bytes it lets a tool reset, so a reset needs a design that keeps what stands, such as
  the diff the file proposes, and argues it under that principle;
  `design@worktree-pool@take-resets-slot`,
  `design@worktree-pool@slot-pruning`, `design@worktree-pool@no-timeout-frees-a-lease`,
  `design@agent-skills@branch-work-takes-no-slot`, respect;
  `design@agent-skills@pool-deletions-are-the-owner-s`,
  respect: a command that discards a slot's tracked changes is the owner's, named by no installed
  text as a session's step; `principle@exit-code-ladder`,
  `principle@a-refusal-by-arguments-writes-nothing` and
  `principle@an-operation-in-git-s-terms-is-the-library-s`, respect: they shape such a command;
  `design@knowledge-architect@one-program-for-the-tools`, `design@knowledge-architect@api-facade`
  and `rejected@knowledge-architect@one-program-per-tool`, respect: it is a verb of `klarch`;
  `goal@the-owner-decides`, respect. `goal@tasks-a-tool-does-better-are-the-tool-s`, constrains,
  with the question for the owner whether this hand task is taken in: "A task is taken in by a
  decision of knowledge-architect's owner, never because the workflow asks it."
- **d. Its kind.** A missing tool: a task done by hand, with no judgement in the reset and a
  judgement in what to keep.
- **e. Its scope.** The tool `worktree-pool`, with its verb in `cli`. The goal it would serve is
  `goal@tasks-a-tool-does-better-are-the-tool-s`, once the owner takes the task in. A design that
  keeps the diff in a take directory meets `design@worktree-pool@slot-pruning`: `prune` deletes take
  directories, so the saved diff would be deleted with them.
- **f. A better fix.** The rivals: the command the file proposes; the take itself offering the
  reset, which `design@worktree-pool@take-resets-slot` refuses, since a session runs the take; and
  no command, the owner resetting by hand as here. Nothing in the record ranks the first against the
  third until the owner says whether the task is taken in, and the shape of the first needs a design
  discussion under the principle that conflicts.
- **g. Its route.** An issue only, of kind `design`, in `worktree-pool`, if the task is taken in;
  nothing otherwise.
- **h. The proposal.** Put to the owner whether the clean of a dirty slot is a task taken in. The
  default is the issue entry drafted in the edits file of this subject; if the owner does not take
  it in, no change, the slot reset by hand on the owner's word as here.

Default: open an issue, a new entry of kind `design` in `worktree-pool` on a verb that cleans a free slot whose tracked files differ from its HEAD.
Outcome: for the owner (whether the owner takes the task in, which `goal@tasks-a-tool-does-better-are-the-tool-s` reserves to the owner): open an issue, a new entry of kind `design` in `worktree-pool` on a verb that cleans a free slot whose tracked files differ from its HEAD. The owner: "Agreed on the others."

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusions. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-search-miss-found: answers that report no entry the record search missed

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## transcript-false-harness-cut-notices: the transcript header names cuts that are not the harness's or not the session's

Members in this file: C4. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## skills-listed-again-in-worktrees: the harness lists every skill again, scoped to a worktree of the pool

Members in this file: W3. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow.

## worktree-take-repeated-warnings: `worktree take` prints each skipped slot's warning once per agent

Members in this file: C2. The cluster is analysed in the analysis of 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow.
