# Planning, implementation and tool responses in the Methodology design

This report accompanies four draft files that mirror
crates/knowledge/methodology/docs/design. The baseline is c6fd598d4, the tip
of implementation-gaps. The four source files are identical there and at
9a641292c on knowledge-migration, so the drafts apply to either.

Q numbers refer to numbered questions in the owner discussion, which is kept
locally. Older paths are written as `REVISION:path`. **Inference** marks my
reasoning.

## What the drafts change

| File | Extent |
| --- | --- |
| tool-responses.md | Both subjects rewritten. Neither had internal headings. |
| planning-and-implementation/verification-and-builds.md | Four subjects without headings rewritten. Three sections added to `testing-sensitivity`. Small additions to `adverse-conditions` and `test-resources`. |
| planning-and-implementation/components-and-consumer-interfaces.md | One recovered section, a new opening and a section on wider promises. Most other text is kept. |
| planning-and-implementation/planning-and-implementation.md | `session-carries-its-own-work` rewritten. Short additions to five other subjects. The rest is kept word for word because it already explains its reasons. |

Every subject identifier is kept, so no redirect is needed. No citation in the
baseline was dropped.

**No implementation gap was added.** I found no agreed behaviour in this scope
that the software lacks. The agreed Model function belongs to
`design@knowledge@validity-for-exploration`, which already carries the mark.
The draft of `function-boundaries` points there as an example of two callers
sharing one answer, and says the commands do not all share it yet.

**Checks.** I compared subject identifiers with the baseline, confirmed that
every subject has an internal heading and searched the current tree for each
cited identifier. I did not run `cargo klarch check` on the drafts, because
that needs them in a checkout. Run it when integrating.

## Corrections to the current text

### The byte limit was never a measured boundary

The record says the 14,800-byte allowance “follows an earlier transport trial”.
Two trials have been merged. The transport trial delivered 8 and 30 KB samples
whole by every route and lost text at 120 KB. The 14,800 figure came from a
separate trial of how many records to deliver, where it was described as a
conservative content budget. See
b6ce331ed^:docs/plans/milestones/executable-methodology/transcripts/2.txt:3838
and `grounding@methodology@workflow-probes`. The token figure came from a
proposed range of 4,000 to 6,000. The draft calls both cautious choices.

### The two limits nearly coincide for English

From crates/knowledge/methodology/src/delivery.rs, 14,800 ASCII bytes estimate
to 4,934 tokens, just under 5,000. The token limit therefore matters only for
text with other characters. The current text does not say this.

### MCP callers cannot lower the limits

The record says callers can lower either limit. That holds for the library.
crates/cli/src/cli/workflow/server.rs passes the defaults and has no setting.
The same file sends each page twice, as structured content and as serialised
text. How many copies a given client shows its model is unknown.

### Advice on optimisation no longer reaches adopters

`workspace-opt-level-measured` reads as shipped advice. It was at v0.12.0, and
the executable guidance still carried it. The last mention outside this
repository's own configuration left in 5f883f650. The handbook has none today
and I found no recorded decision to drop it. The draft says so.

### Documentation lints are no longer something our review relies on

The identifier `documentation-lints-asked-where-the-review-relies` and the
warning about “a reviewer relying on them” describe the v0.12.0 method. No
current role mentions these lints. The draft keeps the finding about where
lints report and presents the choice as the project's own.

## Old test comments, Q1358 to Q1369

The parent design already holds the general lesson in
`design@knowledge@experience-into-guidance`. The draft adds only what concerns
tests, under “What should outlive the experiment?”.

| Point | Evidence |
| --- | --- |
| Recipes go stale through ordinary refactoring. | fecf832ea moves a check into crates/history/src/encoding.rs and rewrites two recipes in crates/testing/tests/history_reword.rs. No assertion in that file changes. |
| Nothing detects a stale recipe. | `issue@knowledge-architect@no-command-finds-a-recorded-mutation-whose-code-left-the-source` reports two found by a reviewer's script. |
| Quoted source can break the experiment itself. | docs/plans/engineering-knowledge/material/migration/smoke-review.md reports patterns that also matched the comments quoting them. |
| The form is widespread. | At 84ce1d01b, 672 lines in 133 Rust files contain “Mutation checked” or “Mutations checked”. |
| Owner's view | The experiments were worthwhile (Q1366). The detailed recipes should not stay in comments (Q1367). Retired instructions living on in examples should be taught (Q1368). Guidance on questioning precedent carries a risk (Q1369). |

**Hypothesis.** The author of those tests copied the form from neighbouring
ones. They did read them. Nothing establishes the motive, and the draft makes
no claim about it.

v0.12.0:crates/agent-skills/content/PRIMER.md:203, “Precedent is not
authority”, let instructions win over surrounding practice and asked readers to
match local idiom where instructions were silent. That rule would not settle
this case, since no current instruction forbids the recipes.

