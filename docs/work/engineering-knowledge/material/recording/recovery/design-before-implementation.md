# Can an agreed design enter the record before the code implements it?

Examined at e6bca9049, "[knowledge-architect, xtask, agent-config, plans, model, cli] Prepare a single contribution and retain the integration findings". `L` numbers are native lines of the launching session's transcript. Commit titles are listed at the end because hashes may be rewritten.

Labels: **Observed** means I read it in a source or ran it. **Reported** means someone else's account. **Inference** and **Proposal** are mine.

## Answer

1. **This choice was argued and ruled on three days ago.** On 18 December the agent set out three options: record at once, keep in the plan, or model intent states. The owner chose the plan. The idea raised at L98069 reopens that ruling, so the discussion should start from it.
2. **Recording too early has caused real errors.** Three branches wrote unbuilt behaviour as design. Review caught all three before merge. I found no case of a contributor acting on such an entry after merge.
3. **Recording too late has costs too, of a different kind.** Knowledge was lost with an abandoned plan, and agreed work is invisible from the component it concerns.
4. **The project already records ahead of the code.** `principle@validate-before-exploration` is agreed, recorded and unimplemented. Its qualification reaches some readers and not others. That is the best case to discuss, because it is live and testable.
5. **The hard part is delivery, not the label.** A label on a sibling heading disappears when a tool extracts the principle. The same note nested inside the principle reached every route I tried except the partition inventory without bodies, using syntax that exists today.

## How the rule developed

| Date | What happened | Evidence |
| --- | --- | --- |
| 1 Oct | Recording skill: "A decision is recorded when the work that implements it lands, not when it is decided." | 46fdebd8d, recording-a-decision/SKILL.md:21 |
| 3 Oct | A design home is named "built intent". A home holding "intent built or not" is listed among the losing alternatives. | cd5e80df9 |
| v0.12.0 | Full argument. The rival "needs a marker on every entry to tell the two apart, and checking the code against an unbuilt entry reports a defect in code nobody has written". | v0.12.0:crates/agent-skills/docs/design/owner-and-intent.md:45 |
| 18 Dec | Options A, B and C compared. Owner favours B. | L28908, L28917, L28978 |
| 21 Dec | Current method: keep the proposed change in the plan and update accounts alongside the code. | handbook record.md:105, design.md:271 |
| 21 Dec | Owner calls the constraint "fairly restrictive" and suggests making unimplemented content apparent. | L98069 |

### What the owner ruled on 18 December (L28917)

The owner separated three cases.

- **Knowledge needing no immediate action**, such as principles and assumptions: record as soon as possible, potentially right after design converges.
- **Recorded knowledge found wrong**: open an issue and decide which side to fix.
- **Decided but not implemented**: "I have reservations about adding this into the record. At the very least not in a branch that we merge before making it true of the code." Ordering within a branch was no concern. (Typing slip in the original corrected.)

The owner also said option A "is a shape we had very far in the past" and "ended up being quite problematic back then iirc". The hedge matters. I did not find that period in this repository: the rule against it was already present when the skills were installed on 1 October. History before that belongs to thaum, and I did not search it for this.

Two later statements are the agent's, not the owner's. Both are at L28978: the record must be "truthful about the state of the project at each integration point", and this is a reason to avoid "a lifecycle of proposed, approved and implemented states".

### Which old arguments still hold?

| Argument | Today |
| --- | --- |
| Every entry would need a marker | **Weaker.** Only exceptions need one, and the checker rejects unknown tags. An omitted marker still fails silently. |
| The code would be judged defective against unbuilt design | **Weaker, not gone.** In October the root instructions said "Do not verify it against the code. Verify the code against it" (1e92d81e2). The current method says to investigate which side is wrong. A reviewer still needs to know the gap is deliberate. |
| Readers could mistake intention for capability | **Holds.** See the trials below. |
| Someone must track partial landing and abandonment | **Holds.** Raised at L28908 for options A and C. I found no answer to it. |

## Evidence of recording too early

**Two ventus slices (Reported by retrospective analysis).** Protocol slice 1 (W4) and backend protocol slice 3 (W3). A harvest row written during planning named a rule about backends no slice had built, and a sentence about an artifact built only at the last landing. Each harvest followed its row. Reviewers caught both, and in the second the repair repeated the mistake. Source: docs/retrospective-reports/2026-12-01-ventus-protocol-slice-1-klarch-workflow.md at 1c59b37d8^, "harvest-row-schedules-unbuilt-design".

*Cause, as that analysis gives it:* the plan told contributors which entries to produce, and the reviewer's brief enforced the list. So this is evidence against scheduling entries in advance. It says less about a deliberate, visible marking.

