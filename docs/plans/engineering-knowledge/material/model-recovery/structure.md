# Structure, organisation and reading of the record: a historical investigation

Input revision: `9fc1055f8dc3b93a893e6503f315ecf6ab3ce6ff` ("Recover what readers could find
through older record conventions"). Checkout: `.git/klarch/worktrees/2`. Nothing in the project
was edited.

Scope: how the record has been structured and read. That covers headings, titles,
introductions, sections, required and optional metadata, directories, navigation and what
writers assumed about readers. The particular question is whether each new design subject
should be required to carry internal headings, what such structure could convey, and what
perverse incentives a requirement could create.

Evidence labels used throughout:

- **Incident**: an observed event, with a source.
- **Measurement**: a count with a recorded method.
- **Owner report**: the owner's account, without counts.
- **Mechanism**: a proposed explanation that the source itself marks as an assumption.
- **Inference**: my own reading, not established by the source.

---

## 1. Summary of main findings

1. **Internal headings inside design entries have essentially no track record.** From v0.1.0 to
   b587c252d the design homes held 0 level-4 to level-6 headings outside test fixtures. The rules
   allowed them throughout: "a heading that is section text sits at level two or four",
   `crates/agent-skills/fragments/head-shape.md` at v0.12.0. HEAD has 10 such headings in 4
   subjects, all worked examples from 2026-12-20. Authors did use a different internal landmark:
   **bold lead sentences**. At HEAD, 75 of 617 subjects open at least one paragraph with one, 42 of
   them subjects of 300+ words. Editor outlines, `show` inventories and the partition inventory
   do not expose them (measurement, `supplements/subjects.py`).

2. **Every earlier attempt to require a fixed slot inside an entry produced recorded perverse
   effects.** Each item below names its kind of evidence.
   - **Issues** (What / Why it matters / What would close it):
     - *Owner report.* Agents treated the closure section as authority for the exact fix
       (working-design Q515–519, commit 50cc2fa94).
     - *Measurement.* 68% of issue words sat outside the mandated fields, and "nothing checks what
       `## Summary` holds" (295007e2e).
     - *Current rationale.* "Requiring further sections invites repetition or speculation about a
       solution before investigation" (`crates/check/docs/design/registers.md:94-97`).
   - **Plans**: 18 ordered headings were required in a spec or milestone and 5 in a slice. They
     were introduced for a speculative future reader (`##structure-ready`, c557d35fa). Q281–285
     found one concrete consumer, judged that "a complete list of headings cannot establish that the
     reasoning is sound", and retired the outline.
   - **Intake analyses**, *measurement*: the mandated Default line repeated the Outcome line in
     58/58 sections, and 129/132 Outcome lines were "decided by the session".
   - **Acceptance-criteria sections**, *measurement*: about 49 of 61 criteria were completeness
     checks, and only 3 measured the built result in use.
   - **Owner-ruling slots**, *measurement*: 305 of 356 Outcome lines began "approved" or
     "accepted".
   - **Goal bound** of 2–4 sentences, *measurement*: 51 of 129 sentences exceeded 40 words.
   - **Alternative quotas**: "a mode that asks for two or three options gets two or three … the
     others are fabricated" (`structure-the-flow`, v0.12.0).
   - **Title tests binding in review**, *measurement*: titles reached 51 and 54 words.

3. **Required structure has paid off when a named reader extracted it.**
   - The standing-state reviewer read `### Trigger` of deferred issues. A re-entry point written in
     a paragraph rather than under a fixed heading was read by no review (v0.12.0 issue
     `an-issue-s-re-entry-point-is-read-by-no-review`).
   - The seed reviewer read titles plus extracted triggers, re-entry points and firing clauses,
     "since a title shows neither".
   - `## Supplement` has an explicit consumer and a placement test tied to a reader's decision
     (295007e2e).
   - The pattern: a structure is useful when someone or something reads that position. Without such
     a reader it decays into filler or acquires unintended authority.

4. **Making headings required has two separate historical justifications.** Neither is the one
   now proposed for internal headings.
   - **(a) Absence becomes informative.** "Every entry states its kind … Without it, a missing
     section is ambiguous between 'this kind has none' and 'the author did not write one'"
     (issue-tracking SKILL at v0.12.0). In the same way, "every heading at level N is an entry"
     lets the tool tell a non-entry from an entry missing its slug.
     - *Incident*: a tripwire heading without a slug was silently no entry
       (cf9d13bba / 1439e49d7 / 49a02fd4a).
   - **(b) A mechanical consumer.** The cases in finding 3.
   - A requirement for internal headings in design subjects has neither, unless a tool will read
     them or absence is made meaningful.

5. **Much of this reasoning is no longer in the maintained record.**
   - Dropped at 25ec38900 (the head) and 1c50685b4 (its issue): `capabilities-not-structure`. It
     held that installed text imposes no structure the work does not need, measured 34 edits → 10
     interaction defects, and said to repair a structure-caused contradiction by removing structure.
   - Dropped at 1c50685b4: `title-misleads-bar`, `no-title-word-bound`, `seed-review` and
     `subject-split-standard`.
   - The 0f0fe26db condensation already drifted. v0.12.0 made "title false of its nearest rival"
     explicitly *advice that binds no one*. 0f0fe26db `crates/methodology/docs/design.md:349` says
     "Use a truthful title distinguishing the rule from its closest rival", which reads as a
     requirement.
   - These are the closest historical analogues to a heading requirement. A designer deciding it
     today would not meet them in the register.

6. **Organisation:**
   - Level-two "subjects" were, at v0.12.0, the units the record search clustered on, under a
     40,000-word bound. A thaum subject held 55,103 words.
   - Directory conversion happened only when single files reached 3,208 and 3,707 lines,
     "above what a session reads in one pass" (246d7966c, 439acbf63).
   - v0.12.0 delivered goal-file prose and the goals README once per reader. It did not deliver
     design-file introductions.
   - Today `show` and `partition` deliver neither area nor group introductions (verified on the
     input revision).

7. **Hidden value in old rules:**
   - The one-level heading invariant is also an argument for the plan's "give every explicit
     level-two group a citation identity". Mandatory identity keeps "every heading at level 2 is a
     group with an id" checkable. Optional identity would reintroduce the silent-heading failure
     class of 2026-09-25. Inference, but grounded in the recorded incident.
   - Statement-style titles made the outline an index of decisions (`statement-precedes-the-slug`).
     Their quotability made a title change a reversal: 12 restatements of one old title were found
     by six reviewers.
   - The conformance-on-touch rule shows the cost of applying a shape rule to legacy entries when
     touched. Removing one citation from a bundled head led to 9 new heads, 3 review rounds and 26
     re-pointed sites.

The rest of the report gives the sources.

---

## 2. Timeline of conventions

| Date / rev | Convention | Source |
| --- | --- | --- |
| 2026-08-13 `1d94f7614` | Design entries are paragraphs opening with a line-head slug `` `##slug` — **bold statement** ``. Losing alternatives sit in a per-document `## Losing arguments` section. "Present tense with slug anchors." | `tools/knowledge/design.md` |
| 2026-08-15 `de820a4f8` | `##a-slug-is-a-heading`: slug at a level-three heading or a table cell, statement first "so a document outline lists the decisions … an editor's outline view is the index". The line-head form defines nothing, so migration is visible. `##scope-and-distance`: a quote's claims are judged within the innermost level-three subsection, because "Sessions reach files by grep and partial read". | `tools/knowledge/docs/design.md:113-155` at that rev |
| 2026-08-29 `2f193e870` | Design home becomes `docs/design.md` or `docs/design/` with a README TOC whose links are checked. Motivated by a 2,184-line thaum-engine design file. Rejected: README defining slugs, overflow directory, TOC as prose convention. | commit message |
| 2026-09-25 → 30 `cf9d13bba`, `1439e49d7`, `49a02fd4a`, `d109ab744` | Each heading register declares one entry level. Every heading at that level carries a slug. Table cells define nothing. Incident: an unslugged tripwire heading was invisible to `check` and `tripwires`. | issue `heading-register-entry-level-undeclared` in `1439e49d7` |
| 2026-10-01 `46fdebd8d`, `c557d35fa` | Issue entries get mandated `## Summary`, `## Details`, `### What`, `### Why it matters`, `### What would close it` (or `### Trigger`), checked. Plan documents get a fixed outline (`##structure-ready`). | issue-tracking skill. Planning skill design |
| 2026-10-02 `403ea0a6d` | designing-together intake. Its own record had already replaced "the six-slot entry format" with "the origin project's form" (2026-08-04). Dated history "nobody would re-read" was not carried. `structure-the-flow` is recorded. | commit message. `docs/plans/v0-1-extraction.md` in parent |
| 2026-10-06 `e6d17bc64` | `capabilities-not-structure`: installed text imposes no structure the work does not need. | harvest |
| 2026-10-25 `246d7966c`, `439acbf63` | Core and agent-skills design homes convert to directories at 3,208 and 3,707 lines. Subject numbering leaves headings, and the README order replaces it. | commit messages |
| 2026-11-22 `fd7908778` | Title rules harvested: a title must not mislead. The nearest-rival test is advice. | commit subject |
| 2026-12-14 `v0.12.0` (496e6a506) | Peak structure: 917 design subjects, title median 18 words, 607 with `**Relies on:**`. Seed review reads all titles. | §3–§6 |
| 2026-12-15 `295007e2e` | Optional `## Supplement` for issues, with a mechanical consumer. | commit message |
| 2026-12-17 `25ec38900` | Executable workflow adopted. agent-skills design removed. Condensed methodology design created. `capabilities-not-structure` is no longer a head. | stat. `git log -S` |
| 2026-12-19 `0f0fe26db` | Condensed methodology design (e.g. `##title-misleads-bar` at line 347). | file |
| 2026-12-19 `50cc2fa94` | Foundations working design Q515–519: issue sections replaced by a required introduction plus free sections. | `docs/working-design.md` |
| 2026-12-19 `b587c252d` | Foundations refactor adopted. | |
| 2026-12-20 `1c50685b4` | Methodology record reorganised by subject. Title, seed-review, subject-split and structure heads removed. Issue `no-head-argues-where-the-rule-against-unneeded-structure-applies` deleted. | diff of `crates/methodology/docs/design.md` |
| 2026-12-20 `1b7317dd0`, `5b3a0ef6d` | Level-four headings in two worked subjects. Methodology design becomes six area files. | |
| 2026-12-20 `9fc1055f8` | "Next, settle the heading requirement" (plan README). | |

---

## 3. Headings as definition sites: the one-level invariant and its incident

### 3.1 What happened (incident)

`cf9d13bba` (2026-09-25) parked a defect. "A level-two heading with no slug in a tripwires home is
no entity, no finding and no row, reproduced over a copy of the `dirhome` mock where `check`
passes and `tripwires` lists nothing."

The issue added in `1439e49d7` (`tools/knowledge/docs/open-issues/heading-register-entry-level-undeclared.md`)
holds the reproduction. It also states why this mattered: the standing-state reviewer read
`cargo knowledge tripwires` as its list of what to re-read, so "an entry outside the listing is
re-read by nobody". The reviewer had needed a workaround sentence telling it "to read the homes as
well as the listing".

The same census found two section-text headings at entry level in thaum's design. They were
`### The tree` and `### Why each part is the way it is`, under `## 2. The components`. Thaum's
early design thus had internal explanatory sections of the "why" kind. The repair raised them to
level two.

### 3.2 The rule and its rejected alternatives

The rule is `49a02fd4a`, with the rejected alternatives recorded in `d109ab744`.

- Keeping both levels without a declaration "cannot tell a heading that is no entry from an entry
  whose slug is missing".
- Keeping table cells behind a manifest key would give "one register two definition sites, and
  the outline would again fail to list every entry".

The current text is `crates/model/docs/design/entities-and-headings.md:37-50,109-141`. Note one
generalisation in it: the current text says "a decision written without a slug is defined
nowhere". The original incident concerned a *tripwire*. The concrete reproduction no longer
appears.

### 3.3 Implications

- **Group identities (plan, recording.md "Give every explicit level-two group a citation
  identity").** The plan argues from editing scope: "creating the identity only at first use asks a
  contributor to edit another document". The incident gives a second, independent reason (*inference*).
  - If group identity is optional at level two, a group heading without an id is ambiguous between
    "a group nobody cites" and "a group whose id was lost".
  - If it is mandatory, the invariant "every level-2 heading in a design area is a group and
    carries an id" is checkable, just as "every level-3 heading is an entry" is.
  - Q235 in `docs/working-design.md` at `50cc2fa94` (lines 272–305) used the same argument when it
    moved goals to level three. "With implicit acceptance of both levels, the reader could mistake
    a group heading for a goal missing its slug, or silently overlook an incomplete goal."
- **Internal headings.** Level 4+ is "section text and owes nothing", so internal headings do not
  disturb this invariant. A *requirement* for them could only check presence and count, not
  meaning (see §5).

### 3.4 Smaller lessons in the same area

- `de820a4f8`: "Requiring text after the slug is what the first attempt got wrong. A heading
  carrying nothing but the slug then matched nothing, and every reference … was reported as
  dangling." A stricter pattern created false findings.
- `de820a4f8`: "A slug at the head of a plain line defines nothing, which is what makes the
  migration off that form visible … accepting both forms … would have left the migration
  unfinishable." This is the precedent for the plan's "diagnose likely alternatives and give the
  accepted spelling" when it narrows README link syntax.
- `crates/check/docs/design/paths-and-links.md:104-108` records why every link shape is read. A
  narrower reader produced wrong findings: an angle-bracketed target was read as a missing file, and
  a README written with reference links "would have been reported as linking none of its
  subdocuments". If the plan now requires simple inline links in README order, the diagnostic must
  name the alternative shape rather than report missing subdocuments. The plan appears to intend
  this. It is worth testing explicitly.

---

## 4. Titles: what they had to convey, what they achieved and what they cost

### 4.1 The rules at v0.12.0

Sources: `crates/agent-skills/fragments/head-shape.md` and
`crates/agent-skills/docs/design/design-skill-and-heads.md:226-340`.

- `##title-states-the-rule`: a title states the rule that admits members, not today's members.
  *Measurement*: 27 of 189 heads stated the instance as the rule at `eee5176f`. Their history held
  rewrites forced by a member the argument already admitted.
- `##title-misleads-bar`: a title misleads only where a session acting on it alone would do what
  the body excludes. "The slug is held to the same test, since it is often the only part of the
  head a reader sees."
- `##nearest-rival-title-is-advice`: "A title false of the nearest rival it beat tells the reader
  most. This binds no one."
- `##no-title-word-bound`: titles were a median of 8.9% of body words at `28f369b5`. "A median
  that moves toward the length of a body reopens this decision."
- `##one-decision-per-head`: "a title joined by 'and' over two decisions shows a bundle."

### 4.2 Perverse incentive: review tests turned titles into body restatements (measurement)

Source: `rejected@agent-skills@title-tests-of-reach-and-full-scope` (`crates/agent-skills/docs/rejected.md:511-521`
at v0.12.0).

"The test of the full scope asks a title to cover its body, so each gap a review finds adds a
clause: two heads' titles reached 51 and 54 words under it and the test of a title false of its
nearest rival, both binding" (`git show c811787e --format= -- '*docs/design*'`).

The resolution kept one test ("misleads") and made the other advice, because "a criterion that
binds the writer binds the review" (`##nearest-rival-title-is-advice`).

This is the closest analogue to a heading requirement. A structural criterion enforced by review
drives each finding into one more clause in the structure.

### 4.3 What titles achieved for a real reader

Source: v0.12.0 `crates/agent-skills/docs/design/record-search.md:224-345`.

- The seed reviewer judged every entry outside the selection by its title alone. It also got each
  issue's trigger and re-entry point and each tripwire's firing clause, "since a title shows
  neither".
- *Measurement*: of 16 direction changes the session's seeds missed, "the title showed the
  collision's subject in 8 of them, perhaps in 6 more".
- *Owner report*: "titles hold fairly good information to carry a choice of what to read, better
  since heads hold one decision each".
- *Incidents*: six workflow files of 2026-12-05/06 report eleven missed entries. The issue is
  deleted by `3fbacb6f5`. Read it in its parent:
  `crates/agent-skills/docs/open-issues/the-seed-review-leaves-out-entries-that-bear-on-the-work.md`.
  - One concrete case: "the head's title named its first member, the resolver, and the work's
    subject was a refusal of the changelog check … the finding reopened the thread, and its shape
    was rebuilt".
- *Mechanism*, explicitly an assumption in the source: "a title states a head's rule in the words
  of its subject, so an entry that bears on the work through a member, a premise or a re-entry
  point in other words reads as off the work to a reviewer of titles."

This is the plan's "Sometimes the title omitted a relevant premise". The record shows the premise
was a *member* or *re-entry point* expressed in other words. That is exactly what an internal
heading naming the premise might expose, if some reader scans it (*inference*).

### 4.4 Statement titles were quotable, which made them expensive to change

*Incident*, from the retrospective file
`docs/retrospective-reports/2026-11-07-knowledge-architect-transcript-unrecognised-lines-klarch-workflow.md`
in the parent of `a973e5cb5`, lines 175-178. "The session grepped the words of the half of the
title it changed, 'substring', and not 'by its fields' … Six reviewers found the 12 restatements of
the old title."

A heading that states a claim propagates as quotations (*inference*). If internal headings state
claims, a change to them becomes a reversal search too.

### 4.5 What survives today

- Current titles are shorter. Median title words: v0.12.0 18 (177 of 917 at 25+ words, max 63).
  0f0fe26db 15. HEAD 14 (43 of 617 at 25+). *Measurement*, `supplements/subjects.py`.
- Foundations (Q476–480, working-design lines 2852–2900 at 50cc2fa94): "Choose a heading that
  helps readers find the answer and anticipate what they will learn. A question, a topic or a
  statement of behaviour can all work."
- Current handbook `record.md:64`: "A useful title lets readers anticipate the answer."
- Current `design@methodology@partition-by-argument`: "Name the scope precisely enough to let a
  reader judge relevance from the heading."
- The title rules, their measurements and the seed-review evidence left the maintained methodology
  register at `1c50685b4`. A trace remains only in two open issues
  (`audit-axes-beyond-the-design-record.md:111`,
  `this-repository-s-heads-await-the-design-record-axis.md:94`) and the grounding note
  (`workflow-experience.md:30-32`, which keeps the 51/54 count).
- **Drift at 0f0fe26db** (`crates/methodology/docs/design.md:347-353`): "Use a truthful title
  distinguishing the rule from its closest rival." The v0.12.0 decision was that this binds no one.
  The condensation turned advice into an apparent requirement. *Observation*: no evidence that it
  influenced later writing.

### 4.6 A tension the plan does not yet name

Topic or question titles ("Recognize what another contributor could miss…") give an outline that
says what a subject *covers*. Statement titles said what it *decides*.

- The v0.12.0 evidence (seed review) is that decision-stating titles carried selection fairly well.
- The failure was a member or premise invisible in the title.
- Internal headings could address the failure. Topic titles risk weakening the strength (*inference*).
- No measurement compares the two title styles.

---

## 5. Internal structure within entries: what existed, and the mandated-section precedents

### 5.1 Use of internal headings and other landmarks (measurement)

`supplements/subjects.py` counts level-three entries in `*/docs/design.md` and `*/docs/design/*.md`,
excluding READMEs and test fixtures.

| rev | subjects | median words | ≥300 words | ≥600 | with bold-led paragraph | with level-4+ heading | with Relies on |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| v0.1.0 | 125 | 128 | 24 | 4 | 33 | 0 | 0 |
| v0.12.0 | 917 | 216 | 284 | 48 | 81 | 0 | 607 |
| 0f0fe26db | 644 | 174.5 | 153 | 19 | 77 | 0 | 328 |
| b587c252d | 666 | 164.5 | 157 | 18 | 76 | 0 | 319 |
| HEAD | 617 | 170 | 159 | 18 | 75 | 4 | 294 |

- `git log -G'^#### ' -- '*docs/design.md' '*docs/design/*.md'` finds level-4 headings only in
  test fixtures (e.g. `##too-deep` in the `unsound` mock) and in the four current-branch commits.
- The bold lead sentence is the de-facto internal landmark. For example, model
  `an-entry-is-a-heading-at-the-register-level` opens "**The level is part of the register.**".
  These are author-written claims, statement-shaped like the old titles.
- *Inference*: promoting existing bold leads to level-four headings would not need recovered
  reasoning, since the author already wrote the landmark. This partly qualifies the plan's "a
  mechanical move cannot recover the reasoning needed to supply meaningful headings". Whether such
  headings help a reader more than the bold text is untested.

### 5.2 Why internal sections stayed rare

- The v0.12.0 rule (head-shape fragment) was: "A head is written **as if the design had always
  been so**. Present tense, no dates, no 'formerly' … an opening that motivates a decision by
  describing the state before it belongs in the commit." "**The deliberation is not copied into
  the head.**" This excluded exactly the material the current plan wants in subjects: problem,
  failure evidence, earlier attempts.
- The surviving trace is a single buried sentence. The transcript subject says "The rule is
  learned from a failure: a filter on text substrings once dropped one of the owner's messages
  from a review" (`crates/transcript/docs/design.md:309`, inside an 1,115-word subject).
- That sentence was first written at `c557d35fa` (2026-10-01), about the transcript-conformity
  reviewer. In that original context, the next sentence recorded that on first use "it was the only
  reviewer of six to find a decision recorded narrower than the owner's approval". That incident is
  not near the labels subject.
- The "always been so" rule was removed by `1c50685b4`. Its last trace was the open issue
  `heads-bundling-decisions-recur-as-caught-slips`, which reports 18 caught slips against
  "one decision / as if always so" in one intake.
- Earlier still, the v0.1 extraction plan (parent of `403ea0a6d`, line 166) declined to carry
  designing-together's dated history: "converting 17 sections of dated entries into the
  heading-register shape, for history nobody would re-read". The current plan reverses that
  judgement for *reasons and failure evidence*, though not for dated logs. The difference should
  be stated when settling headings. A "history" heading invites the dated log the earlier judgement
  rejected (*inference*).

### 5.3 Precedent A: mandated issue sections

Rule: v0.12.0 `crates/agent-skills/content/skills/issue-tracking/SKILL.md:62-140`. Code still
present: `crates/model/src/manifest.rs:132-136`, used only for legacy entries via
`Register::legacy_subsections` (`crates/model/src/manifest/registers.rs:82-92`).

The original justifications were explicit:

- "Why it matters … **Without this the register only grows**: nothing can be ranked and nothing can
  be deleted with confidence."
- "What would close it … An issue with no named way to close it is a wish."
- "Every entry states its kind … Without it, a missing section is ambiguous between 'this kind has
  none' and 'the author did not write one'."

Benefits observed:

- **Mechanical extraction worked where the name was fixed.** The standing-state reviewer read
  `### Trigger` of deferred issues.
- **Variance in heading names cost recall.** v0.12.0 issue
  `an-issue-s-re-entry-point-is-read-by-no-review.md`: a re-entry point "sits in a paragraph, not
  in a `### Trigger`, and its kind is not `deferred`, so a reviewer that reads only the triggers of
  deferred issues does not read it". The title listing had to accept "a `### Re-entry` or
  `### Re-entry point` subsection or … a paragraph that names a re-entry point". `grep -rln '^### Re-entry'`
  found seven entries carrying one on 2026-11-11.

Costs observed:

- *Owner report* (`docs/working-design.md` Q515–519, added in `50cc2fa94`): "agents sometimes treat
  the former closure section as authority for the exact fix."
- *Measurement* (`295007e2e`): 68% of issue words sat outside `## Summary`, `### Why it matters`,
  `### What would close it` and `### Trigger`. The same message says "nothing checks what
  `## Summary` holds".
- Current recorded rationale (`crates/check/docs/design/registers.md:94-97`): "Readers deciding
  whether to investigate need a quick explanation. For a small observation this may be everything
  worth saying. Requiring further sections invites repetition or speculation about a solution
  before investigation."

Replacement (Q515–519): a required introduction before any further heading, then free sections and
an optional final Supplement. "When migrating, preserve the information that matters without
repeating the introduction or rewriting useful sections solely for uniformity."

### 5.4 Precedent B: the fixed plan outline

- Origin: `c557d35fa`, `##structure-ready`: "A plan document's layout, its section titles and its
  order are fixed … This is the shape a structure for plan documents … can read without rewriting
  them." The structure was imposed for an anticipated future consumer.
- Rule at v0.12.0, planning SKILL lines 159–215: "A section a document owes and has nothing to hold
  says so in one line rather than being omitted, so a reader can tell an empty section from a
  missing one."
- Retirement: `docs/working-design.md` at `50cc2fa94`, lines 1513–1567 (Q281–285). It
  distinguishes three uses of structure, which is directly reusable for the present decision:

  | Use | Question it asks |
  | --- | --- |
  | Discover and relate documents | Which documents should be discoverable, editable and subject to current checks? |
  | Address a particular item | Which references actually help a contributor follow an argument or locate a commitment? |
  | Prompt consideration of a subject | "Does a reader or tool use the position or presence of this section? Would an example or a design question help the author more?" |

  - Conclusion: "A complete list of headings cannot establish that the reasoning is sound … Offer
    outline examples. Move away from mandatory section outlines while retaining useful navigation
    and references."
  - Consumer check: "One concrete consumer of a plan heading is the audit seed selector …
    Preserve the useful selection behaviour or replace its input explicitly when relaxing outlines."
  - Q418–421 (lines 2298–2330): "Avoid assigning identifiers to every heading or prescribing a
    sequence of sections."

### 5.5 Precedent C: slots that duplicated or rubber-stamped

| Slot | Evidence | Source |
| --- | --- | --- |
| Intake `Default` + `Outcome` lines | 58/58 Defaults repeated Outcomes (2026-10-31). 129 of 132 Outcomes "decided by the session" (2026-11-07). | v0.12.0 `crates/agent-skills/docs/open-issues/a-decided-intake-section-repeats-its-outcome-as-its-default.md` |
| Owner ruling per intake finding | 305 of 356 Outcome lines began "approved" or "accepted" (60 analyses through `6f75bc98`). | `workflow-experience.md:148-149` |
| Acceptance criteria section | About 49 of 61 criteria were completeness checks a review already reports. About 3 measured the built result in use. | `rejected@…@criteria-as-they-stand`, `criteria-removed`, v0.12.0 `rejected.md:593-608` |
| Goal body bound of 2–4 sentences | 9 of 31 goals broke it, and 51 of 129 sentences ran over 40 words. | `rejected@…@goal-body-in-two-to-four-sentences`, `rejected.md:630-635`. Current `goal-one-meaning-any-breadth` keeps "A rigid sentence limit encouraged long sentences." |
| Owner citations as grounds | About two in five owner citations were approvals of the agent's own position. | `rejected@…@head-cites-every-owner-ruling` |
| Alternatives per proposal | "A mode that asks for two or three options gets two or three, and where one shape applies, the others are fabricated." | v0.12.0 `design-skill-and-heads.md:154-180`. Current `participation.md:73-78` keeps "An alternatives quota rewards inventing weak options". |
| A required table in a discussion | Haiku 4.5 "reproduced the requested table, introduced states outside the declared set and dropped open threads", illustrating "the difference between following a format and tracking the discussion". | `workflow-experience.md:12-15` |

### 5.6 Precedent D: the general rule now lost

v0.12.0 `crates/agent-skills/docs/design/how-installed-text-changes.md:149-170`,
`##capabilities-not-structure`:

> A structure an instruction imposes on the work has the same cost as a rule added for one gap: a
> fixed sequence, count or mapping between a unit of the work and a unit of what the work produces
> meets another instruction that needs that unit to vary … So the installed text imposes no
> structure the work does not need, and a contradiction a structure causes is answered by removing
> structure rather than by adding a rule.

*Measurement* cited there: "In one revision of designing-together, 34 edits produced 10 interaction
defects."

The open issue `no-head-argues-where-the-rule-against-unneeded-structure-applies` records four
statements once held in a goal. Statement 2 says the rule "does not bear on … a structure that a
command or the checker carries out". In other words, mechanically consumed structure was the
recognised exception.

The head disappeared at `25ec38900`. The issue was deleted at `1c50685b4`. Neither the current
register nor the handbook states the principle in general form. Only its `structure-the-flow`
instance survives.

### 5.7 The positive model: `## Supplement`

Source: `295007e2e`. Current `design@methodology@an-issue-supplement-holds-what-no-verdict-needs`
and `design@query@show-prints-whole-unless-asked-without-supplement`.

- It is optional.
- It has one fixed name and a checked position (nothing at level ≤2 after it).
- It has a named consumer (`show --without-supplement`, formerly the searcher's cut).
- It has a placement test phrased as a reader's decision: "unless a reader needs it to decide
  whether a work closes, touches, worsens or depends on the issue".
- It came with a premortem cause: something placed there that a verdict needed.
- The test applies only "when an entry is written or edited, so an entry written before it
  conforms as it stands".
- Rivals ruled out: a summary-only read ("nothing checks what `## Summary` holds") and a checked
  word bound ("no measurement gives a threshold").

### 5.8 Conformance on touch: the cost of applying a shape rule to old entries

v0.12.0 `design-skill-and-heads.md:441-503` (`##existing-heads-on-touch`, `##pre-harvest-conformance`):

- *Measurement / analysis*: "removing one citation from a head that bundled five decisions with 26
  citing sites led to nine new heads, three review rounds of the decision-record axis and the
  re-pointing of the 26 sites".
- *Owner report*: conforming in the harvest "brings into the harvest work nobody planned, often
  hard to do properly there".
- The rule limited unplanned changes to "only the statements the change writes, moves or makes
  false", and opened every older debt as an issue.

Implication: a heading requirement for "newly authored subjects" needs a definition of when an
edited old subject becomes "new". Otherwise the old touch-cascade returns (*inference*).

---

## 6. Organisation: subjects, areas, directories, navigation and introductions

### 6.1 Level-two headings were operational units

v0.12.0 `crates/query/docs/design.md:253-285` (`##cluster-rooted-at-a-subject`):

- Design units "are its level-two subjects". Clusters added cited rejected entries and citing
  issues and tripwires.
- Rooting at goals reached 342 of 677 entries. Rooting at subjects reached 663 and 706.
- "159 heads cite one another in one cycle."

v0.12.0 `what-earns-a-record.md:494-540` (`##subject-split-standard`):

- A subject was split when its cluster exceeded the bound, or "when its heads answer questions
  about parts that change apart".
- "Citations between heads give no split point, since most subjects are one connected group."
- "A split moves headings and decides nothing."
- Thaum's state-model subject held 55,103 words (`edd2cb5d`).

Owner reports in the rejected register (`rejected.md:465-480`):

- A cut "by quantity alone would most likely make an agent read unrelated entries and read a
  subject in part, while a subject's kept and rejected entries have to be read together".
- "A subject of more than 60 entries is probably not divided enough."

The foundations reinterpreted the word: "subject" is now the level-three entry and the old
grouping is the "group" (Q476–480: "The old guidance assigned much of this organizing role to
level-two headings … Combining that entire section would bury several independent answers").

### 6.2 Directory shape

- Origin `2f193e870` (2,184-line thaum-engine file). Conversions `246d7966c` (3,208 lines → 16
  subdocuments, longest 292) and `439acbf63` (3,707 → 15, longest 556), each "above what a session
  reads in one pass".
- The conversions preserved slugs and bytes, verified by sorted-line equality. History continues
  through `git blame -C` and `git log -G'<slug>'`, not `git log -L`. Plans to move text should
  record the same caveat.
- The README "holding the former introduction" was the start of the introduction-delivery problem.
  File-level prose moved away from the entries it introduced.
- `439acbf63`: a split by installed skill was rejected by measurement. Of 167 heads, 117 named no
  skill. This is a counterexample to organising by a single obvious key.
- *Owner report* (recording.md): agents extending a single file rarely convert it. The supporting
  evidence is that both conversions happened only at 3,000+ lines, in dedicated commits.

### 6.3 Navigation order mattered mechanically

`crates/query/docs/design.md` `##audit-inventory` (HEAD): "Within a register the first README link
to each file sets its place … An unlinked file still contributes its entries after the linked files
in path order. Using the links alone would hide just the entries a reader might miss."

`crates/check/docs/design/registers.md:72-86` explains why the README must link every
subdocument: "a subdocument nobody links is a home nobody finds", and a bullet list because "a
table grows painful to edit as soon as a row outgrows a short sentence".

### 6.4 Introductions

- v0.12.0 `crates/query/src/graph.rs:1-24` and `##goal-context-once`: goal agents were given "the
  file's prose above its first goal and … the home's `README.md`, given once per agent", because the
  README "holds what the goals share, such as the definitions of their terms … a goal graded without
  it is read with its words in their common sense".
- Design clusters were *not* given their file or README introductions.
- Q235 (working design): "A reader retrieving F2 alone needs to know it applies independently of
  workflow adoption … Examine how to deliver relevant group context without adding it to the
  previous goal or repeating it in each maintained entry."
- Verified on the input revision:
  - `cargo klarch show design@methodology@grounds-for-a-choice` prints the subject with its
    level-four headings, but neither the area title and introduction ("Goals tell contributors which
    outcomes matter…") nor the group heading.
  - `cargo klarch partition design --anchor methodology --heading "Discovering valuable knowledge" --bodies`
    prints an inventory of titles and the group name per row, then the bodies.
  - Internal headings appear only inside bodies, not in the inventory.

Implication: a reader scanning the partition inventory, which is what a delegating session reads,
gains nothing from internal headings today. They help only someone reading the body or an editor
outline (*observation plus inference*).

---

## 7. Required and optional metadata

| Element | Required? | Reader / consumer | Observation |
| --- | --- | --- | --- |
| Issue `kind` frontmatter | Required, closed list | `issues --kind` filters, and the reader judging absence | Justified by making absence interpretable (§5.3). Old kinds are kept distinct in migration: "A todo might express either a possibility or a commitment" (`registers.md:141-146`). |
| Issue introduction | Required (since 50cc2fa94) | Relevance judgement, listings | Replaces mandated sections. "An empty introduction followed by an arbitrary section remains an error." |
| `## Supplement` | Optional, fixed name and position | `show --without-supplement` | Positive model (§5.7). |
| `**Relies on:**` | Optional | `relies-on-list` checks, reversal reading | 607 of 917 subjects at v0.12.0, 294 of 617 at HEAD. Current handbook: "Silence leaves the question open." Q496–499 allows the list to be the only citation. |
| `**Applies to:**` on principles and assumptions | Required (missing is a finding) | Stated as "the record search reads the list of these two kinds alone" (`crates/check/docs/design/registers.md`, `##labelled-lists-checked`) | **Stale premise**: the worklist and record search were removed at `5f883f650`. `crates/query/src` reads no `Applies to` outside test fixtures, and the handbook bundle never mentions it. `crates/model/docs/design/registers.md:85-87` gives a second, human reason: it "replaces the placement by Component that a design home gives a head". *Observation*: a required field whose recorded mechanical consumer is gone. |
| Level-3 slug in design | Required | Entity table, citations | §3. |
| Level-2 group id | Proposed mandatory | Citation, partition `--heading` today by exact text | Group text is currently lookup text. Renaming a group changes selection (recording.md). |

The `Applies to` case illustrates the risk of making structure *required for a consumer*. When the
consumer goes away, the requirement remains and its stated rationale becomes false while still
checked (*observation*).

---

## 8. Assumptions about readers found in the record

| Assumption | Source | Consequence then |
| --- | --- | --- |
| "Sessions reach files by grep and partial read" | `de820a4f8`, `##scope-and-distance` | Quote and claim must sit in one level-3 subsection within `MAX_DISTANCE` lines. Headings bounded what a reader would see together. |
| A heading is "findable by a search for lines opening with `#`" | `##headings-open-with-hash-marks` (HEAD `entities-and-headings.md:143-176`) | Setext and containerised headings are reported. Headings are the grep-navigable skeleton. |
| A file above about 3,000 lines exceeds one pass | `246d7966c`, `439acbf63` | Directory conversion. |
| Shell reads are truncated silently | v0.12.0 issue `a-searcher-takes-a-truncated-shell-read-for-its-whole-work-list`: two of 25 searchers graded lists after seeing about 40% / 2 KB previews | Readers act on partial views without knowing it. |
| Claude Bash returned the first 50 lines of a 3,000-line file | `workflow-experience.md:17-23` | Delivery size limits. |
| "Seven of the first 27 reports said the reader could not finish the document" | `workflow-experience.md:79-81` | Deliberation moved out of searched documents. |
| Readers may be non-native speakers, so use short sentences | v0.12.0 PRIMER "Working prose" | Plain-English style. |
| Cold reader: "Anyone who did not witness the work must be able to reproduce … from the entry alone" | v0.12.0 issue-tracking `cold-reader-standard` | Long issues "on purpose", later moved to the Supplement. |
| A reader changing code scans "the heads on its subject … where each head's title states its decision" | v0.12.0 PRIMER `Read the record of code before changing it` | Titles as the index for code-change reading. |
| "Prose about how to write prose is unbounded" (owner) | parent of `403ea0a6d`, `docs/plans/v0-1-extraction.md:1541` | Caution against growing writing rules. |

Implication (*inference*): the strongest historical reader-model argument *for* internal headings
is partial and grep-based reading. A heading that names a premise is what such a reader finds or
lands on. The strongest argument against a *requirement* is the format-following evidence in §5.5.

---

## 9. Evaluating a required internal-heading rule for new design subjects

### 9.1 What internal headings could convey, by evidence

1. **Expose a premise or member the title omits.** This addresses the recorded seed-review miss
   kind (§4.3) and the buried transcript incident (`transcript-labels-in-code`). The support is
   indirect. Nothing in history tested internal headings against those misses, and today no
   scanning reader sees internal headings outside the body (§6.4).
2. **Mark a change of purpose**: example, failure mode, argument or response. These are the
   current worked examples. A cold reader has not yet tested them (plan, recording.md).
3. **Make an alternative's status clear on arrival through search.** Q500–504: "Use headings and
   prose that make the alternative's status clear even when a reader arrives through search." This
   matters more now that `rejected.md` content moved into subjects (`47230a406`).
4. **Give grep-based and partial readers landmarks** (§8).
5. **Give a future tool something to extract.** As with `### Trigger`, a fixed heading name allows
   mechanical listing. This would justify fixed *names*, not mere presence. It needs a named
   consumer, which does not exist today.

### 9.2 Perverse incentives, by evidence

1. **Filler and fabrication when the slot does not fit the case.** Strongly evidenced: the
   alternatives quota, Default/Outcome 58/58, criteria 49/61, approvals 305/356. A subject whose
   point fits in one sentence (`statement-precedes-the-slug`) would get generic headings. The plan
   already says these "give the reader little" (model-recovery.md).
2. **Unintended authority of a named slot.** *Owner report*: the closure section was read as the
   prescribed fix. A heading such as "Response" or "What to do" inside a design subject could be
   read as a binding commitment where the text describes today's mechanism. Q476–480 warns:
   "Describing it creates no commitment to retain it."
3. **Speculation to fill a section.** `registers.md:96-97`: "Requiring further sections invites
   repetition or speculation about a solution before investigation." For design: required "Limits"
   or "Failure modes" headings invite speculative warnings. The tripwire census judged about 45 of
   64 watched failures were "caught anyway" (`workflow-experience.md:118-119`).
4. **Review pressure growing the structure.** Title tests produced 51- and 54-word titles. A review
   criterion that headings "expose the premise" would push each finding into another heading.
5. **Format compliance standing in for substance.** Haiku produced the requested table while losing
   threads. "A complete list of headings cannot establish that the reasoning is sound" (Q281–285).
   The checker can only verify presence or count. "Nothing checks what `## Summary` holds."
6. **Heading text becomes interface.** Group names are already lookup text. Statement headings get
   quoted (12 restatements). Unstandardised headings forced fuzzy extraction (Re-entry variants).
7. **Migration and touch cascades** (§5.8), plus split disputes. One-decision tests produced 7
   disputes across PRs 106/114/117/118. Section-boundary disputes are the analogous risk.
8. **Splitting pressure.** If headings are mandatory, short subjects may be merged so the headings
   have something to hold, or long ones fragmented. The record already warns that forced splits led
   to "repeated text or excessive citations" (current `partition-by-argument`, owner report).

### 9.3 Criteria the history supports

These are offered as decision criteria, not as a recommendation to adopt.

- Prefer **guidance with examples** over a mandatory outline. Q281–285 did this for plans, and
  `structure-the-flow` for discussions.
- If anything is **required**, require it only where a named reader uses its *position or name*.
  Phrase its content test as a reader's decision, following the Supplement model. Consider applying
  it only on write or edit, with a stated rule for when an old subject counts as touched.
- Distinguish a requirement on *presence* (checkable but hollow) from a requirement on *function*
  (reviewable but subject to review creep). The 51/54-word history argues for a single
  "does it mislead or hide" test in review rather than multiple binding tests.
- Before requiring headings, decide whether any tool will expose them. Today the partition
  inventory and `show` header expose titles only. An outline command listing internal headings, or
  partitions showing them in the inventory, would give headings a reader (*inference*).
- Consider existing bold lead sentences as a lower-cost landmark already used in 75 subjects. One
  could recognise them or promote them, rather than introducing a new mandatory form.
- Keep the reason for any rule *with* the rule. Several of the losses above happened because a
  measured rationale lived in a register that was later condensed or removed.

---

## 10. Historical and current cases compared

| Case | Then | Now | What changed in what a reader can recover |
| --- | --- | --- | --- |
| Why statement precedes slug | `de820a4f8`: outline is the index, plus the bug when requiring text after slug | `statement-precedes-the-slug` keeps one sentence. The bug is kept separately in `a-slug-is-read-anywhere-in-its-heading`. | The *reader* (editor outline, seed reviewer) is no longer named. The seed reviewer is gone. |
| Unslugged heading | Tripwire incident with reproduction (`1439e49d7`) | Generalised to "a decision written without a slug" | The concrete reproduction and the reviewer's workaround are lost. Recoverable via `git log -S'heading-register-entry-level-undeclared'`. |
| Transcript filter incident | `c557d35fa`: in the reviewer's rationale, next to "only reviewer of six to find…" | One sentence at line 309 of an 1,115-word subject | The incident is buried, as the plan notes. Its sibling evidence is elsewhere. |
| Title rules | 5 heads with measurements (v0.12.0) | Condensed (0f0fe26db, with drift), then removed (1c50685b4) | The 51/54 count survives in grounding only. "Advice binds no one" is lost. |
| Structure principle | `capabilities-not-structure` with 34→10 measurement | Only the `structure-the-flow` instance | The general rule and its mechanical-structure exception are lost. |
| Issue sections | Mandated, with argued purposes | Introduction required, sections free, legacy reader kept | The reason for removal is recorded (owner report plus `registers.md:94-97`). The *benefits* (Trigger extraction, absence informative) are not recorded alongside it. |
| Plan outline | 18/5 fixed headings for a future structure | Free, with examples | Q281–285 table preserved in the deleted working design (`50cc2fa94:docs/working-design.md:1513-1567`). Not checked: whether it reached a maintained home. |
| Introductions | Goals intro and README delivered once per goal agent | `show` and `partition` deliver none | The plan already proposes delivering them. The v0.12.0 mechanism is a precedent. |

---

## 11. Uncertainties and coverage gaps

- **Thaum, ventus and rootpoint repositories are not in this history.** Paths `path@thaum@…` and the
  design files where thaum's `### Why each part is the way it is` lived could not be read. Thaum
  retrospective claims (heads split over several passes) are known only through quotations here.
- **designing-together's own record**, including the "six-slot entry format" replaced on
  2026-08-04, is in an archived external repository. The slots and the reason for replacing them
  are not recoverable here.
- **Owner transcripts** were not consulted. Several statements rest on owner reports as recorded by
  agents. Q515–519's "agents sometimes treat the former closure section as authority" has no cited
  instance.
- **The deleted working design** (`docs/working-design.md`, last full at `50cc2fa94`, 3,242 lines):
  I read the sections on goals, recording, planning, issues and alternatives. I did not read every
  section. I did not verify which parts reached maintained homes after `3cf8078f3`.
- **Retrospective reports** (deleted at `a8ed65cfe`, `dd13763ab`, `a973e5cb5`, `27afc4a68`,
  `1c59b37d8`): sampled by grep for title, heading and outline only. Other relevant instances may
  exist.
- **Measurements are mine and approximate.** `subjects.py` splits on ATX headings outside
  backtick fences. It counts words by whitespace, counts "bold-led" paragraphs crudely (excluding
  `**Relies on`), and excludes README files and `tests/projects`. v0.1.0's count covers only 5
  files.
- **No evidence compares reading outcomes** with and without internal headings, or with statement
  versus topic titles. All historical evidence concerns *other* structures: issue sections, plan
  outlines, titles and slots. Applying it to design-subject headings is analogy.
- **The `Applies to` stale-premise observation** rests on the absence of non-test readers in
  `crates/query/src` and the handbook bundle. Some other component might read the list. I checked
  `crates/query/src` and `crates/model/src/records.rs` only by grep.
- I did not check whether the plan's "All 40 areas … appear in simple inline links" holds.
- Commands run: `git log`, `-S`, `-G`, `show`, `grep`, `ls-tree`; two read-only `cargo klarch`
  invocations (`show`, `partition`) on the existing release build; `subjects.py` on five revisions.
  No background process remains.

## Appendix: reproduction

- `python3 -I supplements/subjects.py <checkout> <rev>` for revs `v0.1.0 v0.12.0 0f0fe26db b587c252d HEAD`.
- Level-4 history: `git log -G'^#### ' -- '*docs/design.md' '*docs/design/*.md'`.
- Key reads, all `git show <rev>:<path>`:
  - `v0.12.0:crates/agent-skills/fragments/head-shape.md`
  - `v0.12.0:crates/agent-skills/docs/design/design-skill-and-heads.md`
  - `v0.12.0:crates/agent-skills/docs/design/record-search.md`
  - `v0.12.0:crates/agent-skills/docs/rejected.md`
  - `v0.12.0:crates/agent-skills/docs/design/how-installed-text-changes.md`
  - `v0.12.0:crates/agent-skills/content/skills/issue-tracking/SKILL.md`
  - `v0.12.0:crates/query/src/graph.rs`
  - `50cc2fa94:docs/working-design.md`
  - `3fbacb6f5^:crates/agent-skills/docs/open-issues/the-seed-review-leaves-out-entries-that-bear-on-the-work.md`
  - `0f0fe26db:crates/methodology/docs/design.md`
- Commit messages: `de820a4f8 2f193e870 cf9d13bba 1439e49d7 49a02fd4a d109ab744 c557d35fa 403ea0a6d 246d7966c 439acbf63 295007e2e 50cc2fa94 1c50685b4`.
