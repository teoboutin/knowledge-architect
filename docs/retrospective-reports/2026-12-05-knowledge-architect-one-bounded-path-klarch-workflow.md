# 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source. The main commit at the start of the work was `v0.11.0-72-g1011661d`, on branch `bounded-path-by-scope`, with a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@staged-check-before-each-commit`: constrains, respect.
  - `design@check@installed-files-compared-by-bytes` (seed): constrains, respect.
  - `design@check@only-check-compares-installed-files`: constrains, respect.
  - `design@check@staged-check-semantics`: constrains, respect.
  - `issue@check@a-staged-check-compares-installed-files-with-unstaged-shipped-text` (pull-in): touches, none.
  - `design@knowledge-architect@install-beside-the-installed-file-check`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.

## staged-check-installed-copies: `check --staged` compares the installed copies with the working tree's shipped text

Members: 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow C2.

- **a. What it says.** `cargo klarch check --staged` reports the installed copies as differing from
  the shipped text while source edits sit unstaged, since it builds the expected text from the
  working tree; an implementing agent met it on each step that edited the installed text's source.
  The file says the issue of the check Component carries it, and proposes building the expected text
  from the staged tree.
- **c. Whether it is already recorded.** Yes:
  `issue@check@a-staged-check-compares-installed-files-with-unstaged-shipped-text` (`touches`), a
  defect holding the reproduction and six earlier instances, and naming three ways to close it, the
  file's among them. Its frame is `design@check@staged-check-semantics`, "as on a clean checkout of
  the staged tree" (`constrains`, `respect`), with
  `design@check@only-check-compares-installed-files`,
  `design@check@installed-files-compared-by-bytes`,
  `design@knowledge-architect@install-beside-the-installed-file-check` and
  `design@agent-skills@staged-check-before-each-commit` (`constrains`, `respect`). Per
  `instructions@repository-skills`, an item recorded here is no finding of a workflow file.
- **h. The proposal.** Add the instance to the entry, as its earlier instances were added, with the
  file's stem and its version, `v0.11.0-72`. Held by the session.

Default: open an issue, the instance added to the entry.
Outcome: decided by the session: open an issue, the instance added to `issue@check@a-staged-check-compares-installed-files-with-unstaged-shipped-text`. Ground: the entry records the defect and the repair the file proposes; a further instance is evidence for its fix and needs no new entry.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-scripted. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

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

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-work. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## quotation-check-punctuation: quotations cut beside punctuation refused, and repaired by script

Members in this file: C3. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.

## seed-review-misses-outside-selection: entries outside the selection that the seed review did not pull in

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow.