*Discrepancy:* material/planning/history.md §5.3 says "three repair rounds followed". The archived analysis does not give that number. I did not open the original retrospective in ventus.

**History commands, slice 1 (Observed in the repair commit).** Heads named `move-commits`, `squash-scattered`, `split-by-path` and `prune-dead-paths` before they existed, and described a refusal by "every other rewriting command". 61631efe7 removed them. The harvest row had asked for exactly that.

Outcome since: the first two commands shipped and `design@history@taken-in-history-tasks` names them. The other two are still unbuilt (docs/plans/history-commands/README.md). An early entry would have been half true for over two weeks.

**A prose qualification lost in editing (Observed).** While consolidating the plan, the agent dropped the statement that selection by tag was unimplemented. A fresh reader caught it (material/planning/consolidation.md, finding 1; L87128). This happened in a plan, where qualifications are expected.

## Evidence of recording too late

**Path quick fixes (commit Observed, the rest Reported).** 361ac17d8 abandoned the spec and says "Nothing of it is harvested". The recovery report accounts-history.md found that a census of 179 findings, and the result that one spelling can carry two meanings, have no maintained home. This argues for recording *findings* early. It does not show that the unbuilt *design* should have been recorded.

**Agreed work invisible from its component (Observed).** The remaining history commands are agreed in the plan. `design@history@taken-in-history-tasks` lists the commands and says nothing of the others, and `show` answers "referenced by nothing". A search of crates/history finds neither command name. A contributor must think to open the plan register or roadmap.

**The owner's view (Observed).** At L28887 the owner said that "keeping everything at the end is also a good part of the current issues".

**Not found.** I found no case where someone built something that conflicted with an agreed but unrecorded design. That is the strongest benefit claimed for recording early, and it remains conjecture.

## Three partial states in today's record

| Case | Where the agreed direction lives | What a reader of the design sees |
| --- | --- | --- |
| Validate before exploration | Design subject and principle, plus a task issue | The requirement, then an "Adoption" section naming the gap |
| Warning outline for review | Issue. Design explains the purpose. | "Implementation remains open in" the issue |
| Custom subject registers | "Agreed direction" in an issue of kind opportunity | The present limit. Then: extend special declarations "only when a reader has a use". No pointer to the agreement. |

**Inference.** The third shows a cost of leaving direction in an issue: the design reads as undecided although Q1315–1317 settled it. The issue does appear among the incoming references of `design@knowledge@custom-registers`, as a path and line with no hint of its content. Its kind also conflicts with the method, which defines an opportunity as "without a commitment to pursue it" and a task as established intent.

The second is the cleanest. Its purpose, limits and missing capability can be read together.

## The realistic case: validate before exploration

The principle says: "Before answering even a local query, require the model to establish that it could read the declared record across the project." It was recorded by 5e19b03eb, which changed documentation only.

### What the software does

I appended one invalid byte to an issue that cites `design@history@reword-takes-each-message-from-a-file`.

| Command | Result |
| --- | --- |
| `show` on that subject, before | 3 references |
| `show` on that subject, after | 2 references, exit 0, no notice |
| `partition design --anchor query` | Full selection, exit 0 |
| `check` | Fails and names the file |

So the principle and the tools disagree today, as the issue says.

### What each route tells a reader

| Route | Adoption note as written | Note nested under the principle |
| --- | --- | --- |
| `show design@knowledge@validity-for-exploration` | Yes | Yes, by position in the file |
| `show principle@validate-before-exploration` | **No** | Yes |
| `show principles` and docs/principles.md | **No** | Yes |
| `show register@knowledge@design` | Heading only: "Adoption" | Heading and tag |
| `partition … --bodies` | Yes | Yes |
| `partition` without bodies | No | No |
| A subject declaring `relies-on` the principle | **No** | Not tried, expected no |

For the last column I moved the section to level four inside the principle, titled it "Exploration still accepts broken records" and tagged it `tag:warning`. After regenerating the principles, the check passed. For the other column I also tried the tag and new title on the sibling section: the outline showed it, and both principle routes still lost it. An invented `tag:pending` fails the check as "unknown design tag". The `relies-on` result comes from adding such a line to `design@query@reverse-lookup` and opening it. All edits were reverted.

A saved review noticed the missing note in the principles copy and judged it acceptable, since a principle is design guidance (journal 3538, finding 6). I agree that nothing false is stated. The risk is a contributor who reads the principle and trusts a lookup before deleting something. The principle's incoming references do lead to the issue, if the reader follows them.

### Recording early also left contradictions behind

