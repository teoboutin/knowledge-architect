# Why preserve knowledge, and how to divide it: what the conversation adds

## What this changes for you

**Preserving understanding is mostly well covered.** I'd sharpen `design@knowledge@preserving-understanding` rather than rewrite it. Your suspected distinction, hard to recover versus expensive to reacquire, is already there. Two others are weaker: *failing to suspect* that knowledge exists, and *why successful reconstruction proves nothing*.

**Kinds of account has the real gaps.** Three accounts have no maintained explanation in Knowledge:
- **Issues.** No design subject says how an issue differs from maintained knowledge.
- **Tentative ideas.** The reason notes and leads must not gain authority survives only in a question issue and one-line method advice.
- **Historical evidence.** The reasons are split across Methodology, Model, Journal and the project-level design. The criterion that separates it from maintained knowledge is barely stated.

`L` numbers are native transcript lines. The record was read at `b304d0a06`. "RE" is `crates/knowledge/docs/design/project-knowledge/reading-explanations.md`.

## Agreed reasoning, in order

### Why preserve

| Point | Source |
| --- | --- |
| Agents restart with no memory of the project. Humans rarely wrote this knowledge down because they remembered it. | Owner, L27239 |
| Owners forget too, across several large projects. | Owner, L32089 |
| Reasoning needs preserving even when it looks derivable. The next reader may derive a *different* reason that reaches similar conclusions. | Owner on Q252, L40011 |
| Recoverability still matters for facts and implementation descriptions, but not for reasoning. | Q254, L40045; agreed L40054 |
| **Rederivability is a dangerous test.** A capable reviewer can rebuild the answer and judge that no record is needed. The point is "about not needing to, because it is already established". | Owner on Q659, L63243 |
| Three benefits: preservation, recognition, reuse. Verifying established knowledge differs from establishing it. | Q661–662, L63273; agreed L63282 |
| Six contributions (recognition, understanding, judgement, reuse, challenge, orientation) are prompts, never tags. No tool could use them. | Q866, L72490; L72499 |

**Growth.** The owner accepted a larger record at L63282. The cost of excess is navigation and discovery, which the model exists to solve. Entries must stay readable alone. The agent added a reservation at L63334: *apparently* useful explanations are not naturally bounded, so be selective about incidental choices. Q665–666 were agreed at L63343.

**Rejected alternatives**
- **Keeping superseded decisions, as ADRs do.** The owner said frozen records "flood knowledge and make current one harder to find" (L62964).
- **A separate problem register.** A reader needs the problem and its solution together (L62964; agent argument L62995; agreed L63004).

### How to divide it

| Account | Question it answers | Agreed at |
| --- | --- | --- |
| Maintained knowledge | What should someone understand today? | Q510, L43236; agreed L43245 |
| Issue | What remains unresolved or worth pursuing? | same |
| Plan | How do we intend to do this work? | same |
| Roadmap | What next, in what order, and why? | same |
| History and journal | What happened? | same |

Later refinements:

- **Selection criteria differ.** Maintained knowledge is chosen for continuing usefulness, history for investigative value (Q178, L38285). The owner called this "very important" (L38294).
- **History has its own purpose.** It explains "how it came to be designed like that", which helps find root causes of repeated failures (owner, L38294).
- **An issue can close while its problem endures** (Q645, L62995; agreed L63004).
- **An opportunity is not a task.** Agents should be able to note improvements without creating commitments for the owner (Q511).
- **A lead is untrusted.** Agents read "what would close it" as "authority of the exact shape of the fix" (owner, L43288). The concept applies beyond issues (Q520–523, L43319; agreed L43328).
- **Unbuilt design stays in the plan.** The owner recalled that writing it straight into the record "ended up being quite problematic", with an "iirc" (L28917). Settled principles can be recorded at once. A recorded claim found wrong needs an issue. The record may also state an intention the code is known to violate (Q81, L28908).
- **Working documents may be wrong**, but should be corrected before retirement to reflect what was settled (owner, L72126; Q1161, L87513; agreed L87642).
- **Reports are kept as received** because storing them "is free of costs" and avoids forcing them into a validated shape. Structure is for knowledge that is routinely consulted (Q1068–1071, L83739).

## Later corrections that change the reading

1. **`deliberation.md` was agreed, then overtaken.** Q80 retained it (L28917). Q175 put it up for reconsideration (L38294). Q416–421 replaced it with one evolving document plus `material/` (L42197, L42234). Don't restore it from Q80.
2. **History has three lifetimes, not one.**
   - Exported discussions are committed, then removed (Q173; Q335–336, L41430, agreed L41439).
   - Plan reports stay in the tree until the plan retires (Q1068).
   - Selected retrospectives stay tracked because they are searched often (Q591, L43951; agreed L43960).
   - Frequency of use separates them. I found no maintained text saying so.
