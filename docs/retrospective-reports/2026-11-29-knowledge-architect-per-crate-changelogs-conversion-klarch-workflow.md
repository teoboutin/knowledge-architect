# 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow

- **Received file**: 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from source: main at `v0.10.0-444-g08c2804c` when the work began; the branch `per-crate-changelogs-conversion`; a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@record-searched-before-the-work`: conflicts, check-reversal.
  - `design@agent-skills@pre-harvest-conformance` (seed): constrains, respect.
  - `design@agent-skills@record-split-found-by-a-command`: conflicts, check-reversal.
  - `design@agent-skills@subject-split-standard`: constrains, respect.
  - `design@agent-skills@splits-planned-before-work`: constrains, respect.
  - `design@agent-skills@code-split-scout` (seed): constrains, respect.
  - `goal@projects-are-split-into-modular-units`: constrains, respect.
  - `design@agent-skills@plain-text-exceptions` (seed): conflicts, check-reversal.
  - `design@check@plain-word-lint` (seed): conflicts, check-reversal.
  - `design@check@quotation-read-by-no-id-lint`: conflicts, check-reversal.
  - `design@check@citation-free-paths`: conflicts, check-reversal.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `design@agent-skills@a-reference-claims-a-revisit`: constrains, respect.
  - `design@check@citation-free-repairs-name-admitted-forms` (seed): constrains, respect.
  - `design@knowledge-architect@changelogs-hold-no-citation`: constrains, respect.
  - `rejected@knowledge-architect@changelog-read-by-every-check`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@check@category-order-in-preamble`: constrains, respect.

## conforming-edit-grounding: which search grounds a conforming edit that writes a new argument

Members: 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow W1.

- **a. What it says.** Two conforming edits of the conversion slice wrote a new argument into a
  head, which `skill@knowledge-architect-planning@cutting-steps-and-slices` sends to the design
  skill: "An edit that must write what the head's argument does not hold, a missing argument, the
  constraint it takes from a goal, or a member or a citation its argument does not cover, is a
  decision: it goes to `skill@knowledge-architect-design`, and the step waits for it." The design
  skill's path starts its loop with a record search. The agents carrying the edits held no Workflow
  tool, ran no new search, and argued in the commit message that the slice's design audit, run
  moments before, had searched those heads; later review repairs did the same, each flagging a
  departure. The file names the cause two homes for one moment, and proposes one sentence in the
  conforming step: the design audit's search grounds such an edit, unless the edit writes into a
  subject the audit did not search (0 added, 0 removed; rival: a new search per edit).
- **b. Whether it still applies.** At `08c2804c`, the file's version, and on main,
  `path@agent-skills@content/skills/planning/SKILL.md` holds the quoted sentence in the conforming
  step of the section "Cutting the steps and the slices", unchanged but for the pointer that follows
  it. On main the design skill's loop step 1 runs the search "for a design question and for bounded
  work alike", by `design@agent-skills@record-searched-before-the-work`. It still applies.
- **c. Whether it is already recorded.** No entry records it. The verdict on
  `design@agent-skills@record-searched-before-the-work` is `check-reversal`: the head runs a second
  search "for a thread that opens on a subject the first work did not cover", and says "No verdict
  of the first search stands for the second", so the proposal narrows it. The verdict on
  `design@agent-skills@pre-harvest-conformance` is `respect`: "Each conforming edit is routed by the
  authority that settles it".
- **d. Its kind.** A defect of the text: unclear, one session, two edits and later repairs, each
  agent flagging the same departure, which shows the two texts give an agent without the workflow no
  move that satisfies both. It is not a lapse: the agents held no tool to run the search, and the
  searcher's description sends a session inside an agent to dispatch the steps by hand, which an
  agent without a dispatch tool cannot do; whether those agents held one is not established.
- **e. Its scope.** The installed planning and design skills, owned by `agent-skills`; it serves
  `goal@agents-work-without-drift`. The proposal reverses part of
  `design@agent-skills@record-searched-before-the-work`, which goes through
  `skill@knowledge-architect-decision-recording@reversal-check`.
- **f. A better fix.** The nearest rival is a new search per such edit, which the head now asks and
  which the agents could not run; the deciding fact between them is whether the audit's search,
  graded against the slice's `README.md` files, read the heads against the argument the edit adds,
  which the head's own reason, "an entry that bears only on the new subject may stand `unrelated`
  there", says it need not. Another rival is the edit carried by the session, which holds the tool,
  rather than by an agent. Those facts are a design discussion's; the proposal is not settled.
