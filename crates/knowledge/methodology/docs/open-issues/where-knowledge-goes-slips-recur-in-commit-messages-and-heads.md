---
kind: question
---
# Which reference mistakes still cost an amendment or mislead readers?

Separate references refused after committing from omissions that leave
the checker passing. The former cost a repair. The latter can hide a
dependency or leave an unsupported claim in the record. Check which of
the earlier forms still need to be written and whether contributors
can find the current forms when composing a message.

The examples below concern the old installation. References in excerpts
are paraphrased. For exact wording find this filename in the former
agent-skills issue register before migration. The reports explain
why people looked into this question. They cannot establish that the
problem persists or that moving the instruction would solve it.
See `design@knowledge@interpreting-reports`.

## Historical observations and hypotheses

The instruction, among others of the section: the forms of a reference, a path reference and a name
of a removed entry; a plan item cited only inside its plan document; a directive restated only when
no longer than a pointer; and a reference wherever the text would be revisited if its entry changed.
Most lines are references written bare in a commit message, which `cargo klarch commits` refuses
after the commit; others are restatements, missing citations in heads, and statements written
outside their home. The section is delivered by the primer, read at the session's start.

The instances, one per line of a received workflow file of the intake of seventy-nine retrospective
files of 2026-11-26 to 2026-12-07, as its stem and the version it names. The files no older than the
last change of where the instruction is delivered, the commit "[agent-skills, check, model, create,
testing, knowledge-architect, plans] Repair of the review of the local instruction file: the escape
limited to a path of this project, the local-file head split, the audit's outcomes and the check's
requirement recorded, and the slot measurement moved into its spec", carry what their line says:

- 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow,
  v0.10.0-444-g08c2804c
- 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow, v0.10.0-540-gf8c0066b
- 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow, v0.10.0-536-gdeac2f29
- 2026-12-01-ventus-protocol-slice-2-klarch-workflow, 0.11.0
- 2026-12-01-ventus-protocol-slice-2-klarch-workflow, 0.11.0
- 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow, v0.11.0
- 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow, 0.11.0
- 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow, 0.11.0
- 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow, 0.11.0
- 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow, v0.11.0-30-g3e0f52ab
- 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow, v0.11.0-100-gf41dbfb6
- 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow, v0.11.0-100-gf41dbfb6
- 2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow, v0.11.0-187-gcde217a8:
  references written bare in a commit message, a path of another project in plain text, a comment
  arguing from two heads without citing them
- 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow, v0.11.0-108-g9130c092
- 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow, v0.11.0-72-g1011661d
- 2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow, v0.11.0-169-gd97939b3: bare slugs
  and a reference with the wrong anchor in a commit message
- 2026-12-05-knowledge-architect-thread-decisions-at-closure-klarch-workflow, v0.11.0-96-g84c64c6e
- 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow, 0.11.0
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow,
  v0.11.0-190-g2c3e6b7a: a repair message cited two of a milestone's arguments by item reference
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow,
  v0.11.0-190-g2c3e6b7a: a commit subject wrote a milestone's id as a plain word
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow,
  v0.11.0-190-g2c3e6b7a: a work order written in an issue and the plan instead of the roadmap, and a
  fact of the owner's machine in a committed plan
- 2026-12-06-knowledge-architect-four-small-issues-klarch-workflow, v0.11.0-270-g1891a458: an
  unanchored path and a bare slug in a commit message
- 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow, v0.11.0-182-g62bdf2a9: bare slugs
  and a plan item cited outside its plan in a message
- 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow, v0.11.0-385-gb10326fb:
  bare slugs and an unanchored path in commit messages
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, v0.11.0-316-g69d42514: a
  removed entry written by bare slug in a commit message whose first parent holds it, twice
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, v0.11.0-316-g69d42514: a
  plan item cited from outside its plan in commit messages, twice
- 2026-12-06-knowledge-architect-scout-units-klarch-workflow, v0.11.0-390-g65a3caa8: a head argued
  from three decisions it did not cite
- 2026-12-06-knowledge-architect-scout-units-klarch-workflow, v0.11.0-390-g65a3caa8: bare slugs and
  paths in commit messages, three times
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow,
  v0.11.0-385-gb10326fb: a design head did not name the decision of another Component its new member
  depends on
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow,
  v0.11.0-385-gb10326fb: a bare path and the bare slug of an entry its first parent held, in a
  commit message

Other reports predate that change in delivery.

The suspected mechanism, in one sentence: the forms are read at the session's start and needed at
each commit message, which the writer composes from memory of the work and `commits` judges only
after the commit exists, the moment
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
records for the claim check.

Re-entry point: the design discussion of
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`,
since a delivery at the commit may serve the reference forms too; the slips in heads and plans, a
missing citation or a statement outside its home, take a discussion of their own under
skill “knowledge-architect-design”, raised by the next change to where the primer's section is
delivered, or the owner's word. The restatement slips are judged under the rule of
decision “restatement-size-test” as it now reads, which no instance above was written
under.

Source: the answers on caught slips of the files above, routed here, in place of
the former issue “caught-slips-are-tallied-by-instruction”, by the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07, per
decision “caught-slips-named-by-instruction”.
