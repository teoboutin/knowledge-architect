# Independent review: purposes of citations (increment after a80c29244)

Reviewer: fresh session, no dispatch. Standards applied: `author` and
`record` methods as delivered in `.knowledge-architect/handbook/methods/`.

## Scope and state reviewed

- Increment: `git diff a80c29244` (uncommitted working tree), covering
  four bundle methods and their generated copies, three design accounts
  (`design@knowledge@citation-purpose`, the new subsection of
  `design@methodology@instruction-rationale`, the additions to
  `design@methodology@code-change-reads-its-record`), the changelogs
  and the plan.
- **The tree changed while I was reviewing it.** The main session was
  still applying repairs after its own cold review. At the start the
  plan was unmodified. By 23:50 CET the plan had a new section, "Teach the
  connection at the point of use", and author.md, record.md,
  investigate.md, implement.md, project-knowledge.md and
  investigation-and-review.md had all changed again. The findings below
  apply to the snapshot saved at
  `/home/teo/.cache/claude-tmp/expo-review/snapshot.diff` (sha1
  a69bd143…, 23:50:42 CET). Findings already fixed in that snapshot are
  listed separately under "Resolved during review" so they are not
  applied twice.
- What was agreed: the Q887–Q893 exchange in the main Codex transcript
  (`~/.codex/sessions/2026/12/15/rollout-…01a27ad6….jsonl`, around 22:31–22:43Z).
  The owner agreed to Q887–Q891 and Q893 as asked. On Q892 the owner
  agreed and added: “changing code is hard because it is tested for
  logic and behavior and outcomes. changing methology is easier than
  anything else and can have large unforeseen consequences. And I don't
  think that adding tests asserting wordings would help. That would not
  increase difficulty much, but make justified edits a hassle. I say that
  because I am fairly convinced an agent could propose such a solution.”
- Not done: gate runs, `check`, building or comparing the generated
  edition with its sources, grading on synthetic tasks. I ran
  `cargo klarch show` only to read incoming references.

## Findings, most consequential first

### 1. The wording-test argument leads with its weakest reason, and the record does not separate the owner's reasons from the agent's

Where: `instruction-delivery.md` “Why a test for the words can miss the
loss” and the matching passage in `bundle/author.md` (“A test for the
words ‘repairs during review’ would pass even if the passage moved to
a chapter that person never opens”).

- **What the owner said.** The owner gave two reasons: a wording test
  barely makes a removal harder, and it makes justified edits a hassle.
  The owner also gave a motive for recording the point: agents are
  likely to propose such tests. The design keeps the second reason
  (“fail on a clearer rewrite … updating the expected string”). The
  first reason survives only by implication, and the motive is missing.
  The plan has it in passing (“a tempting response”), but the plan will
  be retired.
- **The reason added by the agent is contestable.** “The phrase can
  pass after the instruction moves out of reach” holds only for a test
  that searches the whole edition. A test pinned to the generated
  AGENTS.md or to a role would fail on that move. So a future agent can
  answer the example by pinning the location, which is exactly the
  proposal the owner wanted to head off. The design also says “out of a
  reviewer's reach”. The motivating reader is the contributor acting on
  a review finding, not the reviewer. The plan says “the intended
  reader”.
- **The reason that survives any test design is in the record but not
  cited.** `design@knowledge@shared-premises` already says that even a
  check of verbatim quotations “could match unchanged words while
  missing a new qualification elsewhere”. The source comment in
  author.md says the same thing (“Keep the case where the phrase
  survives but loses its effect”), but the delivered example does not
  show that case.
- **History is omitted.** The issue deleted in 1c50685b4
  (“a-write-into-a-design-home-is-made-without-the-decision-recording-skill”)
  said that “a test of the delivered words cannot establish whether a
  session follows them”. That is an earlier, independent statement of
  the same limit, from the primer-delivery failures of the v0.11 era.
- **Comparable practice is not mentioned.**
  `design@knowledge-architect@cause-text-by-fragment-unless-absence` in
  `docs/design/build-and-tests.md` deliberately tests tool-output
  wording by fragment and accepts the same weakness: a kept fragment
  with a lost meaning. That fits the new rule, “test mechanical
  behaviour where the text is evidence for it”, because it tests which
  arm chooses the text. A reader who finds both may still see a
  contradiction unless the account draws the line between them.

Suggested change:

- Attribute the rejection and both of its reasons to the owner (Q892),
  including the expectation that agents will propose wording tests.
- Make the lead example one where the phrase stays in place and a
  nearby or later qualification cancels it, and cite
  `design@knowledge@shared-premises`.
- Either drop “moves out of reach” or limit it to tests that search
  the whole edition.
- Mention the 1c50685b4-era statement and the fragment-test design as
  the boundary case.

