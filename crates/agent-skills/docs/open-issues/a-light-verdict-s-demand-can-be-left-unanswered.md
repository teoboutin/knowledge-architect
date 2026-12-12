---
kind: design
---
# A demand a light verdict of the record search makes on the work can be left unanswered, and no check reports it

## Summary

A light verdict, `constrains` or `touches` with the action `respect` or `none`, can carry in its
reason a demand on the work, such as a head it owes or an entry it must cite. A session that reads
only the light lines it picks leaves such a demand unanswered, and no check reports it. On one branch
17 of 144 light verdicts were unanswered, and the review before the merge is what found them.

## Details

### What

The instance: the search of the work that removes what the tests left in the temporary directory,
on the branch that added the lint on `std::env::temp_dir`.
Its 7 verdict files held 275 light lines, 144 distinct entries with one verdict each: 114
`constrains, respect`, 15 `constrains, none`, 10 `touches, respect` and 5 `touches, none`. The session
read the act verdicts and the light lines it picked by name, told the owner that it had gone through
the list, read the lines nearest the work, and that the design kept within them, and built the work. At the review, the
design-conformance reviewer read the light lines that carry an action and reported demands left
unanswered; an agent then compared all 144 with the branch's diff and messages, and judged 17
unanswered, 94 answered and 33 with no demand. Most of the 17 had been met by the review's axes too.
The message of the commit "[knowledge-architect] The entries of this branch's records are brought to
what the review found, and two defects of `mutate` are opened" records the pass and the repairs.

Three of the 17:

- `design@agent-skills@a-head-is-owed-by-an-entry-test`, `constrains, respect`, whose reason ends on
  a demand: "so the guard passes test 2 and earns a head; the draft names no head". The work was
  built with no head.
- `issue@model@a-rust-item-named-in-prose-has-no-checked-form`, `touches, respect`, quoting "a site
  naming a Rust item in prose cites it". Two entries the branch opened named Rust items and did not
  cite it.
- `design@model@unportable-names-refused`, `constrains, none`, whose reason named tests of the
  `git` Component, among others, that the draft's list of blockers omitted. The entry the branch opened
  listed none of `git`.

What reads a light verdict, and where each reading stops:

- **The session**, which `design@agent-skills@session-acts-on-the-verdicts` has check each light
  line, its quotation and its reason, and whose design skill has the round after the search state the
  outcome of each verdict other than `unrelated`. A statement that the design respects the rest
  leaves no trace of the lines that were read.
- **`klarch worklist --verify`**, which judges the searchers' reports, never what the work did with
  them.
- **The generated lines** the commit message carries, per
  `design@agent-skills@search-record-kept-per-occasion`: verdict and action, with no reason, so a
  demand does not show there, and an answered line and an unanswered one read the same.
- **The design-conformance reviewer**, per
  `design@agent-skills@verdicts-reach-the-conformance-review`: from the message it runs `show` on no
  entry whose verdict is `constrains`, so it meets those demands only where the verdict files still
  stand and its brief names their directory, as here.

A second and a third instance, in two other pieces of work, from the intake of twenty retrospective
files, both of this repository and of 2026-11-25. W2 of
2026-11-25-knowledge-architect-intake-items-divided-klarch-workflow: the session read about 230
light lines whole and left two demands unanswered, the meaning of a verdict's actions and the second
search for a fix on a new subject, which the design-conformance and self-consistency reviewers
found. W3 of 2026-11-25-knowledge-architect-windows-and-macos-gates-klarch-workflow: of 329
verdicts, the session read the act verdicts and the first lines of the light ones, and told the owner
the rest asked only that the design stay within a head; the spec's design-conformance reviewer
reported seven groups unanswered, and five verdicts on one point that changed a shape. That file
proposes that the design skill's round state the outcome of the act verdicts, and the plan document
or the commit carry the light ones, which narrows `design@agent-skills@session-acts-on-the-verdicts`;
another candidate is the lead below, an agent given the light lines with the work's diff.

A fourth instance, the design audit of slice 2 of the milestone on per-crate changelogs, the slice
that created `cargo-reader`: its search
gave `issue@model@a-rust-item-named-in-prose-has-no-checked-form` the verdict `touches, respect`,
with the reason that the harvest's heads name the new crate's functions in prose and so cite it. The
session read the act verdicts and the light lines' actions, not their reasons, and the two heads of
`register@cargo-reader@design` the work wrote named five Rust items without the citation; the
design-conformance reviewer of the review before the merge found it, and a repair of that review
added the citations. It is the same verdict the first instance quotes, on another entry of the same
kind, a head that names an item of the library.

