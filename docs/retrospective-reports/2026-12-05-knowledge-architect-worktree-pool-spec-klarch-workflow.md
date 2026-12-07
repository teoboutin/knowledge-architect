# 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: the main commit the session's tree contained when its work began was `v0.11.0-104-g8d389fd4`. Branch `worktree-pool-spec`, from a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@worktree-pool@pool-location`: constrains, respect.
  - `design@agent-skills@dispatcher-never-enters-a-slot`: constrains, respect.
  - `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again` (seed): touches, none.
  - `goal@serves-one-kind-of-project`: constrains, respect.
  - `design@agent-skills@no-untested-snippet-is-authority` (seed): conflicts, check-reversal.
  - `design@agent-skills@spec-and-milestone`: constrains, respect.
  - `rejected@agent-skills@spec-plus-detailed-plan`: constrains, respect.
  - `design@agent-skills@one-session-cost-weighed-before-removal` (seed): constrains, respect.
  - `design@agent-skills@repairs-read-against-the-record`: constrains, respect.
  - `design@query@occasion-shaped-output` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@printed-output-internal-unless-named` (seed): constrains, respect.
  - `design@query@verdicts-split-by-action` (seed): constrains, respect.
  - `design@model@two-segment-ids` (seed): conflicts, check-reversal.
  - `design@query@id-lookup-command`: conflicts, check-reversal.
  - `design@knowledge-architect@this-repository-s-consumer-interface`: constrains, respect.
  - `rejected@model@one-word-id-exception` (pull-in): constrains, respect.
  - `design@query@anchors-listing-command`: constrains, respect.
  - `principle@exit-code-ladder` (seed): constrains, respect.

## skills-listed-again-in-worktrees: the harness lists every skill again, scoped to a worktree of the pool

Members: 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow W1, 2026-12-06-knowledge-architect-scout-units-klarch-workflow W3.

- **a. What it says.** W1: the session ran a `cd` into a worktree nested under the project, to probe
  it; the harness then offered a second copy of every installed skill, scoped to that worktree, for
  the rest of the session, after the worktree was removed. It blames
  `skill@knowledge-architect-review@review-invariants`, "at a path outside the project, or under a
  path its ignore rules cover", as steering the worktree inside the tree with no warning that the
  dispatcher must not enter it, and points to its own spec, which carries the prohibition into the
  installed text (1 instruction added). W3: after reviewers worked in slots, the harness listed
  every project skill again, scoped to a slot's directory; it cites
  `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again` and proposes
  nothing new.
- **b. Whether it still applies.** At `v0.11.0-104-g8d389fd4`, line 128 of
  `path@agent-skills@content/skills/review/SKILL.md` gives the reviewer's worktree "at a path
  outside the project, or under a path its ignore rules cover". On main the invariant names the pool
  instead, and lines 147 and 148 read "**The dispatcher never enters a slot**, by `cd` or by an edit
  there". The prohibition W1 asks for entered the installed text with cd84aa2b, "[agent-skills] Every
  agent that works in a worktree works in a slot of `worktree take`, and the setup skill asks that
  the ignore rules cover `target/`", and its head,
  `design@agent-skills@dispatcher-never-enters-a-slot`, with 29859ff6, the harvest of the permanent
  worktree slots. W1's own repair is done; the listing it
  reports is not prevented by it, as the next item says.
- **c. Whether it is already recorded.**
  `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again`, kind
  `observation`, holds W1 already: "the session that wrote the pool's spec: once that session's own
  shell entered a probe slot, the listing offered a copy of every skill scoped to the slot". It does
  not hold W3: its other instance is the review before the merge of the branch that added the pool,
  and W3 is a later session, on `v0.11.0-390-g65a3caa8`, with seven reviewers in slots. The search
  gives the issue `touches, none`, and `design@agent-skills@dispatcher-never-enters-a-slot`
  `constrains, respect`; the head says the rule "does not keep the harness from listing every skill
  a second time", and the verdict's reason calls the listing "the cost the rule does not prevent".
- **h. The proposal.** W1: no change, repaired in cd84aa2b for the prohibition and recorded in the
  issue for the listing. W3: add it to the issue as a third instance; it runs no reproduction, so
  the issue's "What would close it", the reproduction with one dispatch, stands. The text is in the
  edits file.

Default: open an issue: W3 added as an instance of `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again`; W1 no change, already repaired and recorded.
Outcome: decided by the session: open an issue, W3 added as an instance of `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again`; W1 no change. Ground: W1's prohibition is on main since cd84aa2b and its listing is the issue's second instance; W3 is a new instance in a later session, which the issue's list does not hold.

## snippet-rule-pushes-interface-out: the snippet rule kept a decided command line as an illustration

Members: 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow W2.

- **a. What it says.** A full-path discussion decided the properties of a new command and showed its
  command line only as illustrations. The assembler, following
  `skill@knowledge-architect-planning@spec-contents`, "No untested code snippet is presented as
  authority… A snippet in a plan document is labelled as an illustration of a shape", kept every
  flag, the output and the state layout as illustrations; the cold-implementer axis found eleven
  places where an implementer could not act, which became six defaults put to the owner after the
  branch's review. The file proposes to reword the rule: it concerns code an implementer would copy,
  and an interface the work decides, such as a command line or an output format, is stated in the
  decided design as text. 0 instructions added, 0 removed.
- **b. Whether it still applies.** At `v0.11.0-104-g8d389fd4`, line 274 of
  `path@agent-skills@content/skills/planning/SKILL.md`: "**No untested code snippet is presented as
  authority.** An implementer forces an authoritative snippet into the code at any cost and copies
  its comments verbatim. A snippet in a plan document is labelled as an illustration of a shape." On
  main, line 281, word for word the same. It applies.
- **c. Whether it is already recorded.** The search gives
  `design@agent-skills@no-untested-snippet-is-authority` `conflicts, check-reversal`, with an owner
  question: whether the rule covers a decided command line, its flags and its output format (they
  stay labelled illustrations), or only code an implementer would copy (a decided interface is
  written as decided design text). The head opens "A plan document is detailed about the design and
  concise about the implementation sequence", and grounds the rule on the owner's words about code
  snippets an implementer forces into the code and whose comments it copies; the owner asked it be
  ranked higher, saying "It could apply elsewhere in the future too."
  `rejected@agent-skills@spec-plus-detailed-plan` is `constrains, respect`: a decided interface
  stays in the one spec, never in a second detailed plan. No issue records the finding.
- **d. Its kind.** A defect of the text, unclear: the rule names "code snippet", and a command line
  shown in a code block reads as one; two agents read it so, the assembler and, by the gaps it
  found, the cold implementer.
- **e. Its scope.** The installed planning skill and the head that states the owner's rule. The
  words of the rule are the owner's and name its members, "code snippets", so a reading that scopes
  them is a choice among the readings the owner's words permit; under `primer@design-heads`, a
  member of a head whose words name the members and whose choice was the owner's goes to the owner
  as one proposal, and nothing of it is written before the owner's word. Entry test 1 of
  `primer@design-heads` makes a command line an intended consumer uses part of the consumer
  interface, a decision the plan document states as design.
- **f. A better fix.** The file's nearest rival is a new instruction in the design skill to settle
  interfaces before convergence; it adds a rule where the existing one only needs its scope. A
  second rival is no change, which `design@agent-skills@confirmed-finding-never-left-to-judgement`
  rules out for a reading two agents confirmed. The fact that decides for the file's rewording: the
  head's own first clause has the plan document detailed about the design, and a decided command
  line is design, so the rewording keeps the head's words and its reason, an implementer forcing
  untested code into the tree, which a stated interface does not trigger.
- **g. Its route.** A text edit of the installed planning skill and the matching sentence of the
  head, once the owner rules: `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent".