## Reasoning recovered

- **Compulsory mutation first helped.** At Q437 the owner recalled that it
  discouraged doubtful tests. A tool then made it cheap while every claim still
  had to be verified. The current text held only the later effect. c590b21c7 is a
  verified example. The Cargo.toml cases were partly justified, for instance
  the check that fixtures cannot ship, described around Q442.
- **The code under test may not be the code that changed.** 64d050636 records a
  helper that ran an older binary, so a fault survived 198 tests. It also records
  two runs failing each other through fixed copy paths.
- **An author's faults share the author's assumptions.** The parser case is in
  a973e5cb5^:docs/retrospective-reports/2026-11-12-knowledge-architect-value-checks-while-parsing.md:67.
  The encoding case is in docs/plans/engineering-knowledge/smoke-test.md. In both,
  independent readers found what the author's mutations had missed.
- **A second reason to change does not justify a component.** The owner reported
  crates being proposed on that ground (v0.12.0:crates/agent-skills/docs/design/components.md:73).
  The current text had lost this, although
  `issue@knowledge-architect@component-heads-may-argue-a-criterion-by-a-second-reason-to-change`
  depends on it.
- **Why the main session carries its work.** The owner's report, the three
  suspected costs and the accepted cost of longer sessions are at
  v0.12.0:crates/agent-skills/docs/design/dispatching.md:5. All are reports or
  suspicions and the draft says so.
- **Why separate release and development builds.** The feature difference, the
  unaffected projects, the costs and the rejected target directory are at
  v0.12.0:crates/agent-skills/docs/design/project-configuration.md:1031 and
  v0.12.0:crates/agent-skills/docs/rejected.md. The current text had reduced this
  to a phrase about subdirectories. I did not repeat the Cargo or Windows trials.
- **Why splits are decided before implementation.** The owner's account is at
  Q453.
- **What examples in plans commit to.** The owner reported implementers forcing
  untested snippets into code, later called that harm overstated for current
  models, and kept the objection to duplicated work. See
  3cf8078f3^:docs/plans/project-foundations/material/transcripts/1.txt:4613.
- **Robustness beyond supported use.** At Q436 the owner said a tool driving Git
  need not be more conservative than Git. The draft pairs this with
  `principle@protect-project-work`. Limiting the remark to unsupported conditions
  is my reading. Please check it.

## Left out deliberately

- The old question asking which step a failure could be blamed on. It is useful,
  but earlier research found no incident behind it.
- The scale of the validation code in thaum. The owner said they might be
  overstating it, and I did not examine that project.
- The advice to land an empty mechanism first and the old review triggers. They
  served the retired procedure.

## Consolidation worth considering

| Subjects | Suggestion |
| --- | --- |
| `session-carries-its-own-work` and `main-session-model` | The report on participation suggested merging them. I would keep both. One asks who can lead a discussion, the other whether to divide work. If merged, redirect the single caller in `delegating-investigations`. |
| `bounded-answer` and `former design grounding-pages (cli)` | They overlap on resuming a page. The draft explains the document and its labels and leaves the connection to the CLI subject. |
| `release-maintenance-build` | It would sit naturally beside `design@create@rust-scaffold`, which generates the aliases. It has no incoming citation in the tree, so a move would be cheap. |

## Repairs outside this scope

- docs/design/build-and-tests.md:416 says setup guidance has every Rust project
  measure its optimisation level. It no longer does.
- crates/knowledge/query/docs/open-issues/the-issue-listing-exceeds-one-tool-result.md:18
  says guidance and Work views are paged. Work is retired and guidance is
  published as files. Only operation and journal results are paged.
- The mutation issue cited above assumes recorded recipes are wanted. After
  Q1367 its question has mostly lost its purpose.
- `Delivery::intact` and `Delivery::matches` are called only by tests. Decide
  whether a client will use them.

## Questions for the owner

1. At Q363 and Q364 you agreed to remove most visible transport details from
   ordinary documents and keep an indication at the end with what to do next.
   Methods then became files. Should the pages that remain, for operations and
   the journal, follow the same agreement? They still open and close with a
   digest, ranges and byte counts. I would simplify the visible text and keep the
   cursor's protection against mixing two answers. I did not mark a gap because
   the scope of that agreement is unclear.
2. Should adopters receive the optimisation measurement again? I would offer it
   as an optional reference on slow builds, not as a setup step.
3. Should existing mutation recipes be cleaned up? I would extract the reason
   when a change touches a test and leave the rest. The draft says this as
   reasoning, not as a decision of yours.

## Limits

- I searched the owner discussion by topic and read around the matches. A
  reason phrased differently could be missing.
- Measurements quoted from earlier work were not taken again.
- Historical claims in passages I kept unchanged were spot-checked only. I
  confirmed the Git module move, the two changelog reports, the ventus reports
  and the refactoring trial.
- No fresh reader has tried the drafts.