- **g. Its route.** A decision: `skill@knowledge-architect-design`; an issue now.
- **h. The proposal.** Open a `design` issue in `agent-skills`, as the edit file says.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: the proposal narrows `design@agent-skills@record-searched-before-the-work`, whose reason against reusing a first search's verdicts covers part of it, so the shape needs a design discussion, per `skill@knowledge-architect-retrospective-intake@what-to-establish` item g.

## design-home-past-one-read: a design home past one read, judged by words and by a session's read

Members: 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow W2.

- **a. What it says.** In the conversion slice, the code-split scout reported that the root design
  home could not be read whole, a read the harness refused by its token limit; the record search
  printed no notice, and the design audit followed the planning skill's record side, "Of the notices
  it prints, keep each one on the cluster of a design subject the harvest writes into", kept no
  split and opened an issue. The standing-state axis found that the issue described a fix that
  decides nothing, row 2 of `primer@met-outside-the-task`, and the split was done as a review
  repair. The file says two rules disagree: word bounds over clusters in
  `skill@knowledge-architect-planning@cutting-steps-and-slices`, and a session's read in
  `skill@knowledge-architect-decision-recording@current-design`, "one file, or a directory once the
  file is too long for a session to read whole in one pass". It proposes that the planning skill's
  record side point to that section for a design home past one read (0 added, 0 removed; rival: a
  worklist notice on file size, which measures words while the limit is tokens).
- **b. Whether it still applies.** At `08c2804c` and on main,
  `path@agent-skills@content/skills/decision-recording/SKILL.md`, section "The current design",
  holds the quoted sentence and the next one: "The directory shape changes no cluster of the record
  search, which a split of subjects below changes." The record side of the planning skill keeps the
  notices of subjects, per `design@agent-skills@record-split-found-by-a-command`. The text is as the
  file reads it.
- **c. Whether it is already recorded.** No entry records it. The verdict on
  `design@agent-skills@record-split-found-by-a-command` is `check-reversal`: it makes the notice the
  one finder of a subject to split at planning, and the proposal adds a second finder; `respect` on
  `design@agent-skills@subject-split-standard`, "a split met outside planned work is a fix in a
  commit of its own, per `primer@met-outside-the-task`, since it decides nothing", and on
  `design@agent-skills@splits-planned-before-work` and `design@agent-skills@code-split-scout`.
- **d. Its kind.** Not a contradiction: the two rules judge two different things, and the text says
  so. A subject's split changes the search's clusters and is found by the notice; a file's move to
  the directory shape changes no cluster, as the sentence quoted under b says, and is a move that
  decides nothing, which `design@agent-skills@subject-split-standard` routes as a fix of its own.
  The audit's choice to open an issue rather than make that move was a lapse, which the
  standing-state review caught and the branch repaired. One instance.
- **e. Its scope.** The installed planning and decision-recording skills, owned by `agent-skills`;
  no goal is strained.
- **f. A better fix.** The proposal delivers the file-length rule at planning as well; its nearest
  rival is no change, and the deciding fact is that the file's move decides nothing, so it needs no
  planning: whoever meets it makes it, as the review did. A notice on file size, the file's own
  rival, measures words where the limit met was a harness's token limit.
- **g. Its route.** Nothing.
- **h. The proposal.** No change, a lapse.

Default: no change, a lapse.
Outcome: decided by the session: no change, a lapse. Ground: `skill@knowledge-architect-decision-recording@current-design` states that the directory shape changes no cluster, so the subject's notice and the file's length judge different things, and the file's move is a fix met outside planned work, per `design@agent-skills@subject-split-standard`, which the review applied.

## citation-free-file-cannot-name-slug: a citation-free file cannot name a slug as data

Members: 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow C1.

- **a. What it says.** A released changelog entry announced that two installed sections took new
  slugs. In a file at the level `all` of the citation-free walk, the slug in backticks is refused as
  a span shaped as a reference, and written bare it is refused by the plain-word lint, as the
  session measured. The entry now says the section "takes a new slug, the one its heading carries in
  the skill as this version installs it". The file asks for a checked form naming a slug as data in
  a citation-free file, such as a quotation form that the plain-word lint and the level `all` both
  read as a name.
