# Current and agreed design: what was discussed, tried and left open

Input revision `e6bca9049`. Transcript references (`L…`) are native lines of the launching session
(`CODEX_THREAD_ID=01a27ad6-b575-76d1-a4c6-9d7154ca0a42`), read through L99321.
Reopen one with `./journal transcript --conversation --from N --to N`.
Paths are repository paths at the input revision unless a commit is given.

Labels: **Owner** = the owner's words. **Agent** = proposed by the main session, with the owner's
reply given where there is one. **Record** = committed text. **Inference** = mine.

## 1. How the position evolved

| When | Position | Reason given | Source |
| --- | --- | --- | --- |
| 13 Aug 2026 | Thaum's first commit says its design was "argued before implementation so the constraints could shape the state model". | Early argument shapes the code. | `1d94f7614` message |
| 13 Aug 2026 | Seven card-behaviour decisions lose their identifiers and move to a plan, "at the owner's call". | "No card behaviour exists"; "these are hypotheses about unbuilt work". Filing them in a crate "would have answered the boundary question by where the text sat". They keep their evidence. | `b4504f3d4` message, "CARD BEHAVIOUR IS NOT A DECISION" |
| 13 Aug 2026 | A reviewer is asked whether "something unbuilt has been recorded as a decision with a slug". | | `5581a863f` message |
| 1 Oct 2026 | "A decision is recorded when the work that implements it lands, not when it is decided." | A head is "a claim about the code as it stands", so an early one is "a hypothesis presented as a fact". | `46fdebd8d`, recording-a-decision skill, §0 |
| 3 Oct 2026 | Named "built intent". | An early head "would report a defect in code nobody has written". | `f2fc00450` |
| v0.12.0 | A home holding both kinds is named as the losing rival. | It "needs a marker on every entry to tell the two apart", and reviews can judge departures "only where every entry it holds is built". | `v0.12.0:crates/agent-skills/docs/design/owner-and-intent.md`, `design-home-is-built-intent` |
| 18 Dec, Q77–78 | One register may hold descriptions and commitments. Record progressively. | Recording only at the end is "a good part of the current issues" (Owner). | L28878, L28887 |
| 18 Dec, Q81 | Plans hold unimplemented design. The record may state an intention the code is known to violate. | See section 2. | L28908, L28917, L28978 |
| 21 Dec 10:03 | Game design can be developed "fully independently, implementation lagging behind" (Owner). | It belongs to no component and is useful by itself. | L80296 |
| 21 Dec 18:21, Q1227 | The "keep it in the plan" rule is narrowed to forthcoming software changes. | A description of the intended game is authoritative without the code. A description of current behaviour must be accurate. | L90627, agreed L90636. Landed in `6a5d75b4d` on this branch |
| 21 Dec 21:59–22:04 | A principle that existing tools violate is recorded at once, with an issue for the gap. | Q1322–1325 | L97806, L97865, L97970 |
| 21 Dec 22:16, after Q1331 | The owner questions the constraint itself. | See section 3. | L98069 |
| 21 Dec 22:21 | Agent proposes a dedicated discussion after integration. The owner agrees to the review-first sequence and does not discuss the idea further. | It "potentially changes the relationship between several activities quite fundamentally". | L98302, L98311 |

The rule's stated reason changed twice while the rule stayed: false fact, then false defect, then the
cost of a marker. Any new proposal has to answer all three.

## 2. Q81 in full context

Three shapes were offered (Agent, L28908):

- **A.** Write intended design straight into the permanent record. Benefits named: reasoning kept
  fresh, no bulk transfer at the end, later design can build on it. Costs named: readers meet
  capabilities the project lacks, entries need distinguishing, state must be followed, abandoned
  plans must be handled.
- **B.** Keep unimplemented design in plans. Record established knowledge progressively.
- **C.** Pending, partial and implemented states in the model. Questions raised: which state does each
  search read, how do concurrent plans interact, how does the checker treat a citation of pending
  knowledge? Agent: "I'd strongly favour B **for now**."

Owner's reply (L28917), verbatim:

> For unimplemented design I strongly favor B too, in fact it is what is currently being applied, except knowledge is harvested a[t] the end only.
> Actually, A is a shape we had very far in the past. It ended up being quite problematic back then iirc.
>
> Q81 yes I think this is fairly reasonnable.
> Though I distinguish at least three cases:
> - knowledge to record that requires no instantaneous action: like principles and assumptions, they shape further design, record as soon as possible, potentially right after design converged.
> - knowledge that is already recorded and found wrong: open an issue. the knowledge should have been true, it was wrong. We have to fix one of both sides, and decide which.
> - knowledge about what was "decided" but is not yet implemented. I have reservations about adding this into the record. At the very least not in abranch that we merge before making it true of the code. If this is just about ordering within a branch then I see no issue.

