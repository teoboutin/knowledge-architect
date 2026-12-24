# Mechanical search, exploration and selection: what the history establishes

Input revision: `9fc1055f8` (“Recover what readers could find through older record
conventions”). All revisions below resolve in the checkout. Paths are relative to the
repository root. “L<n>” refers to a line of a file at the revision named.

## 0. How to read this report

Evidence is labelled throughout:

- **[I] Incident**: an observed event in real work, with a source that records it.
- **[M] Measurement**: a count taken over real records or runs, with its corpus. Most were
  taken by throwaway scripts; where a script survives it is in a commit message.
- **[O] Owner report**: the owner's account or belief, recorded in a transcript or design entry.
  Not independently checked.
- **[P] Proposed mechanism**: an explanation an issue or design entry offered for an incident.
- **[N] Inference**: my own interpretation for this report.

Method. I read the current plan (`docs/plans/engineering-knowledge/*.md`), then traced the
retrieval machinery through history with `git log -S`, `--diff-filter=A/D`, `git show` of
deleted issues, plan specs, deliberations, committed transcripts and commit messages that
hold measurement scripts. I ran `cargo klarch partition design --anchor methodology
--partitions 3` at the input revision, and tested how the current binary treats a legacy
`search-whole-for` declaration in a throwaway project in scratch. I did not read Thaum or
any path outside the checkout, and I did not re-run any historical measurement script.

## 1. Executive summary

1. **The retrieval machinery went through six designs in ten weeks**, each motivated by a
   specific failure of the previous one. Most of the underlying problems persist; most
   of the machinery is gone. The current `partition` (`crates/query/src/partition.rs`)
   keeps register/anchor/heading selection, source order and balanced contiguous splitting.
   It drops subject grouping as a unit, neighbours, attached alternatives/issues, context
   delivery, title listings with triggers, seeds, coverage checks and the custom-register
   rule. Section 2 gives the timeline. Section 4 lists each capability with its evidence.

2. **The strongest quantitative evidence on what to read is preserved nowhere in the
   current tree.** The Dec 4 “scoped record search” study (K01–K49 here, S1–S16 in Thaum)
   measured recall of independent direction changes against cost for seven selection
   variants. It also classified why misses happened. At HEAD, `git grep` finds none of these
   figures outside `CHANGELOG.md`. The knowledge-recording plan's two-sentence summary was
   deleted with the plan in `3cf8078f3`. The figures survive only in
   `df9ea6de2:docs/plans/specs/scoped-record-search/deliberation.md` (arg-11 to arg-16),
   `0f0fe26db:crates/query/docs/rejected.md` and the commit message of `6c4ac13c5`.

3. **Misses were mostly “by subject”, not “by reliance”.** [M] Of 16 direction changes the
   one-hop citation selection missed, 5 contradicted a general rule, 5 were seed omissions,
   3 were uncited firm reliances and 3 were shared mechanisms or premises held in no entry.
   The titles showed the collision's subject in 8 and perhaps in 6 more
   (`df9ea6de2:…/deliberation.md` arg-13 and arg-15; transcript `transcripts/1.txt` L805–810).
   The record's grouping and titles therefore carry retrieval value that citations and
   `**Relies on:**` lists do not. This bears directly on the heading and group decisions.

4. **Titles carried most of the cheap recall, under a convention that no longer holds.**
   [M] A title-only pass costs about 7% of the record's words. In its one real trial it named
   27 of the 38 non-seed act verdicts of a whole-record search, using about 0.22M tokens
   against 3.7M (`transcripts/1.txt` L1469, L1794, L1803–1804). The owner had first rejected
   title-based filtering as “bad practice” (`4d6d0f422`, arg-27). The owner withdrew that
   because “one-decision-per-head yields focused heads whose titles state their decision”
   (`transcripts/1.txt` L1771). The two recurring kinds of seed-review miss were
   a title stating only a head's first member or subject, and a visible title or
   re-entry clause the reviewer did not name (`3fbacb6f5^`, the seed-review issue). Current
   subjects merge several decisions under short imperative titles. [N] That weakens the
   premise behind the cheap title pass. It strengthens the case for an outline of internal
   headings, but only if those headings expose premises and members.

5. **Neighbour expansion was costly for its yield, but the yield was not zero.** [M] Over
   29 design searches, seeds produced 170 act verdicts from 501 graded entries, and
   reviewer pull-ins produced 96 from 755. Neighbouring heads produced 36 from 1,445,
   neighbouring issues 28 from 1,475 (46% of all words graded) and neighbouring
   alternatives 3 from 985 (`v0.12.0:crates/query/docs/open-issues/the-rejected-entries-a-selected-head-cites-yield-few-act-verdicts.md`).
   One-hop V1 reached 56% of direction changes at about 12% of words. Whole level-two
   subjects reached about 75% at about 36% of words. Whole Components reached about
   87% at about 57% (arg-15, arg-16).