3. **Historical search tooling was scaled back.** The owner first liked it (Q177), then said real need would be rare enough to question maintaining it (Q181–182, L38306).
4. **Cross-session note sharing was parked.** Q134 agreed to notices. The owner then recalled stale agent memory leading to a plan for an API that no longer existed (L32630). Sharing was dropped from the first version (Q141, L32642).

## What the current record holds

**Already sound**
- RE covers loss versus repeated acquisition, competing explanations, and the three uses: working, maintained and historical.
- `design@methodology@plan-lifetime` and `design@methodology@retiring-plans` explain trust in a living plan and what may vanish with it.
- `design@methodology@search-record-kept-per-occasion` explains keeping reports.
- `design@knowledge-architect@the-record-lives-in-the-repository` holds the owner's storage reasons, the accepted cost and the large-file trigger (Q64, L28759). RE's issue-tracker example never points there, so the reader is left with an open puzzle.

**Missing or thin, most consequential first**

| Gap | Where it stands now | What a reader could get wrong |
| --- | --- | --- |
| Issue versus enduring problem | One RE sentence (line 68) and the plan `recording.md` | Deletes the only account of a problem when closing its issue |
| Why tentative material must stay tentative | `sharing-tentative-observations` holds the incident. `record.md` and `setup.md` give advice only. | Adds a new memory or notice feature without meeting the objection |
| Preservation, discovery and reliance as separate steps (L32633) | Not found in maintained design | Assumes "available" means "safe to rely on" |
| Why leads and opportunities are distinct | Taught in `record.md`. `design@check@issue-kind-list-closed` mentions only the ambiguity of `todo`. | Restores a required "what would close it" section |
| Why superseded entries aren't kept in the register | Not found in maintained design | Proposes ADR-style retention again |
| Why growth is acceptable, and its limit | The title of `design@knowledge@design-navigation` implies it. The body argues navigation only. | Returns to limiting volume through admission rules |
| Why successful reconstruction misleads | `design@methodology@recognise-valuable-knowledge` keeps the remedy. The danger is explained only in the plan. | A reviewer dismisses useful knowledge as derivable |

## What migration could lose

- **Reasons held only in the plan.** The issue/problem distinction and the reconstruction argument sit in `recording.md`, which will retire.
- **Issue closures.** Commit `1c50685b4` deleted 76 issue files. An earlier report (`material/model-recovery/maintenance.md`, finding 7) says these included real-use evidence with no pointer from HEAD. One pointer now exists, in `organizing-explanations-for-readers.md:148`. I confirmed the count, not each loss.
- **Attribution.** Many "yes" replies endorse an agent's proposal. Record those as agreed, not as the owner's own argument.
- **Uncertainty.** The cause of the memory incident was never established. The claim that recoverable history makes agents less conservative about recording is explicitly a hypothesis (L38285).
- **A possible collision.** `guide.md:26` says "Current reality only: no history of changes". Read strictly, it could strip the incidents that justify a design. The owner's concern was frozen, superseded records.

## Recommendations (mine, not agreed)

1. **Extend `preserving-understanding`.**
   - Separate three costs: cannot be recovered, never suspected, repeatedly reacquired.
   - Add the owner's rederivation objection.
   - Link the storage subject.
2. **Add one Knowledge subject on what each account lets a reader rely on.** Cover issue, plan, maintained record and history together, since the contrast is the point. Move RE's "What may a reader rely on?" there. Include:
   - the two selection criteria
   - why an issue closes while its problem remains
   - the three historical lifetimes
3. **Add a second subject on tentative knowledge.** Use the stale-memory incident and the "exact shape of the fix" observation. Cover leads, notes and saved reports. Keep the sharing question open in its issue.
4. **Put the growth argument and the ADR alternative in `design-navigation`**, with the agent's reservation.
5. **Leave mechanics where they are.** Model keeps material exclusion, Journal keeps capture, and Methodology keeps plan retirement and report handling.

**Useful worked example:** the failed worker checkout in `recording.md`, "Compare two real closures". One issue exposed a lasting problem. For the other, a test and commit may be enough. The plan still marks both as candidates for discussion.

**Question for the owner:** does "current reality only" allow a past incident to be cited as grounds in a design subject? Practice already does this.

## Coverage and limits

- **Conversation:** I read `passages.md` and keyword-selected owner messages through L94899. Messages over 2,600 characters were cut, and I reopened only some of them. I read about 20 agent proposals closely, some of them truncated. A qualification in other words could be missing.
- **Record:** I read the RE, connections and plan-document designs, most of Foundations, and the Recording and Planning methods. For the rest of Methodology I read selected subjects.
- **Absence claims** rest on text searches plus those readings. One combined search was refused by the permission mode, and I covered most of its terms with other searches.
- **Earlier worker reports:** I read 2084 in full and part of 1964. I scanned the assignment list but not every report.
- **Not tested:** whether contributors actually confuse these accounts in practice.

I made no project edits, and nothing is still running.