What to keep from the wording:

- The third case is a **reservation**, with one firm line: not in a branch merged before the code is true.
- "iirc" qualifies the memory of shape A. Git supports the outline (section 1, 13 Aug). It does not
  show what "quite problematic" covered beyond that move.
- "The permanent record must remain truthful about the state of the project at each integration
  point" is the **agent's** summary (L28978). The owner's next message answers Q84–87 and does not
  comment on it (L28987).

## 3. After Q1331

Q1331 itself was narrow: distinguish tag capabilities that exist from those intended (L98060). The
owner agreed, then widened it (L98069), verbatim:

> q1331 in particular is quite interesting. Right now I think that the current constraint on the design register being current with implementation is actually a fairly restrictive constraint that makes little sense.
> If we had a way to make apparent that a subject or the content of an internal header is not yet reflected by the code, this might offer very flexible applications.
> It could potentially replace open issues for a part of their purpose, and even make us considering the ordering between recording knowledge and implementation, which could simplify a lot of relations between activities.

- The idea is **conditional** on a way to make the state apparent. No mechanism was chosen. "Internal
  header" suggests something like today's heading tags, but the owner did not say "tag".
- This departs from the Q81 reservation. Nobody compared the two in the discussion.
- `docs/plans/engineering-knowledge/recording.md:683` records it as open and says to keep the existing
  guidance until it is settled.

## 4. Real cases

### Against putting agreed design in the record

1. **Ventus, two slices of one milestone.** A harvest row written at planning time named decisions the
   slice did not build: a rule about backends no slice had built, and an artifact built only at the
   last landing. Both harvests wrote them as heads. Reviewers caught them before merge, and in the
   second slice "the repair made the same mistake once more".
   `1c59b37d8^:docs/retrospective-reports/2026-12-01-ventus-protocol-slice-1-klarch-workflow.md:55-69`.
   *Limit:* these heads were unmarked. The case shows the harm of unmarked intent. It is no trial of a marker.
2. **Path quick fixes: agreed, held, abandoned.** The owner approved defaults D1–D6 on 9 October
   (title of `057cde844`; the deletion commit instead
   calls D1–D8 "unruled", which I did not reconcile). On 12 October a hold notice was added because other work "had been ordered after" the
   spec "without that spec's status saying it was on hold" (`56165e53b`). The spec was deleted unbuilt
   on 5 December (`361ac17d8`). By then a maintained design subject, two attributions, two issues and
   a tripwire pointed at it and had to be rewritten. "Nothing of it is harvested", so a costly census
   lost its maintained home (`material/recording/recovery/accounts-history.md`).
   *Cuts both ways:* agreed work can die, and a missing status misled planning **even in a plan**. But
   keeping everything in the plan also lost knowledge that did not depend on the build.
3. **Stale notes that looked authoritative.** An agent's private notes led to a plan that described
   only an API that no longer existed (Owner, L32630). The owner suspected they were injected as
   "authoritative and factual". *Limit:* this was stale past knowledge, not future intent. The shared
   lesson is about how text looks on arrival.
4. **Encoding incompleteness.** Old guidance refused guards that mark work as unbuilt, because deleting
   one later "looks like relaxing a guarantee"
   (`v0.12.0:crates/agent-skills/content/skills/development/SKILL.md`, `incompleteness-recorded`).
   Q1151 judged that too broad and kept "keep the intention in the plan" for things nothing depends on
   (L87274, agreed L87283). *Limit:* this concerned code. A documentation marker is an analogy.

### Against requiring the record to match the code

1. **`principle@validate-before-exploration`.** Recorded on 21 December while lookups and partitions
   still break it. Section 5 tests how readers meet it.
2. **Game design and numerical methods.** Allowed today in custom registers
   (`.knowledge-architect/handbook/methods/record.md:120-137`).
3. **Work done meanwhile.** The owner reported regularly writing plans for unbuilt features "so that the
   work done meanwhile does not drift too much from them", which needs them "where every session reads"
   them (`v0.12.0:crates/agent-skills/docs/design/plan-documents.md`, near line 722). This is the
   strongest recorded need for making agreed design discoverable, and plans were then the answer.
4. **Thaum's empty stages.** A sequence fixed by the specification was built with empty stages so the
   order could be tested. The structure mattered before the behaviour (L87274, reported by the agent;
   I did not open Thaum).

### Precedent for a marker

