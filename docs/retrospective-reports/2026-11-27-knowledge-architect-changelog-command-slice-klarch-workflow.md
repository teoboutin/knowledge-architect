# 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow

- **Received file**: 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: main at `v0.10.0-424-g863ad964` when the work began, branch `changelog-command`, a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@check@category-order-in-preamble`: constrains, respect.
  - `design@knowledge-architect@model-crate`: constrains, respect.
  - `design@model@preamble-values-hold-no-line-break` (seed): constrains, respect.
  - `design@model@a-wrong-declaration-is-a-finding`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `design@agent-skills@retrospective-asks-about-missed-entries`: constrains, respect.
  - `design@query@record-is-every-register-entry`: constrains, respect.
  - `goal@records-reach-their-reader`: constrains, respect.

## manifest-value-line-break: a manifest value holding a line break wrote a line into every preamble

Members: 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow C2.

- **a. What it says.** A `[changelog]` value `assembled-url` or `assembled` holding a line break
  passed the manifest's resolution in phase 1 and made every crate's required preamble hold an extra
  line, which the preamble check accepted and a consumer reading the file by its shape reads wrong.
  The file proposes that the resolution refuse a line break in every value written into a generated
  text, and says the defect was recorded in this repository as an issue of the model.
- **b. Whether it still applies.** It is repaired. The commit 23288cc6, "[model] `[changelog]`
  values the preamble writes refuse a line break", described as `v0.11.0-271-g23288cc6`, descends
  from the file's version, `v0.10.0-424-g863ad964`, and wrote
  `design@model@preamble-values-hold-no-line-break`: "Every `[changelog]` value a preamble writes is
  refused where it holds a line break"; 34f30c55, "[model] A lone carriage return in a preamble
  value is refused on CommonMark's ground, and tested", extends it to a lone carriage return. The
  search's verdict on that head is `respect`, and reads it the same way.
- **h. The proposal.** No change: already repaired, by 23288cc6 and 34f30c55.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired. Ground: 23288cc6 and 34f30c55, on main after the file's version, refuse a line break and a lone carriage return in every `[changelog]` value a preamble writes, per `design@model@preamble-values-hold-no-line-break`.

## search-reads-entries-only: text that bore on the work and is no register entry

Members: 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow S-missed-entry,
2026-12-01-knowledge-architect-what-becomes-an-ask-klarch-workflow S-missed-entry,
2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow S-missed-entry.

- **a. What it says.** Three answers to the retrospective's question on missed entries report no
  missed register entry, and name text outside every entry that bore on the work.
  2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow: "A definition in the
  goals' glossary, which is no register entry, bore on two heads and was found only by the
  design-conformance review"; its answer on the primer names it, a reading put to the owner rested
  on "a premise the goals' own glossary defeated, a definition of "a tool"".
  2026-12-01-knowledge-architect-what-becomes-an-ask-klarch-workflow: a sentence of the installed
  development skill, "Run the project's one gates command [...]", which "is no entry. The search
  reads entries, and the session's own grep of the installed text looked for the literal
  `cargo x gates` and missed it."
  2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow: reading lists in the
  installed text that the move of decisions into a new home had not reached, "texts, not register
  entries". No file proposes a fix.

- **b. Whether it still applies.** For the glossary: at v0.10.0-424-g863ad964 and on main,
  `register@goal` holds the definitions, "**a tool**: a program, a
  command or a library function that runs without an agent's judgement" among them, and no goal:
  `grep -c '^## ' docs/goals/*.md` gives 0 for the README and 2 to 6 for each of the six files that
  hold the goals. `design@query@goal-context-once` gives the goal agents each goals file's group
  "with its file's text above its first goal", and `path@query@src/graph.rs` builds that text with
  `above_line` over the goal's own file, so the README's text reaches no goal agent. Measured on
  main at v0.11.0-412-g5c7aed39:
  `cargo klarch worklist --out <dir> --work <a one-word file> --component query` wrote six goals
  groups into one agent, each headed "The goals file above its first goal" with the title and first
  paragraph of its own file, and `grep -rl 'a tool\*\*: a program' <dir>` found no file. The
  installed goal-setting skill places those definitions there: "The head of the root's goals home,
  in a directory its `README.md`, states what the project is for as a whole [...] It also holds the
  definitions its goals share" (`skill@knowledge-architect-goal-setting@goal-entry-shape`). For
  agent-facing text: `design@query@record-is-every-register-entry` still reads "Agent-facing text is
  no part of it either".

- **c. Whether it is already recorded.** The two answers on agent-facing text are recorded:
  `design@query@record-is-every-register-entry`, graded `constrains, respect`, keeps agent-facing
  text out of the record on its argument that "a decision stated by one text of it earns no head
  under entry test 2", and that the installed text cites no entry, so in an adopting project it
  would add nodes with no edges; `design@agent-skills@retrospective-asks-about-missed-entries` asks
  of register entries. The glossary is recorded by nothing: no issue names the goals home's README
  or its definitions
  (`grep -rln -i 'glossary\|first goal' crates/*/docs/open-issues docs/open-issues` finds none on
  it), and the search returned no verdict on it.

- **d. Its kind.** The two answers on agent-facing text are observations of a decided boundary. The
  glossary answer shows a defect of the checker, provable by reading and by the measurement in item
  b: a goal agent grades the goals of a directory home without the definitions the home's README
  holds for them, which the installed goal-setting skill puts there, so a goal's word that a
  definition narrows, such as "a tool", reaches the grading in its common sense. Whether the goal
  agent would have graded the reported case otherwise with the definition is not established.

- **e. Its scope.** `goal@records-reach-their-reader`, which the search graded `constrains`, and
  `design@query@goal-context-once`, whose words name a goals file's text above its first goal and do
  not say what a directory home's README gives. The owner of the fix is the `query` Component,
  `path@query@src/graph.rs`, under `skill@klarch-development`. It reverses no head: the README's
  text added beside each file's text keeps every goal graded whole once, the decision of that head,
  and adds to what the agent reads beside it. It does widen the statement of
  `design@query@goal-context-once`, "each group with its file's text above its first goal", which
  the issue's branch rewords, a change of a head's statement that goes through
  `skill@knowledge-architect-design` there, per `primer@design-heads`; opening the issue changes no
  head, so this intake runs no second search for it.

- **f. A better fix.** Rivals: no change, the definitions left to the reviews that found this one;
  the README's text given above each goals group, which over this repository's six goals files
  repeats 589 words (`wc -w docs/goals/README.md`) six times in one agent; the README's text given
  once per goal agent; or the definitions moved into each goals file, which the installed skill's
  single place for shared definitions rules out. The deciding facts: the miss is provable and the
  reviews met it only after a reading had been put to the owner; the choice between per group and
  once per agent changes the word count against `design@query@worklist-bound-is-40000-words`, a
  shape of the goal agents' input that the issue's work decides with a test over a mock project
  whose goals home is a directory. So an issue of kind `defect` in `query`, not an edit in this
  intake.

- **g. Its route.** An issue: the change is to the Rust source, under `skill@klarch-development`, on
  a branch of its own.

- **h. The proposal.** Open `issue@query@the-goals-home-s-readme-reaches-no-goal-agent` in
  `register@query@issue`, the whole entry in the edits file of this subject; no change for the two
  answers on agent-facing text, which `design@query@record-is-every-register-entry` decides.

Default: open an issue: a defect of `query` on the goals home's README reaching no goal agent; no change for the agent-facing text.
Outcome: decided by the session: open an issue: `issue@query@the-goals-home-s-readme-reaches-no-goal-agent`, kind `defect`, in query; no change for the two answers on agent-facing text, recorded by `design@query@record-is-every-register-entry`. Ground: the measurement of item b shows the definitions that `skill@knowledge-architect-goal-setting@goal-entry-shape` places in a directory home's README reach no goal agent of `design@query@goal-context-once`; the fix is Rust with a choice of shape, so a branch of its own.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-mechanical. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## report-file-redirect-for-every-dispatch: the shell write of a report file reaches reviewers only

Members in this file: S-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## head-split-review-cascade: a repair that splits a head owes a re-review whose own split owes another

Members in this file: W2. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## code-repair-not-re-reviewed: a review repair that changes code is read by no code axis again

Members in this file: W1, S-tool-set-up. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-changelog-checks-slice.
