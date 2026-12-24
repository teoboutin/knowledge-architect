# Review: exposition teaching in `record.md` against earlier design and methods

Subject: the uncommitted change to `.knowledge-architect/handbook/methods/record.md`
(and its bundle twin `crates/methodology/src/handbook/bundle/record.md`) on branch
`engineering-knowledge`, compared with `cc62c95df`. The change replaces the section
"Write for a question a reader will bring" with "Explain an engineering problem and its
resolution" (concept table, starting points, three worked excerpts, "What should survive a
replacement?") and moves the remaining organisation advice under "Organise subjects for readers".

Perspective: knowledge integrity and fitness for purpose. The question is whether the new
teaching on how to explain a subject loses protections that earlier designs and methods gave,
or risks bringing back problems they were built to solve. Following the brief, I left syntax
and organisation out of scope.

## Working-tree snapshot

While I worked, the author kept editing the tree. When I started, only the two `record.md`
copies were modified. By the time I read the companion material, six more files had changed:
`crates/methodology/docs/design/project-knowledge.md` (new `##explaining-design`),
`crates/knowledge/docs/design/{project-knowledge,methodological-knowledge}.md`,
`crates/methodology/docs/grounding/workflow-experience.md`, both changelogs, and new plan
sections Q872–Q876 in `docs/plans/engineering-knowledge/recording.md`. I read those as they
stood at the time and treated them as context. If they change again, some notes below may
already be stale. I did not consult any parallel report.

## Summary of findings

| # | Kind | Finding | Confidence |
| --- | --- | --- | --- |
| 1 | Lost protection (moderate) | Accepted costs and compromises are no longer among the questions a writer is prompted with | High on the text, moderate on the consequence |
| 2 | Lost protection (moderate) | Rewriting an argued account into problem-first form has no fidelity check for its rival, measurement and qualifications | Moderate |
| 3 | Lost protection (low–moderate) | Titles are now tested only for findability. The test of whether a title misleads, and the removed "anticipate the answer" advice, have no recorded reason for their departure | High that it was dropped, uncertain that it matters |
| 4 | Reintroduction risk (low–moderate) | Keeping observations about a retired solution in the maintained record has no guidance on marking it as past. This was the purpose of the old "as if always so" rule | Moderate |
| 5 | Evidence hygiene (low) | The exemplar's trial is backed only by an uncommitted plan paragraph. The exemplar shows no reproduction procedure | High on the facts |
| 6 | Nit | The hook example teaches leaving a missing reason open without the nearby prompt to ask the owner while they are present | Low |

Lessons I checked that do survive: recovering the problem before retiring a solution;
distinguishing an unknown original reason from present grounds; not inventing a defect to
justify a capability; not prescribing fields or sections; slug stability under reversal; and
the "would losing this premise reopen the choice" test. Details under "What survives" below.

---

## 1. Accepted costs and compromises dropped out of the writer's prompts

**Evidence.**

- The agreed direction at the top of the plan (`docs/plans/engineering-knowledge/recording.md`,
  "Agreed direction" table) gives Limits as: "What remains uncertain, **which compromises did we
  accept**, and what could change the answer?" Reasoning includes "What made an attractive
  alternative unsuitable?"
- The new table in `record.md` ("What would help a reader understand the design?") gives
  Limits as: "What remains unresolved or uncertain? Which conditions could change the answer?"
  The compromise clause is gone. No other row asks what the chosen design sacrifices.
- At v0.12.0, `crates/agent-skills/fragments/head-ground.md` required a head to record the
  decision "with its costs and rivals in its body". The skill's unargued-approval section
  searched specifically for "its costs and its rivals".
- Sibling methods cover the idea only in part. `investigate.md` has a "Compromise" row as an
  *occasion to notice* a discovery. `design.md` covers preferences, ties and the strongest
  alternative, but not the cost the chosen solution accepts. `prose.md` deals with justifying
  a claimed cost such as "negligible overhead", not with recording a sacrifice. The "Conflict"
  starting point in the new table helps only when the writer chooses to *open* with a conflict.

**Inference.** A writer working from the new table can produce an account that explains the
problem, mechanism, resolution and why it beat rivals, yet never says what it gives up.
Example 1 shows this: the pool leaves a failed checkout behind and reports it, which is a
real operational cost, but the excerpt frames it only as a safety measure. Yet the cost is what a
maintainer replacing the solution most needs, because it tells them what a replacement could
improve. Without it they may treat a known sacrifice as an oversight, or remove it without
seeing the trade. This is the "improve without understanding why" failure the branch is meant
to prevent.