6. **Mechanical coverage checks verified form, not reading.** [I] Two searchers graded
   whole lists after seeing about a third of each, and `worklist --verify` passed both
   (`crates/orchestration/docs/open-issues/a-searcher-takes-a-truncated-shell-read-for-its-whole-work-list.md`).
   Whole agents graded everything `unrelated` (4 of 18 and 6 of 18). Closing sections of
   16 of 18 reports went unread, two of them relevant (`0f0fe26db:crates/query/docs/design.md`
   `##closing-sections-file`). Whole-record reading still missed entries by judgement
   (5 standing entries, K23, 21 intake instances). This is the well-founded basis for
   retiring mandatory verdicts (`5f883f650`: “A membership check of a worksheet says
   nothing about the soundness of the answer”).

7. **Custom-register knowledge is now dropped at upgrade with a bare parse error.** [M, my
   test] A manifest carrying `search-whole-for` makes both `klarch check` and `klarch
   migration` fail with `unknown field 'search-whole-for'` and no advice. The CLI changelog
   (`crates/cli/CHANGELOG.md` L66–69) tells adopters to move the condition into their
   investigation method, but nothing points them there at the moment of failure.

8. **Current partitioning splits groups the plan wants kept together.** [M, re-run] At
   HEAD, `partition design --anchor methodology --partitions 3` splits “Investigation and
   review” across partitions 1 and 2, as model-recovery.md reports. `register-partitions`
   says “Keep contiguous groups together”, but `split()` cuts at entry midpoints with no
   regard for group boundaries. [N] The wording reads as group-preserving and the code
   is not. The partition also sorts by file path, while `audit_inventory` follows README
   link order. The two current consumers of document structure use different orders.

## 2. Timeline of retrieval designs

| When | Revision | Design | Motivating problem (evidence class) |
| --- | --- | --- | --- |
| 2026-10-02 | `v0.1.0` (`83b2cdb2f`) `crates/agent-skills/content/skills/design/SKILL.md` L376–392 | Main session “Ground first”: reads goals, design homes, rejected, READMEs of every Component the question touches, `issues`, `tripwires`, `show` per bearing entry | Baseline |
| 2026-10-06 | `4fb29beee` spec `standing-entry-search`; issue at `4fb29beee^:crates/agent-skills/docs/open-issues/standing-entries-are-searched-in-the-main-session.md` | Subagent reads every issue and tripwire in groups of ≤60. Session reads returned entries whole | [I] Thaum pin move to 0.3.0 missed a deferred issue whose trigger was “the next move of the pinned version”. [O] Searching is expensive for the main session's context. The owner's clause: the subagent finds the entries and the session reads each one in full |
| 2026-10-19 | `46120589e`, head at `91565fcfc:crates/agent-skills/docs/design.md` L923 | Design-entry searcher, one agent per Component, cut by whole level-two subjects, no numeric bound | [O] “grouping by quantity alone would most likely make an agent read unrelated entries and read a subject in part, while a subject's kept and rejected entries have to be read together” |
| 2026-10-25 | `4d6d0f422` spec `docs/plans/specs/grounding-worklist.md`; built `17c1b5b48`; harvest `5d8199f45` | One whole-record search: clusters rooted at level-two subjects with attached alternatives, issues and tripwires; goals as context; residual per anchor; 25k-word packing; `worklist --verify` | [O] arg-1: “the work list … is left a bit to judgement and requires manual steps which often miss items”. [I] 5 standing entries missed in two pieces of work (`4d6d0f422:crates/agent-skills/docs/open-issues/the-search-before-the-work-missed-standing-entries-in-two-pieces-of-work.md`) |
| 2026-12-04 | `df9ea6de2` spec `scoped-record-search` (README, deliberation, transcript); code `644fe4e2b`; harvest `6c4ac13c5` | Selection = seeds + one hop both ways + attached standing entries + pull-ins + all goals + scoped principles; seed review over a title listing; `search-whole-for`; `**Relies on:**` | [O] Searches cost 2–5% of weekly quota at any scope (arg-1). [M] A search averaged 1,127 entries and 298k words. One search used 26 agents and 3.7M tokens. Recall measured (Section 4.2) |
| 2026-12-10 | `a1de756c3` | Session runs `--titles/--out/--verify`; one seed reviewer reads an uncut listing; reviewer additions read alone (no neighbours) | [M] Command agents cost 6.8% of search cost and multiple seed reviewers 13.2%. Neighbours of reviewer additions were 27% of words for 11 of 346 act verdicts |
| 2026-12-14 | `v0.12.0` (`496e6a506`) | As above, recorded in `crates/agent-skills/docs/design/record-search.md` and `crates/query/docs/design.md` | [I] 11 misses in 6 of 11 workflow files (seed review) |
| 2026-12-17 | `e016a756f`, `25ec38900` | Grounding search driven from the Rust binary; guidance in `crates/methodology/src/guidance/ground.rs` | Executable workflow |
| 2026-12-18/19 | `d29a5766c`, `b6c34d3de`; plan `exploration-selection` | Typed principles and assumptions selected by applicability; a malformed scope is selected conservatively | [I] Misspelled Component name silently dropped a principle from a successful worklist (exploration-selection, Fixtures) |
| 2026-12-19 | `0f0fe26db` | Snapshot: query design L134–736, rejected.md, ground.rs | — |
| 2026-12-19 | `3559fc434` (`docs/working-design.md`, Q380–384); `69b21d6ac` `partition.rs`; `5f883f650` retirement | Exploratory search vs systematic examination; partition; worklist, verdicts, seeds and `search-whole-for` retired | See Section 4.6 |
| 2026-12-20 | `3cf8078f3` | Foundations plans, including their summaries of measurements and transcripts, deleted | — |
| HEAD | `9fc1055f8` | `partition` + prose investigations + `show` + handbook guidance | — |