Six more instances, from the intake of seventy-nine retrospective files, each in a piece of work of
its own, each found by a review or not at all before it:

- 2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow, W2, knowledge-architect
  built from main at `v0.10.0-401-gedf879ce`: the search graded
  the `rejected` entry on Cargo read by a module of the model `constrains, respect`, and the slice
  put Cargo's publish rule and its workspace search into the model, the crate that entry kept
  Cargo's formats out of. The code-split scout and the decision-record reviewer raised the point; only the transcript
  reviewer, last, found that it had no outcome.
- 2026-11-27-thaum-cost-parts-klarch-workflow, W6, in a project that pins the checker at `0.10.0`:
  a design head of the project, `constrains, respect`, one of 301 fit lines in the audit's commit
  message and named in no step's brief; an implementer broke it, and an adversarial reviewer of the review before the merge found it, graded critical. The file
  proposes that the design-conformance reviewer of that review also read the audit's `constrains`
  lines with `respect` against the diff, one instruction added; its nearest rival, the session
  copying the `respect` lines into each step's brief, lost on the size, a few of the 301 lines per
  step.
- 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow, a standing answer, built from main
  at `v0.10.0-540-gf8c0066b`: the rule that a crate's registry page restates no contract, returned
  with a demand on the work, was left unanswered until the design-conformance review.
- 2026-12-02-thaum-invariant-checks-slice-2-klarch-workflow, a standing answer, pinned at `0.10.0`:
  an entry graded `constrains` had its outcome stated in a fit row of the plan document on a false
  premise; point 2 of `skill@knowledge-architect-plan-execution@working-a-slice` treats a fit row as read,
  so the audit did not read it again, and the review before the merge caught it.
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow, W2, built from
  main at `v0.11.0-190-g2c3e6b7a`: `design@agent-skills@losing-shape-test`, `constrains, respect`,
  whose reason ends "a removed head with nothing built in its place would need a head of absence to
  cite any entry it earns"; neither the session nor the implementer answered it, and the routing and
  decision-record reviewers found the head the work owed. The second instance in which the demand
  is a head.
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow, a standing answer,
  built from main at `v0.11.0-385-gb10326fb`: `design@git@failed-git-is-an-error`, `respect`, with
  the searcher's warning of a third invocation that degrades; the session did not act on the
  warning, and the design-conformance reviewer found it.

### Why it matters

A demand left unanswered is found after the work is built, where it costs rework, or is not found. It
strains `design@agent-skills@session-acts-on-the-verdicts` and the premise of
`design@query@verdicts-split-by-action`, that a light verdict asks the work only
to keep within the sentence it quotes, against `goal@agents-work-without-drift`.

### What would close it

The design discussion of the re-entry point, deciding where a demand that a light verdict makes is
carried and what shows its answer, or that nothing more is needed, with the reason. The instances
above, in ten pieces of work, are the recurrence that
`skill@knowledge-architect-agent-configuration@admission-standard` asks of a lapse before it moves
an instruction, so that discussion is due, on a branch of its own; the proposal of the thaum
cost-parts file is one shape it weighs.

### Suspected mechanism

A `constrains` or `touches` verdict admits no action but `respect` and `none`, per
`design@agent-skills@verdict-report`, so a demand for something the work must add sits only in the
reason of one line among many, and no later text states, line by line, whether it was answered. Not
established.

### Re-entry point

The next design discussion that changes which verdicts and actions a searcher gives, how the session
acts on the verdicts, or which verdicts the design-conformance reviewer judges.

### Leads

- The same line read again: `rejected@query@light-lines-without-reason` records three verdicts graded
  light that bore on a design and that the session let through, where the lines held no reason. Here
  they held it.
- `rejected@agent-skills@verdicts-verified-in-the-workflow` rests in part on "the session still reads
  every light line to keep the work within it", which this instance shows can be false.
- What found the 17 was one agent given the 144 deduplicated lines, the diff and the messages, after
  the work was built.
- The sentence of step 1 of `skill@knowledge-architect-design@discussion-loop`, "The round after
  the search states the outcome of each verdict other than `unrelated`", is read two ways: one line
  per verdict, or one statement for the light verdicts the design respects. W1 of
  2026-12-05-knowledge-architect-thread-decisions-at-closure-klarch-workflow: a search of 118
  verdicts other than `unrelated`, 112 light; the session stated the 6 act verdicts one by one and
  the 112 light ones in one sentence, "the design respects each", and no review reported it. That
  file proposes the round state the act verdicts one by one and the respected light verdicts
  together, a light verdict whose demand the design does not meet stated alone: the shape whose
  cost the first instance above measured, unless the discussion also decides what shows a demand's
  answer.