- **b. Whether it still applies.** On main, `design@check@citation-free-paths` holds: "At the level
  `all`, every span that parses as a reference is a finding, whether or not it resolves, and no span
  of the file is resolved.", and `design@check@plain-word-lint`: "A slug has no reason to be used as
  an ordinary word, and that is the only way the lint reports a wrong use reliably." The two
  refusals stand as the file measured them.
- **c. Whether it is already recorded.** The record decides it.
  `design@agent-skills@a-reference-claims-a-revisit`, verdict `respect`, has such text name an entry
  in words: "Its text names an entry or a section in words, as a Migration entry names an audit
  axis's section by its title", which the reported session did.
  `design@knowledge-architect@changelogs-hold-no-citation`, verdict `respect`: "A span that names
  something of the project is written in words". A new form would change the closed set of
  `principle@plain-text-is-no-repair`, "The set of exceptions is closed: each lets a finding clear
  without a checked form, so another one weakens the check, and is argued as a change of this
  principle", and the heads `design@agent-skills@plain-text-exceptions`,
  `design@check@plain-word-lint`, `design@check@quotation-read-by-no-id-lint` and
  `design@check@citation-free-paths`, each verdict `check-reversal`; the quotation form asked widens
  a quotation, which `design@check@quotation-read-by-no-id-lint` reads as someone else's words.
- **d. Its kind.** An observation: the session met the cost the record accepts, and the form the
  record gives, the section named in words, served the entry.
- **e. Its scope.** The checker, owned by `check`; it bears on
  `goal@documentation-has-a-structure-and-a-model`, whose quoted rule, "it says what it names, with
  one reading", a form for a slug as data would have to keep.
- **f. A better fix.** The nearest rival, the new form, changes a principle and four heads on one
  instance in which the rewording in words lost nothing the entry's reader needs: the reader finds
  the new slug in the installed skill the entry names. No change wins on that fact.
- **h. The proposal.** No change: already decided by
  `design@agent-skills@a-reference-claims-a-revisit` and
  `design@knowledge-architect@changelogs-hold-no-citation`, which the session followed.

Default: no change, already recorded.
Outcome: decided by the session: no change, already recorded. Ground: `design@agent-skills@a-reference-claims-a-revisit` and `design@knowledge-architect@changelogs-hold-no-citation` have citation-free text name an entry or a section in words, the session did so, and a new form would reopen the closed set of `principle@plain-text-is-no-repair` on one instance that lost nothing.

## changelog-shape-conversion-by-script: a changelog conversion verified by scripts

Members: 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow C2.

- **a. What it says.** The conversion of this repository's shared changelog into per-crate
  changelogs was verified by a 94-line script, its data in scratch, and re-taken by two reviewers
  with scripts of their own. The result "follows from the two trees and the grammar with no
  judgement". The file calls it one-time here and adds that any adopting project that converts meets
  it; it blames no text and names a missing command that pairs the entries of two shapes of a
  changelog.
- **b. Whether it still applies.** No command of `klarch` pairs two changelog shapes on main: the
  checker's changelog checks judge one file's shape, and `design@check@category-order-in-preamble`
  says "`check --fix` writes no byte of a crate's changelog, which is hand-written". No command was
  added for it.
- **c. Whether it is already recorded.** No entry records it. The verdicts are `respect` on
  `goal@tasks-a-tool-does-better-are-the-tool-s` and on `design@check@category-order-in-preamble`.
- **d. Its kind.** An observation: a one-time task carried by scripts.
- **e. Its scope.** `goal@tasks-a-tool-does-better-are-the-tool-s` sets the scope: it reaches "a
  task that recurs", and "A task each target project does once, such as the edits one version of
  knowledge-architect asks of its own files, is out of its reach, however many target projects do
  it." A conversion between two shapes of a changelog is done once per project, by the file's own
  account; it is out of the goal's reach, and so out of scope.
- **f. A better fix.** The nearest rival is the command; the deciding fact is the goal's sentence
  above. No change.
- **g. Its route.** Nothing.
- **h. The proposal.** No change, out of scope.

Default: no change, out of scope.
Outcome: decided by the session: no change, out of scope. Ground: a conversion between two changelog shapes is a task each project does once, which `goal@tasks-a-tool-does-better-are-the-tool-s` puts out of its reach "however many target projects do it".

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-script-or-hand. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## no-interaction-found: interaction sections that report none

Members in this file: I. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-files-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-primer-rule-absent. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## review-record-in-commit-message: a round's record bound to its last repair commit

Members in this file: W3. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C3. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.
