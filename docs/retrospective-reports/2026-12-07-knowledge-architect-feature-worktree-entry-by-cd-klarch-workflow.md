# 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow

- **Received file**: 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "Version: the checker built from source. The session's tree held main at `v0.11.0-385-gb10326fb` when its work began, with no uncommitted change. The third branch, `feature-worktree-entered-by-cd`, started at main `15daeec4`.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@entry-test-3-counts-measured-behaviour` (seed): conflicts, check-reversal.
  - `design@agent-skills@primer-limit`: constrains, respect.
  - `design@agent-skills@verification-in-primer`: constrains, respect.
  - `design@agent-skills@one-home-for-head-rules`: constrains, respect.
  - `design@agent-skills@a-head-is-owed-by-an-entry-test`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `goal@design-with-agents-as-counterparts`: constrains, respect.
  - `goal@the-workflow-improves-through-real-use`: constrains, respect.

## documentation-reading-defeats-rival: a rival defeated by a tool's documentation and an unexplained run

Members: 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow W1, 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow S-tools.

- **a. What it says.** W1: the head on how a session enters its feature worktree chose the harness's
  `EnterWorktree`; its rival, a `cd`, lost on two facts, the tool's documentation saying it moves
  the write access and the project configuration with the session, and a `cd` that reverted at the
  next call in one run of three, recorded as unexplained. Measured later, the tool isolated the
  session and its subagents and gave no skill or agent of the branch, and the revert came from calls
  sent in the same message as the `cd`; the decision was reversed one day after it landed, on the
  owner's correction. The file blames test 3 of `primer@design-heads`, "an external tool's
  behaviour, read in its documentation or measured", and says the first bullet of
  `primer@verify-before-relying` covers the project's own code and not another tool's
  documentation. It proposes to add "an external tool's documentation, where its behaviour can be
  measured" to that bullet's leads, and one sentence, "A result whose cause is unknown defeats no
  rival: it is recorded as an open question until explained", +1 instruction. S-tools: the session
  measured the harness with headless `claude -p` probe sessions, which the file calls generic and
  not shipped; and `transcript --branch` now keeps a session whose `cwd` lies in the branch's
  feature worktree, shipped with the merge.
- **b. Whether it still applies.** The blamed text reads the same at v0.11.0-385-gb10326fb and on
  main, in `path@agent-config@knowledge-architect/PRIMER.md`: test 3 at line 563
  then, line 588 now; the bullet at line 130 in both, "**Establish it from the implementation, or
  from a run you observe.** Names, doc comments and prose are leads to check, never evidence." The
  report's reading of the bullet is wrong: its frame, line 127 in both trees, opens "Before relying
  on a claim about how anything behaves (an API, a tool, a script, a file format, a test mechanism,
  an issue's diagnosis; the list is illustrative, not a boundary)", so it names a tool, and a tool's
  documentation is prose. Its other bullets cover the second fact: "**One confirming case does not
  establish a convention.**", line 135, and "label anything unverified as an assumption. A
  plausible mechanism is not a finding.", lines 137 and 138. Test 3 decides only whether a decision
  earns a head; it does not say that a documentation reading establishes the behaviour, and a
  session obeys both by quoting the documentation and measuring it. The `transcript --branch` change
  is on main, a200d93a.
- **c. Whether it is already recorded.** No issue records it. The verdicts:
  `design@agent-skills@entry-test-3-counts-measured-behaviour`, conflicts, check-reversal: the
  first half of the proposal narrows the documented half of test 3, "It counts a tool's behaviour
  measured as well as documented", a reversal the outcome below does not make;
  `design@agent-skills@verification-in-primer`, `design@agent-skills@primer-limit`,
  `design@agent-skills@one-home-for-head-rules` and
  `design@agent-skills@a-head-is-owed-by-an-entry-test`,
  respect; `goal@design-is-recorded-with-its-arguments`, `goal@design-with-agents-as-counterparts`
  and `goal@the-workflow-improves-through-real-use`, respect.
- **d. Its kind.** W1 is a lapse of `primer@verify-before-relying`: the instruction exists, names a
  tool, treats prose as a lead, and was not followed. The proposed second sentence is an instruction
  about how an agent behaves, which `design@agent-skills@behaviour-additions-need-real-use` admits
  only with the owner naming what the session would have lacked; the file gives the owner's
  correction of the decision, not that. S-tools is an observation on its second part; its first
  part, the probe method, is a procedure set up in one project, which
  `goal@generic-tools-and-procedures-are-shipped` ships only "once knowledge-architect's owner takes
  it in".
- **e. Its scope.** The installed text, the primer; no goal is threatened. The probe method's scope
  is `goal@generic-tools-and-procedures-are-shipped`, within the bound of
  `design@agent-skills@synthetic-evidence-not-built`, which admits runs that measure the harness's
  mechanics.
- **f. A better fix.** The rival: the file's two edits. Against the first, the bullet already
  covers a tool's documentation, so the edit restates it, and it narrows
  `design@agent-skills@entry-test-3-counts-measured-behaviour`. Against the second, the lapse rule
  of `skill@knowledge-architect-retrospective-intake@admission-rules`: "A lapse is not repaired by
  adding text"; the fix would move where the instruction is delivered only on a recurrence at one
  point of delivery, and this cluster holds one occurrence. The fact that decides: the frame of the
  bullet names "a tool", at line 127 of the primer at both versions.
- **g. Its route.** Nothing for W1; for the probe method, the owner's choice, then
  `skill@knowledge-architect-design` if taken in.
- **h. The proposal.** No change for W1, a lapse. Put to the owner whether the probe method,
  measuring a harness's mechanics by headless sessions before a head rests on them, is taken in;
  the default is that it is not, and nothing is written.

Default: no change: W1 a lapse of `primer@verify-before-relying`, the probe method not taken in, `transcript --branch` already shipped in a200d93a.
Outcome: for the owner (whether the owner takes in the probe method, which `goal@generic-tools-and-procedures-are-shipped` reserves to the owner): no change: W1 a lapse of `primer@verify-before-relying`, the probe method not taken in, `transcript --branch` already shipped in a200d93a. The owner: "Agreed on the others."

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: W2, S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusions. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## ci-wait-and-merge-predicate-by-hand: the root's CI wait and platforms read fail on states the merge meets

Members in this file: S-hand-tasks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs.

## light-verdict-understates-conflict: a light verdict given to an entry the work contradicted

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow.