The distinction between generation and wording is otherwise sound and
correctly evidenced. `one_edition_from_independent_sources` does use a
miniature fixture bundle (tests.rs:3–64), so the shipped prose stays
free to change. `examples_survive_expansion` confirms that `%%` inside
a fence survives, which is what the author.md example relies on.

### 2. `citation-purpose` rebuts the old account's value claim but leaves out its cost argument and the mechanism that still operates

Where: `project-knowledge.md`, `##citation-purpose`, “Why keep a link
that carries no obligation to revise?” and “What can the model recover?”.

The v0.12.0 account (`crates/agent-skills/docs/design/documents-point.md`
at v0.12.0, lines 5–35) rested on two mechanisms:

- `show` computes the incoming list.
- Deleting or renaming an entry leaves every reference to it dangling,
  and `check` reports each one
  (`design@model@an-unresolved-reference-is-never-dropped`, still
  current in `crates/model/docs/design/entities-and-headings.md:258`).

Its “decoration” rule was partly a **cost** argument: a decorative
reference “costs a repair for nothing”. The new account answers only
the value side.

The second mechanism is still how maintenance works here. Closing an
issue deletes its file: 63b674506 removed
`a-bare-link-target-ends-at-its-first-closing-parenthesis.md`. That is
what made the resolver's comment come up for revision, which is the
example both the plan and investigation-and-review use. So:

- **The heading says too much.** Every checked citation still carries a
  mechanical repair obligation when its target is renamed or removed.
  What it no longer carries is an obligation to *reconsider the
  argument*. A reader could take “no obligation to revise” literally.
- **The design does not weigh the cost.** It encourages more citations
  from tests, comments and methodology, which means more forced repairs
  on renames and closures. It does not say why that cost is acceptable,
  for example that the repair is listed by `check` and cheap compared
  with a lost route.
- **The method now says it, the design does not.** In the latest
  snapshot record.md says “Removing the issue leaves a dangling citation
  that `{{command}} check` can report. Revisit the workaround before
  removing the pointer.” The durable rationale for that instruction is
  still missing from the design.

Suggested change:

- Rename the heading to separate repair from reconsideration.
- Add two or three sentences on the dangling-reference mechanism as the
  surviving half of the old promise, citing
  `design@model@an-unresolved-reference-is-never-dropped`.
- State the accepted cost.

### 3. The examples identify uncited consequential callers, and nothing decides whether to cite them

Where: `investigation-and-review.md`, “What brings a reader to the
connection?”.

The issue body (`crates/git/docs/open-issues/rev-parse-answers-none-for-every-git-failure.md`)
lists three callers.

- **Two consequential callers have no citation.** `commits` in
  `crates/check/src/commands/history.rs` and `Snapshot::object_id` in
  `crates/check/src/extension.rs` do not cite the issue (checked with
  `cargo klarch show`). `commits` changes what a message is judged
  against. `object_id` is the caller whose repair breaks the extension
  API.
- **The new guidance says they should.** Q891 as agreed, and
  record.md's “Put a citation beside a consequential application”, both
  call these exactly the places worth a citation. The earlier proposal
  to the owner said so too: “Those are particularly valuable places for
  a citation.”
- **The design treats the gap as illustration only.** It says “a search
  for callers can find” the first-parent lookup. It omits the extension
  caller. It does not say whether to add the citations, or why to leave
  them out.

If they are left uncited, a reader of the method will see the project's
own flagship example breaking the rule. Suggested change: add the two
comments, or record why the issue body is enough there.

Minor detail: “incoming references including the definition and the
snapshot caller” is accurate. The full list also has `lib.rs:47`, a
sibling issue, and the design and plan themselves.

### 4. Two examples in the design accounts depend on open issues and will lose their evidence when those issues close

- `citation-purpose` uses
  `issue@model@string-literals-in-code-may-not-need-reading-at-all` and
  `issue@model@references-are-read-in-markdown-and-rust-only` for the
  scan boundary.
- investigation-and-review uses the rev-parse issue.

When those issues close, the citations dangle (which is the intended
prompt), but the lesson goes with them unless someone rewrites it. The
63b674506 example shows the durable form: name a commit and describe
the situation. Consider stating the scan-exclusion case as observed at
a named commit (I confirmed it: `show design@testing@binary-tests-in-testing`
does not list `crates/testing/tests/worktree.rs:2`), alongside the
issue citation.

Related inconsistency: `design@testing@test-files-outside-the-walk`
still states the cost of the exclusion as “a reference in a comment of
these files is checked by nobody”. It does not mention the
reverse-lookup loss the new account relies on. The owner-facing
proposal before Q889 also said that discoverability is “part of the
product's responsibility” and that authors should be able to rely on
the documented syntax and scope. The design states the limit only from
the contributor's side (“When judging coverage, distinguish …”). The
owner did not explicitly rule on that proposition, so I would raise it
rather than assume it.

### 5. “Recording teaches …” in a design account describes the current handbook text