`planned@<anchor>@<path>` names a file that work will create. It is legal only in plans, asserts that
the target does **not** exist, and becomes a finding once it does
(`crates/knowledge/model/docs/design/paths-and-links.md`, `planned-path-form`; built in `a9a7254b4`).
It retires itself because existence is mechanical. Whether prose is "reflected by the code" is not,
so a design marker could go stale unnoticed (Inference).

## 5. A trial on the live case

Observed at the input revision with the workspace's own `cargo klarch`:

| Way in | Does the reader learn that tools do not comply yet? |
| --- | --- |
| `show design@knowledge@validity-for-exploration` | Yes. The `Adoption` section says so and cites the issue. |
| `show principle@validate-before-exploration` | **No statement.** `Adoption` is a sibling heading of the subject and is left out. The output does name the parent subject, and lists an issue file among its references. |
| `docs/principles.md:338` | **No statement.** It names the parent subject only. |
| `selecting-material-for-investigation.md:26-29` (Query design) | Yes. "This falls short of" the principle. |
| `what-the-commands-answer.md:141` (Query design) | Yes, under "Current limitations on broken records". |

The principle says "require the model to establish…", which is sound as guidance for new designs. A
reader could still take it as a description of today's `show`.

What this suggests (Inference): a qualification placed on a parent or sibling heading does not travel
with a principle extracted from the subject. The record also says "Each heading carries its own
declarations" (`design@knowledge@explicit-knowledge`), so marking a subject would not by itself mark
an embedded principle.

## 6. Tensions to resolve

| Tension | One side | Other side |
| --- | --- | --- |
| Fresh reasons or a trustworthy present | Reasons are lost when recording waits (Q78). | Unmarked intent reads as fact or as a defect. |
| Discoverability or authority | Someone on unrelated work should meet the direction early. | Citing it may give it the force of a settled property. |
| Intent the code violates, or intent not built | Q81 allows the first, with an issue. | Q81 has reservations about the second. In both, record and code differ. What separates them is whether today's code is **wrong**. |
| Replacing issues or duplicating them | A marked section could carry the desired answer. | Issues also hold unknown causes, questions and opportunities without commitment (Q510–514, L43236, L43245). Only `task`, and perhaps some `defect`, looks replaceable (Inference). |
| Plan or record | Two homes can drift. | A plan retires and can be abandoned, and its reasons can go with it. |
| Marker cost | The old rival needed a marker on **every** entry. | Marking only exceptions costs less, but a forgotten marker then reads as "current" (Inference). |

## 7. What readers need

Derived from the cases above. These are criteria for comparing solutions, not a proposal.

- **Someone relying on behaviour today:** what holds now, visible at the point of arrival.
- **Someone designing nearby:** the agreed direction, its reasons and how firm it is.
- **An implementer:** which parts are commitments, which are open and which have landed.
- **A reviewer:** whether a mismatch is a defect, known pending work or an outdated record.
- **A later maintainer:** what still stands if the work is dropped.
- **A worker given a selection:** the state must travel with the extracted text, since the worker may
  see nothing else.

## 8. Left open

1. Is the marked unit a subject, an internal section, or both? What do children and embedded
   principles inherit?
2. Does the old current-behaviour account stay beside the agreed replacement until it lands?
3. Who removes the marker, when, and what would reveal a stale one?
4. What happens when part ships, or the direction is dropped?
5. How is "agreed" separated from "proposed"? The plan already asks for this.
6. May other subjects declare `relies-on` something unbuilt? May code cite it?
7. Does the Q81 line, no merge before the code is true, still hold? The new idea seems to relax it, but
   the owner has not said so.
8. Which issue kinds, if any, would it absorb?
9. What remains in the plan? Sequencing, authority and trials have no other home today.

Trials that would discriminate:

- Mark the unmet part of `validate-before-exploration`, then enter through every row in section 5.
- Replay path quick fixes: agree, hold for two months, abandon. Count what must be rewritten and what
  knowledge survives.
- Replay a ventus row with a marker. Does the reviewer still have to work out what was built?

## 9. Coverage and limits

- Examined: owner and agent messages found by searching the whole available session for terms on
  intent, implementation state, plans and issues; full passages at the lines cited; Git history of the
  recording rule from August; plan material that mentions it.
- I did not read all 2,604 messages in sequence. A discussion using other words could be missed.
- `./journal search` returned nothing for "intended design" and mostly tool output for "unbuilt". That
  shows little about other sessions.
- I did not open the transcripts of the August–October sessions, or the Thaum and Ventus repositories.
  Commit messages and retrospective reports there are accounts written by agents.
- The owner's quoted reason for plans in `plan-documents.md` is a paraphrase in the record.
- The count of commits that touched the held spec comes from the earlier report, not from me.
