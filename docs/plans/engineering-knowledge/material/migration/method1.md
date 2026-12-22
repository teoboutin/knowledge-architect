# Participation and project knowledge in the Methodology design

This report accompanies five draft files that mirror
crates/knowledge/methodology/docs/design. Baselines were c6fd598d4
(implementation-gaps) and, for the discussion file, 3fb3d016a. The branch
moved to 1696cc5d3 during the work. The five source files are unchanged
between 3fb3d016a and that commit, so the drafts apply to it directly.

Q numbers refer to numbered questions in the owner discussion, which is kept
locally. The substance is restated here. Older paths are written as
`REVISION:path`. **Tried** means I ran it. **Inference** marks my reasoning.

## What the drafts change

| File | Extent |
| --- | --- |
| participation/working-with-owners-and-agents.md | All four subjects rewritten. None had internal headings. |
| project-knowledge/setting-and-reviewing-goals.md | All three subjects rewritten, for the same reason. |
| project-knowledge/organizing-explanations-for-readers.md | The last four subjects rewritten. The first three are unchanged. |
| project-knowledge/discovering-valuable-knowledge.md | Two passages about unbuilt designs replaced. |
| participation/design-discussion-with-the-owner.md | Three additions. The section “What makes a choice worth developing together?” is kept word for word. |

Every subject identifier is kept and no redirect is needed. No heading
carries a new marker. I found no agreed but unbuilt behaviour in this scope,
so there is no new implementation gap.

## Do this when integrating

1. Run `cargo klarch generate`. The drafts add two declared reliances, from
   `main-session-model` to `assumption@independent-engineering-judgement` and
   from `routine-tool-permissions` to `assumption@routine-agent-access`.
   docs/assumptions.md gains both as applications.
2. Keep `design@knowledge@plain-text-is-no-repair` in the drafts. That
   subject moved from the root component in 1696cc5d3. The drafts will not
   pass on c6fd598d4.

**Tried.** In a disposable clone at 1696cc5d3 with the drafts copied in and
the generated files refreshed, `cargo klarch check` passes with no findings.
I ran no test suite or gates. The drafts change documentation only.

## Corrections to the current text

### Unbuilt designs no longer have to wait in a plan

`grounds-for-a-choice` ended by telling contributors to keep intended
behaviour in the plan until the tree supports it. That contradicts
`design@knowledge@design-ahead-of-implementation`. The draft keeps the
separation between a proposal, an agreement and what works today, and keeps
the advice on accounts that conflict with the code.

A quieter dependence sat in `recognise-valuable-knowledge`. It explained the
failure of an old admission test partly by saying that unbuilt designs
already belonged in plans. The source confirms that this was the rule then
(v0.12.0:crates/agent-skills/docs/rejected.md,
“entry-test-for-unbuilt-work”). The rule has changed, so that half of the
argument has expired. The other half stands. Four readers of 178 entries
could not settle on one reading of the test.

### Checker code cites an exception the record had dropped

Two places in the source cite `plain-text-exceptions` for allowing plain
reference-shaped text beside a checked reference to an issue. They are
crates/knowledge/check/src/check/references/ids.rs, near line 80, and
crates/knowledge/model/src/scan.rs, near line 86. A test in the checker's
references/tests/entities.rs cites it too. The current subject covers only
specimens and diagnostics. The exception survived at v0.12.0
(crates/agent-skills/docs/design/documents-point.md:86) and in the shared
subject on repairing references. The draft restores it with its reason.

**Tried.** I added five sentences to a document in the clone.

| Form | Result |
| --- | --- |
| Reference-shaped text in quotation marks, no backticks | Accepted |
| The same text beside a backticked issue reference | Accepted |
| The same text alone | Reported |
| A backticked reference to a missing subject, inside quotation marks | Reported as dangling |
| A placeholder in angle brackets | Accepted |

The fourth row limits the advice to quote a specimen, and the draft says so.

### Mandatory verification of every conclusion was withdrawn

The identifier `at-least-one-independent-verification` still names the old
rule. At v0.12.0 every claim acted on needed a second session
(crates/agent-skills/docs/design/dispatching.md:99). At Q1050 the owner
agreed to leave the depth to judgement and called the requirement
“excessively costly and procedural”. The draft explains both.

`issue@query@no-command-searches-a-phrase-across-line-breaks` says this
subject requires a search that crosses line breaks. The current text never
did. The draft now carries the reason, so the citation leads somewhere
useful. The issue should still say that the subject warns about such a search
and stop saying that it requires one.

