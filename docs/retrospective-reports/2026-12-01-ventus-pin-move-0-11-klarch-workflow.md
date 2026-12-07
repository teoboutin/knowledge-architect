# 2026-12-01-ventus-pin-move-0-11-klarch-workflow

- **Received file**: 2026-12-01-ventus-pin-move-0-11-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "**Version:** knowledge-architect 0.11.0, the pin moved to (from 0.10.0).".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@pre-harvest-conformance` (seed): constrains, respect.
  - `goal@every-target-project-can-adopt-it`: constrains, respect.
  - `design@agent-skills@restatement-size-test` (seed): conflicts, check-reversal.
  - `issue@agent-skills@an-upgrade-re-reads-no-root-restatement`: touches, respect.
  - `design@agent-skills@spec-or-milestone-leaves-at-landing` (seed): constrains, respect.
  - `design@agent-skills@harvested-slice-kept`: constrains, respect.
  - `design@check@plan-document-sections-by-kind` (seed): conflicts, check-reversal.
  - `design@agent-skills@discussion-record-apart`: constrains, respect.
  - `design@check@links-are-navigation-rows`: constrains, respect.
  - `design@model@plan-document-directory`: constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.
  - `design@agent-skills@one-session-cost-weighed-before-removal` (seed): constrains, respect.
  - `design@agent-skills@tripwire-audit-axis`: constrains, respect.
  - `design@agent-skills@standing-state-review-before-every-merge`: constrains, respect.
  - `design@agent-skills@instruction-record-is-minimal`: constrains, respect.
  - `design@agent-skills@statement-names-an-act`: constrains, respect.
  - `design@agent-skills@intake-shares-the-admission-standard` (seed): constrains, respect.
  - `goal@only-needed-instructions`: constrains, respect.
  - `design@agent-skills@session-edits-nothing-while-the-search-runs` (seed): conflicts, check-reversal.
  - `design@agent-skills@search-runs-a-saved-workflow` (seed): conflicts, check-reversal.
  - `design@agent-skills@context-cost-of-agent-text`: constrains, respect.
  - `design@check@fix-scope` (seed): conflicts, check-reversal.
  - `issue@check@no-command-applies-the-repair-a-message-finding-names` (seed): trigger-met, rule-before-work.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `principle@safe-fix-definition` (seed): conflicts, check-reversal.
  - `rejected@check@fix-converting-old-entries`: constrains, respect.
  - `design@knowledge-architect@one-program-for-the-tools`: constrains, respect.
  - `issue@model@the-plans-layout-is-read-in-three-units`: touches, respect.
  - `principle@a-refusal-by-arguments-writes-nothing`: constrains, respect.

## migration-touched-heads-list-moment: a Migration entry whose act is due after the pin move

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W1,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow W1.

- **a. What it says.** The 0.11.0 Migration entry of `knowledge-architect-agent-skills` asks a plan
  document under way, whose work is not yet harvested, to add to its section "What is already
  decided" the heads its harvest will touch, "before its next design audit". In one pin move, step 4
  of `skill@knowledge-architect-setup@moving-the-pin`, "commit the pin, the installed files and the
  repairs together", did not say whether that entry is a repair of the pin commit; the session left
  the list to each slice's audit, two reviewers flagged the commit message's claim that it carried
  "the repairs the Migration entries ask for", and the message was amended. In the other, no slice
  was under way, and the session found that the design audit only reads the list, which the planning
  step of `skill@knowledge-architect-planning@cutting-steps-and-slices` writes, so a plan written
  before 0.11.0 reaches its audit with no list and no text tells the auditing session to write it;
  it wrote a reminder into each of its four open plan documents by hand. The proposals: step 4 says
  that a Migration entry giving its own moment is no repair of the pin commit, the commit message
  naming each such entry (+1); or point 2 of `skill@knowledge-architect-planning@working-a-slice`
  writes the list first where a plan has none (+1).
- **b. Whether it still applies.** It does. At `v0.11.0`, the files' version, and on main, step 4
  reads "commit the pin, the installed files and the repairs together, ordered on the branch as
  `primer@branch-commits` says". Point 2 reads, at `v0.11.0`, "Dispatch
  `agent@knowledge-architect-design-record-auditor` over the heads the slice's or the spec's harvest
  touches, as `skill@knowledge-architect-planning@cutting-steps-and-slices` says", and on main,
  since 0a7102f4, "over the heads the slice's or the spec's work or harvest touches", with the same
  pointer; the section it points to says how the list is drawn at planning, and nothing of a plan
  that has none. The 0.11.0 Migration entry in `path@agent-skills@CHANGELOG.md` is unchanged, its
  section fixed at the release.
- **c. Whether it is already recorded.** No. The search gives
  `design@agent-skills@pre-harvest-conformance` and `goal@every-target-project-can-adopt-it` as
  `constrains, respect`, with no act verdict.
- **d. Its kind.** A defect of the installed text, missing: a Migration entry whose act is due at a
  moment after the pin move has no text that delivers it at that moment, and the pin move does not
  say how such an entry is carried. Two projects met it, each working around it differently.
- **e. Its scope.** The installed text: the setup skill's pin move, the planning skill, and the way
  this repository writes a Migration entry, `design@knowledge-architect@changelog-entries`.
  `goal@every-target-project-can-adopt-it` is served by a pin move whose every owed act is carried.
- **f. A better fix.** Three rivals survive. The first proposal, a sentence in step 4, names such
  entries in the commit message, where nothing reads them at the later moment. The second, a
  sentence in point 2, delivers the act at its moment, but for every plan written under 0.11.0 or
  later the list exists, so it serves only plans written before 0.11.0 and stays in the skill after
  the last of them leaves. A third, met here: a Migration entry states an act due at the pin move
  itself, such as a line written into each plan under way, so no later moment needs a delivery; that
  changes how this repository writes its entries, not the installed skills. Both reporting projects
  have passed the 0.11.0 move, so the defect bears on the next Migration entry with a later moment.
  Which shape is kept is a design question no text here settles.
- **g. Its route.** A decision whose design is not settled: an issue, for a discussion under
  `skill@knowledge-architect-design`.
- **h. The proposal.** Open a `design` entry in `register@agent-skills@issue` with the two
  instances, the three rivals and the re-entry point: the next Migration entry whose act is due at a
  moment after the pin move, or the next change to step 4 of the pin move.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: the gap is confirmed in both files and on main, its three fixes each survive on an argument, and the case the 0.11.0 entry made is past in both projects, so the fix needs a design discussion at the next such entry rather than an edit now.

## plan-lifetime-restated: each plan document restates its lifetime rule with no pointer

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W2.

- **a. What it says.** `skill@knowledge-architect-planning@spec-contents` asks every plan document's
  "Status and audience" to state "that it leaves when its work lands". 0.11.0 changed a landed
  slice's spec, harvested under its milestone's `harvested/` and leaving with the milestone, as a
  feature and a patch with no Migration entry. Four sentences of a milestone under way still said
  each slice's spec "leaves when its slice lands"; the self-consistency reviewer caught them before
  the merge. The file blames "a restatement that drifted", since the skill has each plan copy its
  lifetime rule, and proposes that "Status and audience" cite
  `skill@knowledge-architect-planning@plan-document-leaves` instead, a rewording.
- **b. Whether it still applies.** At `v0.11.0`, the file's version, and on main, the row reads "|
  Status and audience | what the document is for; that it leaves when its work lands; ...", in
  `path@agent-skills@content/skills/planning/SKILL.md`. On main the clause is true of the documents
  that owe the row, a spec of specs/ and a milestone document; a slice's `README.md` owes the five
  sections of its entry instead. The sentences that drifted described slices' specs, which the row
  never asked a document to state, so the row did not write them; it is the one place the workflow
  asks a plan document to restate a rule of the workflow, which those sentences extended.
- **c. Whether it is already recorded.** No. The search gives
  `design@agent-skills@restatement-size-test` as `conflicts, check-reversal`, a pointer in place of
  a restatement being what it rules; `issue@agent-skills@an-upgrade-re-reads-no-root-restatement` as
  `touches, respect`, the same drift after an upgrade, in a project's root `CLAUDE.md`.
- **d. Its kind.** A defect of the installed text, provable by reading: the row asks each plan for a
  restatement of a directive with no pointer beside it, where `primer@where-knowledge-goes` says "A
  directive sentence carries its pointer beside it". The drift the file met is what that rule
  prevents.
- **e. Its scope.** The installed planning skill. The fix keeps within
  `design@agent-skills@restatement-size-test`, which allows a one-sentence restatement only with its
  pointer, and reverses no head: no head decides the content of the row.
- **f. A better fix.** The nearest rival, a Migration entry each time the lifetime rule changes,
  repairs after the drift and reaches only the projects that read it. Another rival, no change since
  the row's own clause is true, leaves the one ask that has every plan copy a workflow rule, which a
  later change of when a spec or a milestone leaves would make false in every live plan. A citation
  of the section never turns false when the rule changes.
- **g. Its route.** A fix in the installed text, edited at its source as
  `path@agent-skills@CLAUDE.md` says, under `skill@knowledge-architect-agent-configuration`.
- **h. The proposal.** Handle now: the row's clause becomes a citation of the section, as the edit
  file gives it. It adds no instruction and removes none.

Default: handle now.
Outcome: decided by the session: handle now. Ground: `primer@where-knowledge-goes` requires a restated directive to carry its pointer, and a citation of `skill@knowledge-architect-planning@plan-document-leaves` cannot drift when the lifetime rule changes, where a Migration entry only repairs after it.

## deliberation-link-place: where a plan's `README.md` links its `deliberation.md`, and an extra section the check passes

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W3, 2026-12-01-ventus-pin-move-0-11-klarch-workflow C1.

- **a. What it says.** The session added to a milestone's `README.md` a level-two section
  "Deliberation" holding only the link to its `deliberation.md`; `cargo klarch check` accepted it, a
  reviewer caught it against the fixed list of sections, and the link moved into "Status and
  audience". W3 finds no text saying where the link goes and proposes naming the place in the
  planning skill (+1). C1 proposes that the check report a level-two heading of a plan's `README.md`
  that the fixed list does not name.
- **b. Whether it still applies.** At `v0.11.0`, the file's version, and on main,
  `path@agent-skills@content/skills/planning/SKILL.md` reads "**The sections of a spec of specs/ and
  of a milestone document are fixed: level-two headings with these titles, in this order**", and
  "**A `README.md` reaches the files beside it by relative navigation links**, such as
  `[deliberation](deliberation.md)`", with no place named for the link. The check still passes an
  extra section: `in_order` in `path@check@src/check/registers.rs` looks for each owed title in turn
  and reports one it does not find, and nothing reports a title the list does not hold;
  `design@check@plan-document-sections-by-kind` lists what is owed and makes only "a section Threads
  or Arguments in any plan's `README.md`" a finding.
- **c. Whether it is already recorded.** No. The search gives
  `design@check@plan-document-sections-by-kind` as `conflicts, check-reversal` against C1, a finding
  the head does not state; `design@agent-skills@discussion-record-apart`,
  `design@check@links-are-navigation-rows` and `design@model@plan-document-directory` as
  `constrains, respect`.
- **d. Its kind.** W3 is a lapse, not a missing instruction: the list of sections is "fixed", so a
  section "Deliberation" breaks a clear instruction, and where in the fixed sections a navigation
  link sits is left to judgement, per `primer@room-to-judge`, which this repository's own milestone
  `milestone@plans@history-commands` exercises with its link under "Status and audience". C1 is a
  blind spot of the checker: the check judges only the owed titles, so a breach of "fixed" that a
  reader proves passes.
- **e. Its scope.** W3: the installed planning skill, unchanged. C1: the `check` Component; a check
  that reports a title outside the list adds a member to
  `design@check@plan-document-sections-by-kind`, a change of the head, and makes the check stricter
  for every project, which owes a changelog entry. The list must count the sections owed under a
  condition, such as Fixtures, as known titles.
- **f. A better fix.** W3's proposal adds an instruction to a skill for a choice judgement makes
  within a fixed list, and a check by C1 would catch the same breach at once, so the two together
  would deliver one rule twice. C1's rival, no check, leaves a clear instruction to the reviewers
  alone, which caught it here only after the checker passed it.
- **g. Its route.** W3: nothing. C1: a change to the Rust source of the checker that adds a member
  to a head, under `skill@knowledge-architect-design` then `skill@klarch-development`, in a branch
  of its own: an issue.
- **h. The proposal.** No change for W3, a lapse; open a `todo` entry in `register@check@issue` for
  C1.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: W3 breaks the planning skill's "fixed" list of sections, a clear instruction, and the place of a link inside those sections is room to judge; C1 is a checker gap that a reader proves, whose fix adds a member to `design@check@plan-document-sections-by-kind` and makes a check stricter, which needs a branch of its own.

## empty-axis-audit-issue: the pin move opens an issue for an audit axis whose corpus is empty

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W4.

- **a. What it says.** Two Migration entries crossed by the pin move named the tripwire axis, and
  the project holds no tripwire. Step 5 of `skill@knowledge-architect-setup@moving-the-pin` had the
  pin move open a `todo` issue for the axis, whose closing condition could not be met; the
  standing-state reviewer caught it, and the project wrote a closing condition that holds when
  `tripwires` prints `(no entry)`. The file proposes that an axis whose corpus is empty at the pin
  move owe no issue, the commit message stating the empty listing (+1).
- **b. Whether it still applies.** Yes. At `v0.11.0` and on main, step 5 of
  `path@agent-skills@content/skills/setup/SKILL.md` reads "The pin move's branch opens one `todo`
  issue per axis or review listed, in the root Component, which the commit of that audit or review
  closes", with no case for an axis that has nothing to read.
- **c. Whether it is already recorded.** No. `design@agent-skills@audit-triggers` decides that an
  audit runs on an occasion whose own work needs the record read;
  `skill@knowledge-architect-project-audit@when-an-audit-runs` names no axis in a Migration entry
  for "a change under which every record that met the old rules still meets the new ones, since the
  audit would find nothing to bring into line", a judgement made when the entry is written, not per
  project. The search gives `design@agent-skills@tripwire-audit-axis` and
  `design@agent-skills@one-session-cost-weighed-before-removal` as `constrains, respect`.
- **d. Its kind.** A missing instruction, provable by reading: an axis over an empty corpus has no
  record to bring to the new rules, so its run and its issue hold nothing outstanding, and the step
  gives the session no way to say so.
- **e. Its scope.** The installed setup skill, one clause of step 5. It follows the argument of
  `design@agent-skills@audit-triggers` to a case that head does not name, and reverses no head.
- **f. A better fix.** The nearest rival, the file's own repair, keeps the issue with a closing
  condition met by an empty listing: an issue that closes on its first reading records nothing
  outstanding, against the issue register's purpose. A second rival, a Migration entry that tells
  each project to skip an empty axis, needs one sentence per entry where the step needs one.
- **g. Its route.** A fix in the installed text, edited at its source as
  `path@agent-skills@CLAUDE.md` says, under `skill@knowledge-architect-agent-configuration`.
- **h. The proposal.** Handle now: one sentence added to step 5, as the edit file gives it.

Default: handle now.
Outcome: decided by the session: handle now. Ground: an axis over an empty corpus has no record to bring to the new rules, so by the argument of `design@agent-skills@audit-triggers` it is no occasion to run, and an issue that closes on its first reading holds nothing outstanding.

## standing-state-reason-twice: the standing-state reviewer states one reason twice

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W5.

- **a. What it says.** `agent@knowledge-architect-standing-state-reviewer` ends its scope paragraph
  with "since no check judges a change of one", and its section on frozen files opens "**No check
  reports a change of a frozen file, so this axis does.**" The file proposes deleting the first.
- **b. Whether it still applies.** Yes. At `v0.11.0` and on main,
  `path@agent-skills@content/agents/standing-state-reviewer.md` holds both, at lines 12 and 121 on
  main.
- **c. Whether it is already recorded.** No; the search gives no entry that decides either
  sentence, and `design@agent-skills@one-session-cost-weighed-before-removal` as
  `constrains, respect`, which the deletion meets: the reason stays, stated once, at every moment
  the reviewer acts on it. It gives `design@agent-skills@statement-names-an-act` as
  `constrains, respect`, whose outcome table deletes a duplicate inside one text.
- **d. Its kind.** Text no act needs, provable by reading: the scope paragraph says what the axis
  reads, and the reason why it reads frozen files is stated where the reviewer acts on them.
- **e. Its scope.** One clause of one installed agent; no head decides it.
- **f. A better fix.** The rival, deleting the section's sentence instead, removes the reason from
  the place the reviewer acts; keeping both keeps two statements of one reason, which drift apart
  when one changes.
- **g. Its route.** A fix in the installed text, edited at its source as
  `path@agent-skills@CLAUDE.md` says, under `skill@knowledge-architect-agent-configuration`.
- **h. The proposal.** Handle now: delete ", since no check judges a change of one", as the edit
  file gives it. It removes no instruction.

Default: handle now.
Outcome: decided by the session: handle now. Ground: the clause restates the reason the section on frozen files states where the reviewer acts, so deleting it removes no act, per `goal@only-needed-instructions`.

## search-workflow-late-statement: the record search returns an instruction that arrives after its moment

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W6.

- **a. What it says.** The saved workflow `knowledge-architect-record-search` returns
  `outputs.statement`, "the session edits nothing in the tree until the workflow returns". The
  session reads it only once the workflow has returned, so no act can follow from it; the
  instruction already reaches the session at launch through the workflow's `meta` description and
  the searcher's description. The file proposes deleting it, or turning it into a check of
  `git status` before and after.
- **b. Whether it still applies.** Yes. On main,
  `path@agent-skills@content/workflows/record-search.js` sets `outputs.statement` to "The searchers
  read the tree as it stood when each read it: the session edits nothing in the tree until the
  workflow returns, since an edit made meanwhile is read by some verdicts and missed by others." Its
  `meta` description ends "the session edits nothing in the tree until it returns", and
  `agent@knowledge-architect-record-searcher`'s description says "Edit nothing in the tree until it
  returns, since its agents read the tree while it runs." No skill and no test reads `statement`.
- **c. Whether it is already recorded.** It is decided:
  `design@agent-skills@session-edits-nothing-while-the-search-runs` opens "The workflow's `meta`
  description, the `statement` of its result and the searcher's description state it." Its argument
  covers delivering the instruction to the session while the search runs; it gives no reason for a
  third statement that arrives after the run, and the commit that wrote the workflow, `5a857d21`,
  lists the statement among the outputs with no reason. The search gives
  `design@agent-skills@statement-names-an-act` and
  `design@agent-skills@one-session-cost-weighed-before-removal` as `constrains, respect`: the first
  is the ground of the deletion, and the second is met, since the statement serves no moment the
  instruction applies to.
- **d. Its kind.** Text no act needs, provable by reading: a session that has the result has already
  passed the moment the instruction governs.
- **e. Its scope.** The installed workflow and the first sentence of the head, which names where the
  instruction is stated: a rewording of the head that removes one of its sites and leaves its
  decision and its argument unchanged.
- **f. A better fix.** The file's second rival, a `git status` compared before and after, adds a
  mechanism and a refusal, which `design@agent-skills@behaviour-additions-need-real-use` admits only
  on a real use, and the file reports no edit made during a run. Keeping the statement keeps a text
  that every session reads in each result and that changes no act.
- **g. Its route.** A fix in the installed text, edited at its source as
  `path@agent-skills@CLAUDE.md` says, under `skill@knowledge-architect-agent-configuration`, with
  the head's sentence under `skill@knowledge-architect-decision-recording`.
- **h. The proposal.** Handle now: delete the statement and its line from the workflow, and name in
  the head's first sentence the two texts that deliver it before the run, as the edit file gives it.
  It removes no instruction.

Default: handle now.
Outcome: decided by the session: handle now. Ground: the `statement` arrives after the moment its instruction governs, and the `meta` description and the searcher's description already deliver it at launch, so deleting it removes no act and leaves the decision of `design@agent-skills@session-edits-nothing-while-the-search-runs` whole.

## searcher-description-holds-procedure: the record searcher's description carries the search's procedure into every session

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow W7.

- **a. What it says.** `agent@knowledge-architect-record-searcher`'s `description` holds the whole
  procedure of dispatching it, which the saved workflow and the dispatching skills also hold, and
  the harness shows it in every session's agent list, sessions that never search included. The file
  proposes moving the procedure into the agent's body or the workflow alone, the description keeping
  when to dispatch it.
- **b. Whether it still applies.** Yes, and more than at the file's version: the description is 4366
  characters on main against 3079 at `v0.11.0`, measured with
  `awk '/^description:/{print length($0)}'` on `path@agent-skills@content/agents/record-searcher.md`
  at each revision. On main it holds a sentence of the workflow's steps, "The workflow writes the
  title listing with `{{command}} worklist --titles`, dispatches
  `agent@knowledge-architect-seed-reviewer` once per listing, which adds seeds and pulls in entries,
  then writes the work list of the selection with `{{command}} worklist --out` and dispatches the
  searchers.", added by `0a7102f4`, whose message lists "the workflow's order" among the
  description's changes; the spec it built, read at that commit, says nothing of the description.
- **c. Whether it is already recorded.** It is decided in part, and the text diverges from the
  decision. `design@agent-skills@search-runs-a-saved-workflow` says the description keeps "what the
  agent does; the workflow's name and its `args` ...; the act on each result; what each output is
  for", and "So the description restates no step": the sentence above restates the steps.
  `design@agent-skills@context-cost-of-agent-text` says "a size cost exists only for a session that
  loads a statement its act does not apply", which the head's argument does not weigh for a
  description every session loads.
- **d. Its kind.** Two parts. A divergence provable by reading: the steps sentence against "the
  description restates no step". A design question: whether the acts on each result and the outputs,
  which the head keeps in the description, belong in a text every session loads, a new argument from
  `design@agent-skills@context-cost-of-agent-text` against a head.
- **e. Its scope.** The installed agent's description and
  `design@agent-skills@search-runs-a-saved-workflow`; a move of the acts to the three dispatching
  skills or to the agent's body changes that head and is a decision.
- **f. A better fix.** Deleting the steps sentence alone closes the divergence, but leaves the
  outputs' references to "the seed review" unexplained in the description and leaves the larger
  question open, so it is better carried in the discussion that settles where the acts on the result
  live. The rival home the file names, the agent's body, is read by the searcher and never by the
  session that runs the workflow; a fragment placed in the three dispatching skills is the nearer
  rival.
- **g. Its route.** A reversal question on a head, under `skill@knowledge-architect-design`, with
  `skill@knowledge-architect-agent-configuration` for the text: an issue.
- **h. The proposal.** Open a `design` entry in `register@agent-skills@issue`, which records the
  divergence and the size cost.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: the steps sentence diverges from `design@agent-skills@search-runs-a-saved-workflow`, and moving the acts out of a description every session loads is a new argument from `design@agent-skills@context-cost-of-agent-text` against that head, which goes to the design skill.

## plan-directory-migration-by-hand: the move of every plan document into a directory was carried by hand-written scripts

Members: 2026-12-01-ventus-pin-move-0-11-klarch-workflow C2,
2026-12-01-ventus-pin-move-0-11-klarch-workflow S-task-by-hand,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow C2.

- **a. What it says.** The 0.11.0 Migration entry "every plan document is a directory" asks each
  project to move each spec or slice file to `<id>/README.md`, move its sections Threads and
  Arguments into `deliberation.md`, re-point the relative links and run `index`. Both projects did
  it with `git mv`, `sed` and a script that splits the file at its level-two headings; one learned
  only from the next check that a slice with threads and no arguments needs an `## Arguments`
  section. Both propose a `check --fix` repair or a command that performs the move; the first
  file's standing answer on a task carried by hand names the same move. The second file's C2 also
  names the rewording of an earlier commit's message, its own W3.