The same review (journal 3538, findings 2 to 4) found that `design@query@reverse-lookup` still promised partial answers, that a Model issue still argued the rejected premise, and that `audit-inventory` was unqualified. All three were repaired the same day. Recording a direction creates work now: every account of present behaviour that it contradicts needs a qualification.

It also noted that the commit title, "Require a sound record for exploration", reads like a behaviour change.

### Three ways this could continue

These are conjecture, meant to test a proposal.

1. **Only part ships.** `show` refuses broken records and `partition` does not. One "unimplemented" mark on the subject is now wrong in both states. A note naming the operations stays correct after a small edit.
2. **It is abandoned.** The issue closes. The argument about silent omission still holds, while the requirement does not. Removing the mark would turn an abandoned intention into a statement of fact. Someone has to rewrite the subject.
3. **An unrelated contributor arrives.** They add a new query. The early record helps: they learn what to aim for. With the plan alone they would probably copy the existing tolerant behaviour.

The third is the real argument for the owner's idea. Delivering both the direction and the present limit is what makes it safe.

## Roles for issue, plan and design

| Question | Home | Could marked design replace it? |
| --- | --- | --- |
| What should we aim for, and why? | Design, once agreed | This is the gain |
| What can I rely on today? | Design, beside the direction | Must be there, or the entry misleads |
| What work remains, and what have we noticed? | Issue | No. It carries reproductions, leads and priority. |
| How and in what order? | Plan | No |
| Is it still being discussed? | Plan | No. Recording it would make a proposal look agreed. |

**Inference.** Marked design could absorb the "Agreed direction" part of some issues. It would not replace them. A defect needs no design entry, and `kinds-of-account.md` already explains that an issue can close while its problem remains.

## Proposals for discussion

1. **Now, without new design:** nest the adoption note inside the principle and title it by the limit. This needs no tool change and closes the gap on both principle routes. *A warning tag is optional. It currently means an observation that could reveal a failing premise, so using it for unfinished work would blur it.*
2. **Extend the 18 December ruling instead of replacing it.** Allow agreed direction in the record before the code when the text states what holds today, readers outside the undertaking could use the direction, and an issue or plan carries the remaining work. Keep proposals and details that only the implementer needs in the plan.
3. **Try prose first.** Apply this to custom subject registers, whose direction is agreed and hidden. Ask a fresh reader what they can rely on, entering from the subject, the outline and a citation.
4. **Add a tag only if prose fails.** A tag earns its place if a tool delivers it, as applicability headings travel with grounding premises. A tag shown only in the outline would repeat today's gap.

## Questions only the owner can settle

- Does the 18 December reservation about merging still stand, or did L98069 change it?
- May a branch merge with agreed, visibly unimplemented design if no plan or issue commits anyone to build it?
- When partly built work is abandoned, who must rewrite the subject?

## Coverage and limits

- **Read:** the investigate, record and plan methods in full, relevant parts of design and implement, the design subjects named above, the three issues, and the saved recovery reports on accounts and planning.
- **Transcript:** L1–100, L28880–29200 and L97500–99400 in part, with keyword searches in two other ranges. An owner remark elsewhere could qualify these findings.
- **Journal:** I searched worker reports through the default cutoff for terms about unbuilt work. Four matched. Other wording would escape that search.
- **History:** searched by phrases and commit messages. The absence claims above rest on those searches.
- **Trials:** run on this checkout with `cargo klarch`. No fresh reader was tested, so claims about what readers would conclude are inference.

## Revision titles

| Revision | Title |
| --- | --- |
| 46fdebd8d | The recording skills are installed: recording-a-decision and tracking-open-issues |
| cd5e80df9 | [harvest] Step 3 of structured-plans lands, and the milestone leaves: the workflow's record of plans, the roadmap and built intent |
| 1e92d81e2 | The root CLAUDE.md states built intent and drops its plans row, on the owner's word |
| 361ac17d8 | [plans, knowledge-architect, agent-skills, check] The spec of the path quick fixes leaves unbuilt, on the owner's word, with the issues on it |
| 61631efe7 | [history, git, cli, model, check, agent-skills, knowledge-architect, xtask, testing, plans] The record of slice 1 after the review before the merge: one decision per head, no head of unbuilt work, the measurements of git in the heads they serve |
| 1c59b37d8 | [intake, agent-skills] The analyses of the seventy-nine received files leave, every outcome carried out |
| 7e3548eb8 | [methodology, plans] Teach how to consolidate a living plan and reconcile the record migration trials |
| 5e19b03eb | [knowledge, model, query, cli, plans, knowledge-architect] Require a sound record for exploration and separate diagnosis from lookup |
| e6bca9049 | [knowledge-architect, xtask, agent-config, plans, model, cli] Prepare a single contribution and retain the integration findings |