## 3. What was actually measured (corpus and status)

| Corpus | Where defined | What it supports | Reproducible from repo? |
| --- | --- | --- | --- |
| K01–K49: 49 record searches here, 2026-11-10 to 12-02 (45 for size, 3 set aside, 34 independent direction changes outside one intake) | `df9ea6de2:…/README.md` Names; scripts in `6c4ac13c5` message (“The scripts of the measurements”) | Size and recall of V1, V1a, V2, V3, VF, VC. Miss causes. Title tally | Partially. Generated lines come from commit messages. Seeds came from harness transcripts on the owner's machine (`seed_calls.py`). Direction-change classification was “a judgement no script takes again” (agents classified, session verified) |
| S1–S16: Thaum searches from 2026-11-03 | same | V1 reached about half at 16% of words. VC about 87% at 60% | No (outside checkout) |
| 29 design searches and 7 audits, run files read 2026-12-10 | `a1de756c3` message; query issue on rejected neighbours | Act verdicts by entry kind; cost shares | No (run files under `~/.claude/projects/`) |
| Thaum residual and graph counts at `edd2cb5d`; here at `ed9dd60` | `4d6d0f422` spec arg-9 to arg-61; `fdd6ad7c9` scripts | Cluster reach; goal-rooting failure; packing | Partly |
| 700-entry foundations inventory, 2026-12-17 | `3cf8078f3^:docs/plans/project-foundations/material/transcripts/1.txt` L6465–6935 | A whole-corpus examination was useful for a classification change | Run once |
| Plan at `0b9eb7826`: 14 suggested records vs hops | `docs/open-issues/which-relations-should-guide-knowledge-selection.md` | Reach by relation kind and delivery size | One investigation |

Caveat [N]. “Act verdict” measures what a searcher flagged, not what changed the work.
Entries read as context may have informed judgements without their own verdict, and
nothing measured how often reading an argument prevented a proposal. The knowledge-recording
plan said so explicitly (`3cf8078f3^:docs/plans/project-foundations/knowledge-recording/README.md`
L311–314).

## 4. Capabilities, one by one

### 4.1 Grouping by subject (level-two heading) as a reading unit

**History.**
- Oct 19 [O]: subject grouping comes from the owner's belief that kept and rejected entries
  of a subject must be read together, and that cutting by quantity reads subjects in part
  (`91565fcfc:crates/agent-skills/docs/design.md` L931–935). No measurement.
- Oct 25 [M]: subject-rooted clusters reached 663/677 entries here and 706/801 in Thaum.
  Goal-rooted reached 342/677 and 208/801, because 213 heads cite no goal. Transitive
  design→design membership merged into one cluster of 466–480 entries (a 159-head cycle).
  `4d6d0f422` arg-10, arg-11, arg-30; kept as `0f0fe26db:crates/query/docs/rejected.md`
  `##goal-rooted-clusters`. Counter-argument recorded by the agent at the time (arg-17):
  “a subject is a choice of document layout, not a fact of citation”.
- Oct 25 [O]: the owner wanted no hard size limit, “because reading a cluster whole is
  always gonna be more efficient” (arg-2). The split standard asked writers to split
  oversized subjects. [M] The graph gave no clean split points (arg-33). Thaum's
  state-model subject was one cluster of 160 entries and 355 KB.
- Dec 4 [M]: the variant “every head of the level-two subject of each selected head” (V2)
  selected 32.6% of entries against 9.9% for V1 and reached about 25–26 of 34 direction
  changes against 19. It was rejected on cost, and a title listing covered every subject
  for about 7% of words (`0f0fe26db:crates/query/docs/rejected.md` `##subject-expansion`).
- Dec 17 [I/M]: the redaction case. `design@transcript@term-matched-literally` and
  `…@terms-matched-whatever-their-case` are cited together by one code comment
  (`crates/transcript/src/redact.rs` L322–324). Seeding either one selected the other
  only through a shared citer (`3cf8078f3^:…/transcripts/1.txt` L8526–8550). Both sit
  under the level-two group “The redaction” (`crates/transcript/docs/design.md` L492).
  The knowledge-recording plan warns that merging that whole section “would bury several
  independent answers” (`3cf8078f3^:…/knowledge-recording/README.md` ~L141–147).

**Current state.** `partition` can filter by exact level-two heading text and labels each
entry's subject. It splits by bytes without respecting group boundaries (Section 1 item 8).
Introductions (README, area, group) are not delivered. The plan
(`docs/plans/engineering-knowledge/recording.md`, “Give exploration tools the structure
readers see”) proposes group identity, order and introductions.