- **b. Whether it still applies.** The plan move is done in both projects and is due once in each
  project that crosses 0.11.0. The rewording has a command on main, `klarch history reword`, added
  by `c79a25a4` after `v0.11.0`.
- **c. Whether it is already recorded.** The plan move is decided against.
  `goal@tasks-a-tool-does-better-are-the-tool-s` says "A task each target project does once, such as
  the edits one version of knowledge-architect asks of its own files, is out of its reach, however
  many target projects do it." A fix by `--fix` is refused by `principle@safe-fix-definition` and
  `design@check@fix-scope`, and `rejected@check@fix-converting-old-entries` records the rival of a
  fix that converts entries of an older shape. The search gives
  `issue@check@no-command-applies-the-repair-a-message-finding-names` as
  `trigger-met, rule-before-work`, whose re-entry point is the next design discussion weighing a
  kind of fix; this intake holds no such discussion and proposes no kind of fix, so it is not
  reached. That entry's re-entry point takes its section in the analysis of
  2026-12-01-ventus-protocol-slice-2-klarch-workflow, with the subject
  `fix-does-not-apply-named-repair`.
- **h. The proposal.** No change: the plan move is a once-per-project edit one version asks, out of
  the tool's reach by the goal, and the rewording has its command on main.

Default: no change, out of the tool's reach, and the rewording already repaired.
Outcome: decided by the session: no change, out of the tool's reach, and the rewording already repaired by c79a25a4. Ground: `goal@tasks-a-tool-does-better-are-the-tool-s` puts a task each target project does once, such as one version's edits of its files, out of the tool's reach, `rejected@check@fix-converting-old-entries` records the `--fix` rival, and `klarch history reword` on main covers the rewording.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-unbackticked-reference. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-search-miss-found: answers that report no entry the record search missed

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tool-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: net. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.