**Uncertainty.** Writers may supply costs from habit or from `design.md`. I have not checked
any subject actually written under the new text.

## 2. Rewriting an argued account into problem-first form has no fidelity check

**Evidence.**

- At v0.12.0, the decision-recording skill ended with: "re-read what you wrote against the
  head you replaced: **rewriting argued text is where fidelity gets lost.** If you cannot
  restate a rejected design as strongly as it was written, you have not understood it well
  enough to move it."
- The plan records a concrete loss of this kind. "Investigate before retiring" describes how
  the reason for delivering the primer before first use was lost even though an inventory test
  confirmed that every decision identifier survived.
- The current handbook has nothing equivalent for re-expressing an *existing* explanation.
  `record.md` says "On a change of meaning check the conclusions readers still draw" and "Look
  into history before losing a surprising constraint". `design.md` says "Trace a case through
  the replacement before retiring the explanation", but that concerns changing the *solution*,
  not rewriting its account. A search of `methods/` and `references/` for rewrit/fidelity/restate
  finds only the cleanup sentence in example 1 and an unrelated passage in `author.md`.
- The new section, especially its starting-point table and the advice to "Choose an opening that
  gives the reader a reason to follow the rest", invites rewriting existing heads. Long
  decision-statement entries such as `design@worktree-pool@take-resets-slot` and
  `design@git@index-file-variable-kept` are the obvious candidates. The exemplars are themselves
  such rewrites, and each drops material the source carries:
  - Example 2 versus `design@git@index-file-variable-kept`: the excerpt drops the measurement
    procedure (a hook printing `env | grep '^GIT_'`), the relative-path finding, the unmeasured
    Git 2.38 floor, and the ranking stated as the session's ("the session ranked a loud
    refusal … which no goal ranks").
  - Example 1 versus `take-resets-slot`: the excerpt drops the nearest rival ("keeps the
    earlier policy … loses to the release contract") and the check that tracked files match the
    commit. The plan's trial text says outright that it "leaves the exact checks to the
    implementation account".
  The excerpts are teaching material, so these omissions are fine *in the handbook*. The risk
  is that writers copy them as the model of a complete rewrite.

**Inference.** The branch's own migration work, and any consumer following the new teaching,
will re-express argued entries. The step that would catch a lost rival, a missing measurement
procedure or an owner ranking quietly turned into "reasoning" is the one the old skill had and
the new method does not. This is the most likely path for old problems to return.

**Uncertainty.** A review may catch these losses, as the knowledge role asks reviewers to look
for "missing reasons". A short cue near the examples, such as comparing with the account you
replace for its rivals, measurements and attributed rankings, may be enough. I propose no
specific repair.

## 3. Titles: findability kept, the misleading test and "anticipate the answer" gone

**Evidence.**

- `HEAD:record.md` said: "A useful title lets readers anticipate the answer." The working tree
  removes the sentence. The new text asks for "a title and opening they can recognise from the
  difficulty they face or the capability they want". Its outline test is: "Could someone
  scanning the outline recognise where their question is answered?"
- Two of the three exemplar titles are questions ("What can we discard after a checkout
  fails?", "Which tree should a pre-commit check examine?").
- At v0.12.0, `design@agent-skills@title-misleads-bar` held that a title misleads "when a
  session acting on the title alone would do what the body excludes", and that the same applies
  to slugs. `##nearest-rival-title-is-advice` gave, as advice only, that "a title false of the
  nearest rival it beat tells the reader most".
- The same records carry the counter-lesson: binding titles to completeness produced titles of
  51 and 54 words (commit c811787e, cited in `title-misleads-bar`). The new text rightly avoids
  that pressure ("A simple 'Limits' can work well …").
- The current handbook keeps the slug half ("Reconsider it if … it now implies a false answer")
  but has no equivalent of the title test. `grep -i mislead` across the handbook finds nothing
  on titles.
- The new design entry `design@methodology@explaining-design` says headings should "let someone
  scanning an outline anticipate the argument". `design@knowledge@design-subjects` and the plan
  argue for recognising the problem. Neither records why the earlier advice, a title that
  anticipates the *answer* or reads as the decision, was dropped, nor what it cost.

**Inference.** There are two separate losses.
(a) *Protective:* answer-shaped headings remain common, and the exemplars use them ("Keep the
original clock", "Failure can follow registration"). Nothing now asks whether someone acting on
the outline alone would go wrong, for instance a heading that states a rule more broadly than its
body argues. The findability test does not catch this.
(b) *Navigational:* the move from answer titles to question titles may be a sound trade. With
question titles, readers can find where a question is answered but must open the body to learn
the answer. That affects someone checking whether the design already decides X, and reviewers
comparing the outline with code. This is a design trade-off that should be recorded. I don't
claim it is a defect.

**Uncertainty.** I found no evidence of a reader actually misled by a heading under the new
regime. The v0.12.0 incidents concerned decision titles in a stricter format.

## 4. Observations about a retired solution: no guidance on marking them as past

**Evidence.**

- At v0.12.0, `fragments/head-shape.md` said a head is written "as if the design had always been
  so. Present tense, no dates, no 'formerly' … an opening that motivates a decision by describing
  the state before it belongs in the commit." The v0.12.0 issue
  `heads-bundling-decisions-recur-as-caught-slips` lists 18 caught slips against this rule and
  its companion rule.
- The new section deliberately departs from it. It invites a "Concrete failure" opening and
  says: "A report form that repeatedly elicited invalid combinations may be gone. The
  observations can still help … Preserve the conditions and any limits on the explanation where
  that person will look." The companion design entry (`methodological-knowledge.md`, "What is
  left when we retire the activity?") does this in the maintained record.
- That entry handles status well: "A free-form investigation has no relation field to repair".
  But `record.md` only teaches status-marking for alternatives ("Make its status clear to someone
  arriving through search", under "Keep the reasoning with the choice"). The new subsection does
  not link to it.

**Inference.** The old rule had a real purpose: a reader of the maintained record must not
mistake a past mechanism for a present one, and the record must not grow into a changelog. The
new teaching keeps the valuable part (the observation survives) but not that purpose. A writer
following "preserve the conditions" could keep "searchers filled a blank relation field" without
saying that the field no longer exists. A later reader might then "repair" a form that is gone,
or assume a constraint still holds. The old rule should not come back, since it pushed evidence
out of reach. A sentence such as "say what is gone and what is current" would preserve the
purpose.

## 5. The exemplar's trial depends on a temporary plan paragraph and shows no procedure

**Evidence.**

- Example 2 states: "In a trial with Git 2.53.0 … the pre-commit hook saw the edit through the
  index named by `GIT_INDEX_FILE`. With that variable removed, it saw the previous content."
- The source the plan first cites, commit 9be9bdb00, measured only the *values* of the
  environment variables (`env | grep '^GIT_'`). It did not measure the content seen with the
  variable removed. That the old index "still holds what was staged before" was an inference
  in 9be9bdb00 and in `design@git@index-file-variable-kept`.
- `crates/testing/tests/binary.rs` (around lines 1840–1880) establishes that the hook passes or
  refuses the tree `commit -a` records through the variable. It does not test removing the variable.
- The new plan section "What the exposition examples teach" (uncommitted) reports a fresh trial:
  `git show :tracked` read the new content, and the old content with `GIT_INDEX_FILE` dropped. So
  the exemplar's claim *is* backed, but only by a working-plan paragraph that the plan's own
  retirement guidance will remove or archive. The maintained entry still records only the
  environment-printing measurement. I could not check the session's trial against its transcript.
- `record.md` itself says "Unusual flags needed to reproduce a measurement can be essential",
  yet the exemplar, offered as a model maintained account, gives a version and no reproduction.

**Inference.** This is low severity because it is a teaching excerpt. Harvesting the trial into
`design@git@index-file-variable-kept`, with its procedure, would strengthen that entry too: it
would turn an inference into an observation.

## 6. Nit: "leave the missing reason open" without "ask while you can"

Example 2's lesson ("If you have only an earlier request for the capability, preserve its scope
and leave the missing reason open") is sound for a historical record. The source, commit
9be9bdb00, describes an owner *ruling* ("The owner ruled that `check --staged` be usable as a
pre-commit hook"), and calling it "an earlier request" slightly softens what the owner did.
`design.md` says "Ask which reason actually mattered while the people who weighed it are
present". Here the owner is present and
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` is open. A reader of
`record.md` alone may take "leave it open" as the whole answer.

---

## What survives (checked, no finding)

- **Recovering the problem before retiring a solution** (`principle:recover-the-problem`, the
  primer incident): kept in `record.md` ("Imagine removing the solution. What would return? …
  Which difficulties would leave with the old approach?"), in `design.md` ("Trace a case through
  the replacement…") and in `author.md`.
- **Unknown original motivation versus present grounds; no invented justification:** "If the
  original reason for a choice is unknown, say so" (record.md, "Choose a home"); `design.md`
  "If nobody weighed the alternatives, say so"; the hook example. Note that the plan's warning
  "A convincing explanation invented afterwards can misdirect" is no longer next to the concept
  table, which may matter for finding 1 and the Reasoning row.
- **No prescribed sections or fields:** "They prescribe neither fields nor a reading order", in
  line with `design@knowledge@design-subjects` "What a title can hide" (which warns that a
  prescribed Alternatives section invites invention). The capability example guards against
  inventing a defect, as `explaining-design` intends.
- **Observed versus suspected:** stated again in the new section ("Distinguish what you observed
  from what you suspect. A useful explanation can leave the root cause open").
- **Premise-reliance test** (v0.12.0 "if this premise turned false, would the decision have to
  be argued again?"): kept as the Limits row and the "Relies on" guidance.
- **Over-recording trivial choices:** the new section does not encourage it.
- **Worked example 1 accuracy:** checked against commits 1a88eac7c and 1e0271968,
  `design@worktree-pool@take-resets-slot` and `crates/worktree-pool/src/unrecorded.rs`. The
  excerpt is faithful. In the actual history the retry was the pool's own retry after `prune`,
  which "Retrying a failed checkout" covers adequately. The excerpt also preserves a
  second-order lesson from history: the first repair (1a88eac7c) removed the worktree, and that
  removal itself could destroy hook-made work (1e0271968).
- **Worked example 2 accuracy:** consistent with `design@check@staged-tree-source`,
  `design@git@repository-variables-dropped` and `index-file-variable-kept`, subject to finding 5.
- **Executable guidance:** the checker still requires an internal heading in each design subject
  (`crates/check/src/check/registers/finding.rs`, "a design subject has no internal heading").
  The new teaching on headings that name distinctions complements this check rather than
  conflicting with it. The bundle and the self-hosted copy differ only in templating and `%%`
  annotations. All annotation targets resolve in the snapshot I read, including
  `design@methodology@explaining-design`, which was missing when I started and appeared during
  the review.

## Side observation (delivery, out of focus)

`record.md` grew from 1,727 to 2,885 words. AGENTS.md requires reading it before any change. Most
of the addition matters only when writing or revising a design subject. The plan already treats
delivery as open ("Keep the current delivery until those responsibilities have a home"), so I note
this only as context for v0.12.0's `goal@only-needed-instructions` lesson.

## Coverage and limits

Read in full: working-tree `record.md` and its diff against HEAD; the bundle diff; the
`cc62c95df` plan section; plan sections "Agreed direction" through "Investigate before retiring"
and Q860–Q876; v0.12.0 `decision-recording` SKILL.md and fragments `head-shape`, `head-ground`,
`reading-a-ground`; v0.12.0 design entries `title-misleads-bar` and
`nearest-rival-title-is-advice`; v0.12.0 issue `heads-bundling-decisions-recur-as-caught-slips`;
current `review.md` and the knowledge role; `design.md` (most of it); relevant parts of
`investigate.md`, `prose.md` and `author.md`; `design@knowledge@design-subjects`; methodology
`explaining-design` and `recognise-valuable-knowledge`; the worktree-pool and git entries used by
the exemplars; commits 1a88eac7c, 1e0271968, 9be9bdb00 and 5f883f650 (messages); the hook test in
`binary.rs`.

Not covered: v0.12.0 fragments `losing-alternatives`, `three-homes`, `subject-split` and
`head-writing` (only referred to); versions other than v0.12.0; the full `author.md` and
`foundations.md`; any session transcript, including the trial reported in Q872–Q876; any subject
actually written under the new teaching, so findings 1–4 describe risks rather than observed
failures; consumer projects. I ran no gates and no checker, as the brief asked.