### Claims that were stronger than their evidence

| Current claim | What the evidence supports |
| --- | --- |
| A rigid sentence limit encouraged long sentences. | Of 31 goals drafted under the limit, nine broke it and 51 of 129 sentences passed 40 words. No comparison without the limit exists. The draft says “probably”. |
| Earlier warnings often duplicated ordinary checks. | About 45 of 64 were judged to do so. A separate reading judged eight of 49 acted-on warnings, or twelve on a wider view, to have been needed. The text gave only the case against warnings. |
| Choose a main agent by its abilities. | The owner stated an expectation of few lapses. It was never measured. At Q236 they preferred abilities to model names because the models will change. |

## Reasoning recovered

- **Goals and their tests.** At cb8d5a22 a goal was met “while the installed
  set holds a skill for each such activity and no skill for two of them”.
  Replacing skills with the handbook would have breached it. The required
  “It is met while” template is in the goal-setting skill at the same commit.
  The owner compared the result to a specification given to a contractor.
- **Goal reviews that do not settle.** The counts are in
  `grounding@methodology@audit-findings`. The v0.12.0 account also holds a
  counterexample to the idea that small reviews converge. One goal went
  through five (crates/agent-skills/docs/design/goals.md:520).
- **Rejected alternatives.** The owner reported that they were missed in
  design sessions and returned later
  (v0.12.0:crates/agent-skills/docs/design/what-earns-a-record.md:425).
  Commit 467cce38c records that 206 of 218 had a single citing entry. The
  5% and 3 of 985 figures come from a1de756c3 and its associated issue.
- **Warnings.** At Q505 to Q509 the owner retired expiry counts, periodic
  inspection and the separate register. At Q704 they agreed that preserving a
  warning, discovering it and accumulating observations are separate needs.
  The case of two split entries is in the issue opened by ef3fede7b.
- **Permissions.** Commit b3b88e719 records ordinary edits needing approval
  because our worktrees lay inside a protected directory. It shows our own
  layout causing interruptions.
- **Workers.** The incidents come from
  `issue@orchestration@a-dispatched-agent-can-hand-back-while-its-own-agents-run`.
  In the clearest one the report was accurate and its reader misjudged it.
- **Issue supplements.** Commit 295007e2e measured 68% of issue words outside
  the summary, importance and closure sections. The search that made this
  urgent has gone. The two kinds of reader remain.

## How the smoke test informs the discussion file

The owner's position at Q1362 to Q1365 was already in the file. I added one
case from the second change (fecf832ea). The author's proposal said that
refused folds would need repair by hand and the owner agreed. A reviewer
found a supported route. This shows a false statement inside an agreement
that did not reopen the choice, which the existing text on false premises
could be read to rule out.

I left two observations out because they concern other subjects. The proposal
offered to proceed unless the owner objected, and the owner answered
explicitly. A required transcript review was not arranged. The latter
belongs with `design@methodology@check-the-account-the-owner-received`.

## Consolidation worth considering

None of this is needed now.

| Subjects | Suggestion |
| --- | --- |
| `session-carries-its-own-work` in planning-and-implementation | It answers the last question in `main-session-model`. Merge it there and redirect its callers, including `delegating-investigations`. |
| The verification paragraph closing `delegating-investigations` | It repeats part of the verification subject. Keep the local consequence and point to the shared argument. |
| `tripwire-admission-test`, `rejected-citation-direction`, `at-least-one-independent-verification`, `fork-choice-in-weak-form` | These names describe retired rules. Rename them together if at all, since each has callers or appears in saved reports. |

## Questions for the owner

1. Should adopters receive advice on warning signs that our own methods are
   failing? The draft states the need. Nothing in the handbook sets out to
   meet it, and this could become a new responsibility.
2. The handbook asks for transcript review whenever a design discussion
   concludes. Should a two-message exchange such as the one before
   fecf832ea count?

## Limits

- I searched the owner discussion by topic and read around the matches. An
  earlier reason phrased differently could be missing.
- I did not check again the historical claims in subjects I left unchanged.
  I did confirm the two retrospective findings cited in the discussion file
  and the quotation correction at d203dbcbc.
- The incidents about workers and searches come from retrospective summaries.
  I did not open the original sessions.
- No fresh reader has tried the drafts.