- **h. The proposal.** Put the reading to the owner, with the rewording as the default. The exact
  edits are in the edits file.

Default: handle now: the rule scoped to code an implementer would copy, a decided interface stated in the decided design as text, in the planning skill and in `design@agent-skills@no-untested-snippet-is-authority`.
Outcome: for the owner (a choice among the readings the owner's own rule permits): handle now: the rule scoped to code an implementer would copy, a decided interface stated in the decided design as text, in the planning skill and in `design@agent-skills@no-untested-snippet-is-authority`. The owner: "Agreed on the others."

## act-light-mark-missing: the generated lines give no mark that tells an act verdict from a light one

Members: 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow C1, 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow S-wrong-conclusion.

- **a. What it says.** The session counted act verdicts over `generated-lines.md` by their action,
  and took `worsens, respect` as light, where `agent@knowledge-architect-record-searcher` defines
  light as `constrains` or `touches` with `respect` or `none`. It reported 10 to the owner,
  confirmed 10 against a reviewer's 12, and a repair agent showed 12 from the `## Act verdicts`
  parts of the verdict files; the standing answer on wrong conclusions reports the same event. The
  file proposes that `worklist --verify` mark each generated line `act` or `light`, or group the
  lines under two headings; 0 instructions. Its rival, a sentence in the design skill restating the
  definition, loses because a restatement drifts.
- **b. Whether it still applies.** The doc comment of the writer in
  `path@query@src/worklist/judge.rs`, on main, gives the line as a reference, then an optional
  "(seed)" or "(pull-in)", then "<verdict>, <action>", with no act or light mark, and
  `design@query@occasion-shaped-output` lists the same content. It applies.
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@query@occasion-shaped-output` `conflicts, check-reversal`: a mark or a grouping widens
  what that head says a generated line holds. `design@query@verdicts-split-by-action` is
  `constrains, respect`: its definition, "A light verdict is `constrains` or `touches` with the
  action `respect` or `none` and an empty `owner-question`", is what a mark must follow.
  `design@knowledge-architect@printed-output-internal-unless-named` is `constrains, respect`: the
  lines of the files `--verify` writes are named printed forms, so a change to them is a change of
  the consumer interface. The subject act-verdicts-not-deduplicated of this intake asks `--verify`
  for another file over the same verdicts, and opens the `todo` entry
  `issue@query@worklist-verify-writes-no-compact-view-of-acts-or-gaps` of the query crate for it; the new entry
  cites it, once both land in one commit.
- **d. Its kind.** A defect of the checker's output, missing: the generated line is the record later
  readers count from, and which of its two values makes a verdict act is stated only in an agent's
  description and in the verdict files' headings. The miscount is also a slip under
  `primer@verify-before-relying`, "a count is re-counted", which the file lists among its caught
  slips.
- **e. Its scope.** The `query` Component's command; no goal of the project is threatened beyond
  what `design@query@occasion-shaped-output` serves. The fix changes a named printed form and adds a
  member to that head.
- **f. A better fix.** Rival 1: no change, the verdict files already split act from light, and the
  count was taken from the wrong file. Rival 2: the file's mark. Rival 3: one design discussion over
  every change the files ask of `--verify`, this mark and the deduplicated act file of the subject
  act-verdicts-not-deduplicated. The fact that decides against handling it now: a change of a named
  printed form and of a head goes to `skill@knowledge-architect-design`, and the second subject asks
  for a change of the same output, so one discussion weighs both; nothing ranks rival 1 against
  rival 2 without that discussion.
- **g. Its route.** An issue only: a design discussion on the output of `worklist --verify`, under
  `skill@knowledge-architect-design`, then `skill@klarch-development`.
- **h. The proposal.** Open an issue of kind `design` in the `query` Component. The whole entry is
  in the edits file.

Default: open an issue: a new entry of kind `design` in `register@query@issue`.
Outcome: decided by the session: open an issue, a new entry of kind `design` in `register@query@issue`. Ground: the fix adds a member to `design@query@occasion-shaped-output` and changes a form `design@knowledge-architect@printed-output-internal-unless-named` names, which is a design discussion; one occurrence gives no ranking between the mark and no change.

## id-refuses-one-word: `klarch id` refuses a one-word candidate such as a Component name

Members: 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow C2.

- **a. What it says.** `cargo klarch id worktrees` printed "not an id: an id matches
  [a-z0-9]+(-[a-z0-9]+)+" for a candidate Component name, an anchor name. No command reports whether
  a candidate Component name collides with an existing anchor; the session read
  `cargo klarch anchors`. The file proposes that `id` accept a one-word candidate and report a
  collision with an anchor name; its rival, a pointer to `anchors` in the naming section, loses as
  "a manual reading where a command answers".
- **b. Whether it still applies.** `design@query@id-lookup-command`, on main, has `id` print for
  each argument `free`, every entity defined under it, "or that the argument is outside the grammar
  of `design@model@two-segment-ids`". The behaviour stands.
- **c. Whether it is already recorded.** The behaviour is a decision. The search gives
  `design@query@id-lookup-command` `conflicts, check-reversal`, quoting "An anchor's name, a
  Component's, a location's or a plan's, is no entity, so `id` lists none:", and
  `design@model@two-segment-ids` `conflicts, check-reversal`, quoting "Two segments keep a defined
  id from being an ordinary word,". `design@query@anchors-listing-command` is `constrains, respect`:
  `anchors` prints every anchor, the constructed ones included, which answers the collision question
  the session asked. `rejected@model@one-word-id-exception` is `constrains, respect`: an `id` that
  answers `free` for a one-word entry id would bring it back.
- **d. Its kind.** No defect of the checker: the behaviour is the one the head decides, and the
  question the file asks has a command, `anchors`, which the session used.
- **e. Its scope.** The `query` and `cli` Components; the fix would reverse a statement of
  `design@query@id-lookup-command` and change a command of `klarch`, in the consumer interface.
- **f. A better fix.** The rival the record holds: an anchor collision is answered by `anchors`, per
  `principle@one-question-one-command`, and refused by `check` when the manifest declares it, per
  `design@model@anchor-names-unique`; the component-creation skill says "Two Components never share
  a basename. The checker refuses two anchors with one name". The file's argument, that reading a
  listing costs more than a direct answer, meets a recorded reason: a collision report in `id` would
  be a second command answering the question `anchors` answers, which
  `principle@one-question-one-command` refuses, since "there would be nothing to say which of the two
  was right"; the cost it saves is one reading of a listing per new Component, an event of a design
  discussion. The fact that decides: the
  head and the principle hold; no change.
- **h. The proposal.** No change: the record decides the behaviour, and the question has its
  command.

Default: no change, the behaviour is decided by `design@query@id-lookup-command`.
Outcome: decided by the session: no change, the behaviour is decided. Ground: `design@query@id-lookup-command` states that an anchor's name is no entity, so `id` lists none; `principle@one-question-one-command` gives the anchor question to `anchors`, which the session used; `design@model@anchor-names-unique` refuses a collision once declared.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-reference-no-checked-form. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tool-procedure. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## reviewer-worktrees-made-by-hand: each reviewer's worktree and scratch directory made by hand

Members in this file: S-mechanical-tasks. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept.

## seed-review-misses-outside-selection: entries outside the selection that the seed review did not pull in

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow.