investigation-and-review lists the six purposes as what “Recording
teaches”. The handbook points to the design through `%%` comments, but
nothing links the design's description back to the table. Rewording
the table would leave the design describing text that no longer exists.
Stating the reason for the six questions, and that the owner adopted
them in Q889 as a teaching aid without classification, would last
longer than describing what the chapter currently says.

### 6. Smaller points

- **“The owner highlighted an asymmetry”** has no question number,
  date or history export. The record method says to keep attribution.
  Once the plan is retired, Q892 is the only pointer to it.
- **The function name `one_edition_from_independent_sources`** is cited
  as plain text next to a checked path. A rename would leave it stale
  without warning. That is acceptable, but noted.
- **investigate.md dropped “Look for readers of a changed contract as
  well as definitions.”** (from 34f0dd3dc). “Follow callers” and
  record's “When the meaning changes” cover most of it. The general
  prompt to look at API consumers during any investigation, beyond
  citations, is now weaker in investigate itself. implement.md still
  carries the consumer-side check.
- **Workaround wording differs between design and method.** The design
  now says a workaround cites “the issue that prompted it”. implement.md
  says “Cite the issue that explains a workaround. When resolving it,
  check which cases still need the workaround”. These are consistent,
  and better than the old “would make it obsolete”, which 63b674506
  disproves.

## What I checked and found true

- The v0.12.0 account (tag exists) says what the design says. The
  decoration test is at documents-point.md:22–24.
- At 63b674506 the resolver comment changed from the issue to the
  scan.rs depth while the code kept its angle brackets. The design's
  current wording (“unbalanced or more deeply nested”) matches the
  commit message. The depth is now three in the current code, and the
  design does not state a depth, so it stays correct.
- The resolver cites `design@model@path-to-a-home-is-reported`, and its
  incoming references reach a test in another component.
- The worktree.rs comment exists, and reverse lookup misses it because
  of `[walk] exclude`.
- `.yml` and `.toml` files in this repo carry design citations
  (ci.yml has 11, gates.yml 7, release.yml 9, `.cargo/config.toml` 1),
  so the stated scan boundary is real.
- The three new `%%` comments are listed under
  `design@methodology@code-change-reads-its-record`, as the plan says.
  The author.md comment is listed under `instruction-rationale`.

## Delivered instructions against what was agreed (Q887–Q893 and the plan's final sections)

| Agreed | Delivered (snapshot) | Verdict |
| --- | --- | --- |
| Q889: six purposes as a teaching aid, no classification | record table plus “without having to classify it” | Preserved |
| Q890: usefulness in either direction justifies a citation | record “One useful direction can be enough”, test example | Preserved |
| Q891: encourage citations exposing consequential relations, not on every implementation | implement “Leave a route…”, record “beside a consequential application”, the “every caller” caution | Preserved. The project's own example is not followed (finding 3) |
| Q892: stronger presumption for maintenance comments in methodology; no wording tests | author “What could a later editor remove by mistake?” | Comments: preserved but conditional (“when it would be easy to miss”). The presumption relative to code is not made explicit to the method reader. Wording tests: see finding 1 |
| Q893: purposes in recording, both directions in investigation, adapted to implementation and authoring | all four methods | Preserved |
| Plan: keep the local text sufficient (contract, method guidance) | implement (API docs), author (chapter), record | Preserved |
| Plan: new command or method may have no local site, so search maps and comparable cases | investigate “look at comparable operations” | Comparable cases preserved. Design maps are not named here, only earlier in the chapter |
| Plan: closing an issue can need a new explanation with unchanged code | record “a workaround may need a different explanation”, implement “check which cases still need the workaround” | Preserved |

## Resolved during review (no action needed if the snapshot is kept)

- **Sibling explanations on a change of meaning.** The earlier author.md
  dropped the f96622bee instruction to follow references back to each
  sibling explanation and retry the situation. The snapshot restores it
  (“try the original situation against each affected passage”).
- **Scan boundary.** The earlier `citation-purpose` mentioned only the
  fixture exclusion. The snapshot adds the `.md`/`.rs` boundary and an
  issue for it.
- **Angle brackets.** “deeper nesting” became “unbalanced or more
  deeply nested”.

## Coverage and uncertainty

- I read every hunk of the snapshot diff for the design accounts and
  the bundle methods. I read the generated copies only for the first
  version, and they matched the sources then. I did not re-diff them
  after the later edits.
- I read the transcript only for the owner's messages and the agent's
  proposal immediately before Q889–Q893. I did not read the Q887/Q888
  exchange in full, beyond “q887 agreed / q888 agreed too” and the
  owner's added request to consider citations from implementation and
  methodology.
- Concurrent edits may have changed files after 23:50. Re-check
  findings 1–5 against the final tree before acting on them.
- Findings 1 and 2 would change the design accounts. Finding 3 would
  add code comments or a recorded decision. The others are durability
  improvements.
