# 2026-12-02-thaum-split-shape-klarch-workflow

- **Received file**: 2026-12-02-thaum-split-shape-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect 0.11.0, the pin the session moved to (from 0.10.0).".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@split-reach-rule` (seed): conflicts, check-reversal.
  - `design@agent-skills@code-shape-axis`: constrains, respect.
  - `design@agent-skills@the-workflow-teaches-no-rust-basics`: constrains, respect.
  - `design@agent-skills@language-fact-stated-where-relied-on`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause`: touches, respect.
  - `goal@the-workflow-leads-to-better-code`: constrains, respect.
  - `goal@projects-are-split-into-modular-units`: constrains, respect.
  - `design@agent-skills@overlay-by-separate-skills`: conflicts, check-reversal.
  - `design@agent-skills@instruction-record-is-minimal`: constrains, respect.
  - `design@check@installed-files-compared-by-bytes` (seed): constrains, respect.
  - `design@check@generated-text-compared-without-line-endings`: constrains, respect.
  - `rejected@check@generated-file-compared-by-exact-bytes`: constrains, respect.
  - `design@knowledge-architect@binary-bundles-workflow`: constrains, respect.
  - `principle@installed-text-works-with-what-an-installing-project-holds`: constrains, respect.

## split-keeps-visibility: a module split says when to split and not how a split keeps visibility

Members: 2026-12-02-thaum-split-shape-klarch-workflow W1.

- **a. What it says.** Under 0.11.0, `skill@knowledge-architect-development`, section "A module with
  a signal for a split", says "A split is a move before the work", and its signal table's third row
  names "an invariant can only be protected by a boundary of visibility". Nothing said that a split
  must not itself widen a boundary, so a split following the text can make the failure its third
  signal names. The file proposes, for a Rust project: "A split keeps the module's file as the
  parent of its parts, each part a child module", +1 instruction; nearest rival, a check of the
  code-shape reviewer.
- **b. Whether it still applies.** No: repaired on main by bd99f257. The fragment
  `path@agent-skills@fragments/split-reach.md`, which the development skill and
  `agent@knowledge-architect-code-shape-reviewer` host, states that a split keeps each item's reach
  and each path named outside the module: parts made child modules keep every reach, parts made
  siblings widen each item restricted to the module they share, a move changes a marker to keep an
  item's reach, and a marker widened instead carries a comment at the item. The decision is
  `design@agent-skills@split-reach-rule`.
- **c. Whether it is already recorded.** `design@agent-skills@split-reach-rule` records the file's
  proposal as its nearest rival, defeated: "The nearest rival, the child shape as the rule itself,
  refuses a sibling split that widens nothing" (verdict `check-reversal`; the file brings no
  argument against that fact).
- **h. The proposal.** No change: the gap the finding names is closed by the reach rule, and the
  child shape it proposes lost to it on a recorded reason.

Default: no change, already repaired (bd99f257).
Outcome: decided by the session: no change, already repaired. Ground: bd99f257 added the reach rule that `design@agent-skills@split-reach-rule` records, whose nearest rival is the file's proposal, defeated on a sibling split that widens nothing.

## installed-comparison-byte-for-byte: installed files said to be compared byte for byte

Members: 2026-12-02-thaum-split-shape-klarch-workflow W2.

- **a. What it says.** `skill@knowledge-architect-agent-configuration@installed-files-never-edited`
  says "An installed file is compared byte for byte with the version the project pins". The adopting
  project had restated it in two design heads, and a reviewer checked it against the checker's
  source: the check renders each shipped template for the project, the declared command filled in,
  and turns CRLF into LF before comparing. The file proposes "compared with the text the pinned
  version ships, rendered for the project, line endings apart", a rewording; nearest rival, drop the
  clause.
- **b. Whether it still applies.** Yes. The sentence is at line 139 of
  `path@agent-skills@content/skills/agent-configuration/SKILL.md` at v0.11.0 and at line 179 on
  main, unchanged. The checker: `render` in `path@check@src/agents.rs`, line 26, documented "A
  shipped template with the project's command filled in, with LF line endings", and the test
  `missing_binary_and_crlf_states_are_judged` in `path@check@src/check/agents.rs`, whose claim is
  that "CRLF line endings in an installed copy do not make it differ". The check's head,
  `design@check@installed-files-compared-by-bytes`, says "whose bytes differ from its rendered
  template, line endings normalised".
- **c. Whether it is already recorded.** No issue. The same false clause stands in three texts of
  this repository besides the installed one: `design@agent-skills@overlay-by-separate-skills` ("An
  installed file is compared byte for byte with the pinned version"), `path@agent-skills@README.md`
  ("compared byte for byte with the version the project pins") and
  `issue@agent-skills@patching-an-installed-skill` ("An installed skill is compared byte for byte
  with the version the project pins"). Two more state the comparison as "byte for byte" without
  its normalisation: `design@knowledge-architect@install-beside-the-installed-file-check` ("the
  files the last phase compares byte for byte with what the build ships") and
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`
  ("checks the installed copies byte for byte"). The verdict on
  `design@agent-skills@overlay-by-separate-skills` is `check-reversal`: the edit rewrites a premise
  that head states, to match `design@check@installed-files-compared-by-bytes`, the head it relies
  on.
- **d. Its kind.** A defect of the text, wrong, provable by reading: a factual error.
- **e. Its scope.** The installed text, owned by `agent-skills`. The reversal check: the decision of
  `design@agent-skills@overlay-by-separate-skills` is that a project adds through skills of its own;
  its argument is that "an edit to it fails the check and is lost at the next install", which stays
  true under the corrected comparison, so no decision is reversed. The rewording brings a
  restatement back to its home, `design@check@installed-files-compared-by-bytes`.
- **f. A better fix.** The cause is a restatement that drifted from its home, in six texts: one
  repair for all six. Nearest rival: drop the clause and say only that the check reports a
  difference. What decides: the clause is the reason the instruction after it gives, that an edit
  fails the check; the corrected clause keeps that reason true, and a reader who changes only line
  endings learns that the check accepts it. Instructions added 0, removed 0: a rewording, which
  earns no head, per `design@agent-skills@instruction-record-is-minimal`, and no changelog entry,
  since "A rewording or a clarification is not one".
- **g. Its route.** A text edit of the installed text's source, as `path@agent-skills@CLAUDE.md`
  says, plus the same rewording in the two heads, the README and the two issue entries.
- **h. The proposal.** Handle now, with the edit in this intake's edits file.

Default: handle now: reword the clause in the six texts.
Outcome: decided by the session: handle now. Ground: a factual error provable by reading `render` and its test, a restatement drifted from `design@check@installed-files-compared-by-bytes`, repaired by a rewording that adds no instruction and reverses no decision.

## reviewer-worktree-build-cache: every reviewer build cold in a worktree made per dispatch

Members in this file: W3. The cluster is analysed in the analysis of 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow.