**What it enabled [N].** Grouping gave a cheap, author-maintained signal of “same subject”.
That signal matches the dominant miss cause (collisions by subject, Section 4.2) better
than citations do. Its cost came from mandatory whole reading of every sibling, not from
the grouping itself. Under exploratory reading, group membership can be delivered as
sibling titles plus locations at a cost close to the title pass. A group would be read
whole only on demand.

### 4.2 Neighbours (citation hops) and reliance lists

**Evidence.**
- [M] Unbounded walks reach a median 79% (here) and 54% (Thaum) of all heads, so any
  citation selection must stop early (arg-11).
- [M] About half of citations between heads express reliance (46% of 80 here, 50% of 50
  in Thaum). 20% and 30% of firm reliances were uncited, 14 of the 16 here within the
  dependent head's own file (arg-11). Uncited same-file reliance [N] is exactly what
  grouping by subject or area catches.
- [M] V1a (one direction) about 49% and V1 (both directions) 56% of 34 direction changes.
  Reliance sometimes runs against the citation: a general head cites its refinement (arg-11, arg-15).
- [M] Recall and cost by variant: V1 9.9% of entries for 56%, V3 (citers of citers)
  15.5% for about 69%, VF (other heads of each seed's file) 18.0% for about 63%, V2
  (subject) 32.6%/26.5% for about 75%, VC (Component) 51.8% for about 87%
  (`0f0fe26db:crates/query/docs/design.md` `##seeded-selection` final paragraph; arg-12, arg-15).
  [N] VF (“same file”) is the closest historical analogue of “same area document” in the
  new directory model. It bought about 7 points of recall for about 8 points of entries.
- [M] Yield by kind over 29 design searches (Section 1 item 5). Neighbouring issues were the
  largest single cost (976,399 words, 46%) for 28 act verdicts.
- [M] The counterfactual “cite every reliance” rule would have reached about 3 of 16 missed
  changes here and added 4 citations in Thaum. “The misses are mostly by subject, not by
  reliance” (`transcripts/1.txt` L812; arg-13, arg-14).
- [M] Example at `0b9eb7826`: of 14 records an investigation suggested, direct citations
  reached 1, plus a reliance step 6, plus an ordinary step 10, and the old search 13. One
  reliance step meant 158 records and 338.7 KB. An ordinary step meant 315 records and
  686.4 KB (`docs/open-issues/which-relations-should-guide-knowledge-selection.md`).

**Current state.** No hop expansion. `show` gives incoming references for one entry at a time.
The handbook says “Use `show --help` to look up a record and follow its citations”
(`crates/methodology/src/handbook/bundle/investigate.md`). The Dec 19 design kept
“finding both incoming and outgoing citations” as a useful operation
(`3cf8078f3^:docs/plans/project-foundations/design-engineering/README.md` L97–103). No
multi-target reverse lookup exists. Three historical incidents document people scripting
one (`crates/query/docs/open-issues/no-command-lists-the-standing-entries-citing-a-set-of-entries.md`).

**Separation [N].** Useful: bidirectional one-hop discovery, especially upward from a
refinement to its general rule. Costly: delivering every neighbour whole and grading it.
Weakest: attached `rejected` neighbours as separate graded items (3/985). Once alternatives
live inside the choosing subject, that cost disappears by construction.

### 4.3 Seed review and the title listing

**Evidence.**
- [P→M] The title pass was proposed by the owner (arg-5) and shaped by the agent to include
  tripwire firing clauses and issue triggers, “since a title shows neither” (arg-9). Cost:
  about 25,000 words, about 7% of the whole-record load
  (`transcripts/1.txt` L816–823: head/rejected titles 19,468 words, issue titles 4,366,
  tripwire titles and clauses about 1,100).
- [M, n=1] The real-use trial read 1,736 title lines, opened 5 entries and named 27 of
  the 38 non-seed act verdicts (71%) for about 0.22M tokens
  (`transcripts/1.txt` L1469, L1794, L1804).
- [M] Over 30 reviewers reading a whole listing: 1,051 entries named, `show` run on 37,
  peak context 47k–201k tokens, median 138k (`a1de756c3` message). Multiple reviewers
  over cut listings cost 13.2% of searches, with up to 17 reviewers each reading the work
  whole (`rejected@agent-skills@title-listing-cut-by-search-unit`, cited at
  `v0.12.0:crates/agent-skills/docs/design/record-search.md` L330–333).
- [M] Reviewer additions read alone gave 96 act verdicts from 755. Reading their
  neighbours too would have added 11 more for 27% of words (`a1de756c3`).
- [I] 11 misses in 6 of 11 workflow files of 2026-12-05/06. Two kinds: (a) “a title that
  states the rule of a head's first member, or its subject, and not the member or the
  premise the work met”, and (b) a title or re-entry point visible in the listing that the
  reviewer did not name. One miss forced a thread to be rebuilt
  (`3fbacb6f5^:crates/agent-skills/docs/open-issues/the-seed-review-leaves-out-entries-that-bear-on-the-work.md`).
  [P] “a title states a head's rule in the words of its subject, so an entry that bears on
  the work through a member, a premise or a re-entry point in other words reads as off the
  work to a reviewer of titles.”
- [M] Path-derived seeds did no better than chance once cost was matched: 13 of 15 missed
  changes at 58% of words against 12.0 by chance (`rejected@query@path-derived-seeds`).
  [I] In Thaum S4, a direction change removed exactly the files that would have led to it.

**Current state.** The seed-reviewer role survives as generic guidance
(`crates/methodology/src/handbook/bundle/seed-reviewer.md`: “Look beyond the proposed
selection … missing vocabulary, a caller or an earlier decision”). `partition` without
`--bodies` gives an inventory of title, reference, subject and site per entry for one
register. No cross-register listing exists. Nothing includes issue triggers or the
equivalent clause in the new issue form. No listing is the explicit input of a reviewer.

**Separation [N].** The capability that paid off was a single cheap reader scanning every
title in the record against the work. Its success depended on titles that state the
deciding rule (see 4.4). The costly parts were multiple reviewers, verdict bookkeeping and
neighbour expansion of additions.

### 4.4 Titles and the outline

**Evidence.**
- `v0.12.0:crates/agent-skills/docs/design/design-skill-and-heads.md` L226–272,
  `##title-states-the-rule`: the title states the property that admits members, and the
  body names the members. [M] At `eee5176f`, 27 of 189 heads stated an instance as the rule,
  and their histories hold forced rewrites. `##title-misleads-bar` (L274ff) gives the
  purpose: “a session that acts on titles alone, as an outline or a citation shows them,
  does not act against the body”. [M] Tests pushing full scope into titles produced titles
  of 51 and 54 words (`c811787e`).
- `crates/model/docs/design/entities-and-headings.md` L109–112, L128–129: statement before
  slug so “an editor's outline view is the index”. A table row defines nothing because
  “the outline does not list every decision”.
- [O] At Dec 4 the owner reported that titles hold fairly good information to choose what to
  read, better since heads hold one decision each
  (`v0.12.0:…/record-search.md` L300–302). The Oct 25 objection to title filtering was
  explicitly withdrawn on that premise (`transcripts/1.txt` L1672, L1771).

**Current state [N].** Methodology subjects at HEAD carry short imperative titles (for
example “Revisit the question as the work changes”, “Keep the useful result of a search”).
They are redesigned to serve a reader's question and often hold several choices. The
partition run shows 44 such titles in methodology. The miss pattern “title states the
subject, not the member or premise” is now the norm rather than the exception. This
increases the value of the planned internal headings (level four and below) as an
outline, and of exposing them in listings. A generic heading adds little. A heading that
names a premise or failure mode (the transcript-labels example in model-recovery.md) would
directly address miss kind (a).

### 4.5 Context delivery

**Evidence.**
- `0f0fe26db:crates/query/docs/design.md` `##context-entries-given-whole`. A head cited by
  an entry being graded was given whole to that reader when another agent graded it, so an
  issue was judged “beside the head's text”. Otherwise an outside citation was given only
  by its title line.
- [M] Copying every cited goal into every cluster: in 25 agents at `350d4d59`, goals were
  181,458 of 497,444 words read (36%) (`rejected@query@goals-copied-into-every-cluster`).
  Hence `##goal-context-once`: title lines plus one goal agent.
- [O/M] Packing across search units placed 100 of 341 issue/tripwire placements with no
  design of their Component. The owner called this “a major defect”, then narrowed it to
  issues citing a head (`rejected@query@clusters-packed-across-search-units`).
- [M] Fixed agent start cost was about 36,000 tokens, so tiny assignments are inefficient
  (`rejected@query@one-search-agent-per-anchor`).
- Directory README introductions were given once per reader and charged to the load
  (`3cf8078f3^:…/material/harvested/exploration-selection/README.md`, Fixtures). Goal
  README too: “a goal graded without it is read with its words in their common sense”
  (`##goal-context-once`).
- Dec 19 design: “Separate corpus membership from helpful reading context”, “Supply enough
  identifying information for workers to retrieve context as needed”, “Avoid automatically
  copying every neighbour into every assignment” (`design-engineering/README.md` L101, L131–138).

**Current state.** `partition` delivers bodies only, not introductions, context titles or
cited entries. Workers have the checkout and can run `show`
(`crates/orchestration/docs/design.md` `##independent-investigations`).

**Separation [N].** The durable lessons are: (1) separate “what to judge” from “what to
read for judgement”; (2) deliver shared context once per reader, never per item; (3) an
item judged without the design it cites is a real defect; (4) titles plus identifiers are
a cheap form of context when the reader can fetch bodies. With workers able to call
`show`, (4) replaces most whole-text copying. The one structural gap is introductions,
which have no identity and so cannot be fetched by reference.

### 4.6 Coverage, verification and why verdicts were retired

**Evidence of value.**
- Mechanical work lists removed assembly failures. Example: the design audit's seeds had
  been extracted by hand with `grep`, 54 seeds for one slice
  (`##seeds-from-the-plan-s-decided-section`). Shared entries took repeated verdicts
  (200 entries, 365 lines) until each was graded once (`##shared-entry-in-its-most-tied-cluster`).
- [I] A cold reader found 11 slice plans whose audit subjects `--seeds-from` would not
  pick up (`3cf8078f3^:…/material/transcripts/2.txt`, L29852).
- [M] A 700-entry systematic pass (12 agents) produced useful supplements, about 7,600
  words, plus a cross-model difference. Codex found two real defects in model design
  arguments (`3cf8078f3^:…/transcripts/1.txt` L6840–6900). The current methodology keeps
  this: “A complete reading remains useful for changing a classification across the
  entire record” (`crates/methodology/docs/design/investigation-and-review.md` L17–22).

**Evidence of limits.**
- [I] Truncated reads passed verification (Section 1 item 6).
- [I] Whole-record reading missed by judgement: 5 standing entries, all existing before
  their searches (`4d6d0f422` arg-56). In K23 a searcher graded `plain-text-is-no-repair`
  unrelated and it then decided a question. 21 light or unrelated misjudgements across
  13 files and an intake (`v0.12.0:crates/agent-skills/docs/open-issues/a-searcher-misjudges-an-entry-the-work-contradicts.md`).
  [P] “a searcher grades an entry against the words of the draft, so an entry whose subject
  the draft does not name reads as `unrelated`…”.
- [I] Misses from scope that changed after the search: more than 10 instances
  (`crates/orchestration/docs/open-issues/a-record-search-misses-what-is-added-after-it.md`,
  originally `v0.12.0:crates/agent-skills/docs/open-issues/…`).
- [M] 4 of 18 and 6 of 18 agents graded every entry `unrelated` (arg-8).
- [M] Dry runs for the foundations plan would have scheduled 51 search assignments. 15
  runs selected 1,255 entries with repeats and 373 distinct (`transcripts/2.txt` L29948–29976).
- Retirement grounds: `3559fc434` (Q380–384) and `5f883f650` message. A report for every
  selected entry establishes neither that every relevant entry was selected nor that it was
  understood. Show which assignments returned and what workers flagged. Per-entry
  classification belongs only to an operation that needs it.

**Current state.** `operation start` supports optional per-entry classification bound to
frozen identifiers (`crates/orchestration/docs/design.md` L34–46). The handbook separates
exploratory search from systematic examination (`investigate.md`, “Choose a search
approach”). The left-out list and the reviewers' “left out by the search” label are gone.
[N] So is the only mechanism that ever counted the seed review's misses. The deleted issue
already noted that labels sat in commit messages where “no one place reads them”.

### 4.7 Custom registers

**Evidence.**
- [O] Thaum's register of interpretations of an external rule set needs whole reading when
  work touches engine behaviour. A planned game-design register would need reading at nearly
  every technical change (arg-4).
- [M] 32 of 38 Thaum “residual” tripwires guard an interpretation entry
  (`4d6d0f422` arg-51). Each interpretation that the seeds' citations missed was one
  citation away from a seed (arg-14; `0f0fe26db:crates/model/docs/design/registers.md` L31–44).
- [M] In the adopter inventory (`83f8b9414`), 38 of 81 Thaum tripwires are under its rules
  location: “Merely moving all entries to component design would miss the location's purpose.”
- Dec 19 decision: retire `search-whole-for` and move the conditions into project
  guidance. “Add named collections only if actual use warrants them”
  (`design-engineering/README.md` L140–144).

**Current state.** `partition` accepts any register, custom ones included. The handbook says
“Check local guidance for knowledge specific to this project, including custom registers”.
[M, my test] A legacy manifest with `search-whole-for` fails `check` and `migration` on
`deny_unknown_fields` (`crates/model/src/manifest/registers.rs` L244–246). No advice is
given.

**Separation [N].** The capability was a project-declared condition linking a register to
the Components whose change makes it relevant. That is project knowledge a tool cannot
infer. The cost was automatic whole inclusion. A declaration consulted by tools and
readers but not auto-expanded would preserve the knowledge without the cost. The current
prose-only route is acceptable, but upgrade should name where the old value goes.

### 4.8 Consumers of the selection

| Consumer (historical) | What it relied on | Fate |
| --- | --- | --- |
| Design grounding (session) | Act verdicts plus whole reading of acted entries; `owner-question` routing | Replaced by prose investigation |
| Design audit of a slice or spec | `--seeds-from` decided section, `--since` marks of changed entries | Gone. `--since` (“a mark, not a filter … would miss the entries recorded before the work”, `##since-marks-changed-entries`) has no successor |
| Retrospective intake | Clusters/findings as seeds | Gone |
| Conformance reviewers | Left-out list, labelled findings | Gone. The current reviewer brief says look outward |
| Verdict routing | `conflicts` on goal → goal-setting, on design → reversal check; `brings-back` → new argument | Survives as prose in `foundations.md` and `record.md`, not as routing |
| Maintainer changing a premise | `show` reverse lookup (`##a-reference-claims-a-revisit`, `v0.12.0:…/documents-point.md` L5–19) | Kept. Multi-target lookup still missing |
| Audit inventory | README link order, complete model | Kept (`crates/query/docs/design.md` `##audit-inventory`) |

### 4.9 Packing, bounds and scale

[O] The bound rose from 25k to 40k words on the owner's report that agents stay reliable to
about 200–250k tokens (`##worklist-bound-is-40000-words`). [M] Both searches at that bound
peaked under 250k. “No measurement of recall stands behind any value of the bound.” FFD
spreading kept loads at 92–94% of the bound (arg-61). Current `partition` balances bytes
over a caller-given count. [N] That is enough for exploratory assignments. The historical
lesson about bounds is about cost and context, not recall.

## 5. Specific historical-vs-current comparisons

1. **Redaction matching** (Section 4.1). Old: either seed missed its sibling. New: same
   group under “The redaction”. `partition --heading "The redaction"` returns both. The
   section is broad, though, and a reader wanting “how terms match” still needs the
   titles to tell which two of the group's entries answer it.
2. **Methodology Investigation and review** split across partitions 1 and 2 at HEAD (re-run).
   The old cluster rule would have kept that subject whole in one agent unless it alone
   exceeded the bound.
3. **`record-searched-before-the-work`**. v0.12.0 (`…/record-search.md` L729–807) carried the
   owner-approved contradiction, the plain-text-exceptions intake miss, five dated misses
   and the judgement-not-timing argument. HEAD (`investigation-and-review.md` L11–23) keeps
   two sentences of that evidence. It drops the dated instances, the measurement that
   whole-record reading still misses, and the selection recall data. [N] A future designer
   weighing a selection algorithm has no figures to start from.
4. **`search-whole-for`**. Old: a declared, checked condition. New: prose guidance; legacy
   value refused with a bare parse error (Section 4.7).
5. **Truncated work list vs current inventory files.** The current design gives workers
   navigable scratch files and deliberately avoids filling context with the whole partition
   (`design-engineering` L161–166). That is the same exposure that let two searchers skim
   their lists. With per-entry classification optional the check matters less, but a
   coverage request can still be silently half-read. The open issue remains at HEAD.

## 6. Implications for the register/heading model (no semantic search commitment)

These follow from the evidence above. Each states its basis.

1. **Give groups identity and keep group boundaries in partitions** (basis: 4.1 and 4.2;
   subject collisions dominate misses; uncited reliances concentrate in the same file). The
   model should expose group membership, order and introductions so any later selection
   can use “same group” and “same area” as cheap relations. The partition should prefer cuts
   at group boundaries when load permits, and name the adjacent groups when it cuts. The
   wording of `register-partitions` should match what the code does.
2. **Make the outline a first-class listing across registers** (basis: 4.3 and 4.4; the title
   pass yielded 71% of non-seed act verdicts for about 6% of the tokens in its one trial).
   The listing should include titles, internal headings, group and area names, and the
   standing-entry clauses a title omits: issue triggers and re-entry points, or their
   equivalents in the new issue form. This keeps the cheapest proven capability without
   choosing a retrieval algorithm.
3. **Ask more of internal headings than landmarks** (basis: miss kind (a); the outline
   purpose in `##title-misleads-bar`). Where a subject merges several choices, a heading
   should let a title-scanner see each choice, premise or failure mode the subject governs.
   That is guidance for writers, not a quota.
4. **Deliver introductions once per reader and give them addressable identity** (basis:
   4.5; README and goal-home precedent; current lookup omits introductions). Without an
   identity, workers cannot fetch them, and a moved premise in an introduction is invisible
   to reverse lookup.
5. **Keep source form and location for every relationship** (basis: `records.rs` and the
   plan's “How precise should a pointer be?”; multi-target reverse lookup incidents). Any
   later relation kind (reliance, group, area, alternative-of) should be recoverable from
   either end and survive moves. Following only `**Relies on:**` lists would have lost about
   half of the useful edges (4.2).
6. **Preserve the measurements and failure catalogue as design knowledge**, not plan
   material (basis: item 2 of the summary). A short subject in the query or methodology
   register could carry the variant table, miss causes, kind yields and their limits.
   That lets a future selection design start from evidence. It also lets a reviewer notice
   when a proposal reintroduces neighbour grading or mandatory verdicts.
7. **Name the custom-register successor at upgrade** (basis: 4.7 and my test). A diagnostic
   for the retired key pointing to the investigation method would preserve that project
   knowledge. Whether to keep a non-expanding declaration is a separate choice.
8. **Keep “changed since” as a mark** (basis: `##since-marks-changed-entries`; owner arg-50
   and agent arg-56: a delta-only search “would fix nothing”). A history-aware listing that
   marks changed subjects since a revision, without filtering, supports the current
   method's “Revisit the question as the work changes”.

## 7. Counterevidence and tensions

- Grouping is not reliance. [O/M] The owner's original grouping rationale was a belief.
  V2's extra recall was about 6 of 34 changes at 3× cost. Broad groups (“The redaction”,
  Thaum's 160-entry subject) can overwhelm the reader. Groups help as navigation; mandatory
  whole reading of them was poor value.
- Titles fail predictably. The seed-review issue assigns a kind of miss for only three of
  the six files that reported misses. Two were titles stating a subject or first member, and
  one was a visible title or re-entry clause the reviewer did not name. The kinds are “not
  established for the other three files”. An outline helps the first failure, not the
  second. model-recovery.md already says this.
- Whole reading is not recall either. Every whole-record design still missed by judgement.
  This supports not reintroducing exhaustive reading as a safety measure.
- The 71% title-pass figure is one discussion. Its denominator is the act verdicts of a
  search whose own recall was imperfect.
- Act-verdict yields undercount context value (Section 3 caveat).
- Most corpora rest on agent classification verified by one session. The scripts survive,
  but the inputs (harness transcripts, run files) are on the owner's machine.
- The owner's Dec 4 position (misses are small, reviews catch them, cost dominates) was
  [O]. The 11 misses were all caught by later review, with one costly rebuild, which is
  consistent with it.

## 8. Coverage gaps

- I did not read Thaum (outside scope). Thaum-side figures are second-hand from this repo.
- I read the committed transcripts by grep and excerpt, not whole (10,593 + 29 lines in
  project-foundations; 1,850 lines in scoped-record-search). The Q380–393 owner exchange
  behind the Dec 19 retirement is recorded only in summary (`3559fc434`,
  `design-engineering/README.md`). No transcript of it is committed, so the owner's exact
  grounds are unverified.
- I did not re-run the K/S measurement scripts or audit the direction-change classification.
- I did not examine the period v0.2.0–v0.9.0 beyond the standing-entry and design-entry
  origins (Oct 6, Oct 19, Oct 25). Intermediate verdict-format changes (`light-line-keeps-its-reason`,
  `verdicts-split-by-action`) were sampled through their 0f0fe26db heads only.
- The plan's count of internal headings and of the 40 design areas was not re-verified.
- I did not check whether `show` or the planned model already represents groups; my
  statements on that rest on `partition.rs` and recording.md.
- My manifest test used a minimal project (`init` then an appended register declaration).
  It was not a full adopter upgrade.

## 9. Revision index (quick reference)

| Revision | Path / subject |
| --- | --- |
| `83b2cdb2f` (v0.1.0) | `crates/agent-skills/content/skills/design/SKILL.md` L376–392 |
| `4fb29beee^` | `crates/agent-skills/docs/open-issues/standing-entries-are-searched-in-the-main-session.md` |
| `91565fcfc` | `crates/agent-skills/docs/design.md` L923 `##design-entry-search-groups` |
| `4d6d0f422` | `docs/plans/specs/grounding-worklist.md`; `crates/agent-skills/docs/open-issues/the-search-before-the-work-missed-standing-entries-in-two-pieces-of-work.md` |
| `fdd6ad7c9` | scripts of the Oct 25 measurements (message) |
| `df9ea6de2` | `docs/plans/specs/scoped-record-search/{README.md,deliberation.md,transcripts/1.txt}` |
| `644fe4e2b`, `0a7102f48`, `6c4ac13c5` | selection code, installed text, harvest with scripts |
| `a1de756c3` | session runs commands; reviewer and neighbour cost measurements |
| `3fbacb6f5^` | `crates/agent-skills/docs/open-issues/the-seed-review-leaves-out-entries-that-bear-on-the-work.md` |
| `v0.12.0` | `crates/agent-skills/docs/design/record-search.md` L224, L270, L729; `design-skill-and-heads.md` L226; `documents-point.md` L5; `crates/query/src/graph.rs` L1–27; `crates/query/docs/open-issues/the-rejected-entries-a-selected-head-cites-yield-few-act-verdicts.md`; `crates/agent-skills/docs/open-issues/a-searcher-misjudges-an-entry-the-work-contradicts.md` |
| `0f0fe26db` | `crates/query/docs/design.md` L134–736; `crates/query/docs/rejected.md`; `crates/methodology/src/guidance/ground.rs`; `crates/model/docs/design/registers.md` L31–44 |
| `3559fc434` | `docs/working-design.md` Q380–384 |
| `69b21d6ac`, `5f883f650` | partition added; worklist, verdicts and `search-whole-for` retired |
| `3cf8078f3^` | `docs/plans/project-foundations/{design-engineering,knowledge-recording,knowledge-relationships,material/harvested/exploration-selection}/README.md`, `deliberation.md`, `material/transcripts/{1,2}.txt` |
| HEAD `9fc1055f8` | `crates/query/src/partition.rs`; `crates/query/docs/design.md` L106, L133; `crates/methodology/docs/design/investigation-and-review.md` L11–23; `crates/methodology/src/handbook/bundle/{investigate,searcher,seed-reviewer}.md`; `crates/orchestration/docs/design.md`; `crates/orchestration/docs/open-issues/{a-record-search-misses-what-is-added-after-it,a-searcher-takes-a-truncated-shell-read-for-its-whole-work-list}.md`; `crates/query/docs/open-issues/{the-selection-could-follow-the-relies-on-lists-alone,no-command-lists-the-standing-entries-citing-a-set-of-entries}.md`; `docs/open-issues/which-relations-should-guide-knowledge-selection.md`; `crates/cli/CHANGELOG.md` L66–69 |
