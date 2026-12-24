# Why knowledge ended up in explanations, issues, plans or history

## Main result

History supports the current three-way distinction between working document, maintained record and historical material. It also shows three gaps in the Knowledge `project-knowledge` design:

1. **It reverses an earlier admission rule without saying what that rule protected.** The reading and upkeep cost of a record is missing from the "what to preserve" argument.
2. **It treats abandonment too lightly.** The clearest whole-life case lost its evidence because preservation was tied to landing the work.
3. **It barely says why an issue is a distinct home.** Early failures explain this well.

I worked from commits, deleted files and saved exchanges at b304d0a06.

## A case followed across its life: path quick fixes

**The proposal.** The owner wanted `check --fix` to repair bare paths, the commonest finding. The spec was added on 9 October (401c3dcdd). Read it with `git show 361ac17d8^:docs/plans/specs/path-quickfixes/deliberation.md`.

**What the investigation found.**
- It examined 39 sessions in two projects and found 179 bare-path findings. In 110, exactly one file matched.
- Automatic repair would have matched the actual repair in 81 of those 110 (arg-5).
- Seven looked wrongly rebound. After the owner questioned this, the figure was corrected to four, all in this repository, with none in thaum's 42 (arg-18).
- The same span, with the same single match, meant this tree in one place and every project's layout in another. "No rule that reads only the tree can tell those two meanings apart" (arg-20).

**While on hold.**
- It was put on hold on 12 October (56165e53b). Fifty later commits touched it before deletion.
- Its pointers were re-pointed "mechanically and not read against" the changed design, according to the issue `path-quickfixes-read-against-the-renamed-checker`.
- A second issue, `…-the-lints-on-ids`, recorded that a premise had aged. One audit pass alone produced about 180 one-candidate repairs. Those were a different kind of finding, but they weakened the argument that such repairs were rare.

**Abandonment.** 361ac17d8 deleted the spec unbuilt on 5 December, on the owner's word. It states "Nothing of it is harvested." The census figures had been assigned to the harvest's commit message (D6), so they never got a maintained home. The scripts were deliberately not kept.

**What survives today.**
- Two issues lead back to the deleted work: `issue@check@no-command-applies-the-repair-a-message-finding-names` and `issue@check@no-suggestion-is-carried-beside-a-fix`. Neither gives the census or the two-meanings result.
- On 17 December, a9dec4138 also removed the general reason from the safe-fix rule: such a fix "would rewrite what a writer meant".
- `design@check@id-lints-write-no-fix` now says mainly that no decision admits such a fix.

**What a contributor could recover.** They could probably re-derive the ambiguity once they thought to look for it. They would have to pay again for the rates, and could not repeat the original census exactly.

**A current defect.** The first issue above says `design@check@fix-scope` admits installed agent files. That subject now admits only generated files, and the issue's own opening says so too.

## What drove each form of preservation

| Form | Failure or need | Evidence |
| --- | --- | --- |
| **Issue** | Four findings had been relayed in a session and "written down nowhere". One was a reproduced defect: an edited log replayed as a different game. An existing issue also wrongly said nothing depended on its problem. | a0fe46d7e |
| **Working plan, kept separate from its deliberation** | Deliberation and copied search results made up about 80% of one plan. An audit used 44 search agents where the spec alone needed about 15. Seven of the first 27 reports said the agent could not read the document whole. | v0.12.0 `plan-documents.md`, `discussion-record-apart` |
| **Retiring plans** | A landed plan became a second home for decisions and drifted. Two milestones held statements that landed work had made false. | Same file, `spec-or-milestone-leaves-at-landing` and `slice-built-design-leaves-the-milestone` |
| **Deleting a plan only after review** | One branch deleted its spec too early. Reviewers were sent to a parent commit, which a history edit then replaced. | Same file |
| **Maintained explanation** | Harvests followed planned rows and recorded behaviour not yet built. Review caught both cases, and one repair repeated the mistake. | 1c59b37d8^, ventus protocol slice 1, W4 |
| **Historical material** | Tracing one goal's origin recovered reasons its wording had lost. A deleted 5,122-line review explained another goal better than its current text did. | 3cf8078f3^, `project-foundations/material/transcripts/1.txt`, from lines 4626 and 5549 |

## The unresolved tension: what earns a place

**The old rule.**
- On 13 December the project adopted a goal to write only what developers need and could not cheaply derive (3d1080101). The owner's concern was tokens read in every session, and statements that drift and must be kept true.
- The same day the owner rejected comparing reading cost with derivation cost (4eb69e1f1). Reading once is always cheaper, and nobody can estimate the unneeded reads.

**What happened when it was applied.**
- Two pruning passes removed 27 design entries and 126 rejected alternatives (418abc00c, 642afe21c).
- The project's own account says the pruning "moved text more than it removed it" and that judges read the tests two ways (3d0f60f4d).
- Review found content lost in the moves and restored it (fe3a3f3bf).

**The reversal.**
- On 18 December the owner agreed to replace the gate, calling its direction "overall wrong". The agent asked to preserve the problems behind the old restrictions (same transcript, from line 8499).
- 9c49eff23 then made reliably recoverable knowledge worth sharing.

**What is missing now.** `design@knowledge@preserving-understanding` weighs omission and rediscovery. It names neither the opposing cost nor the failed gate. Related costs appear in `design@knowledge@value-of-guidance` and `principle@lifetime-cost-of-work`, but neither addresses this choice. A future contributor could rebuild the gate in good faith.

The pruning results are also absent from maintained grounding. Their issue was closed in 1c50685b4. `grounding@methodology@workflow-probes` keeps only the earlier trial on 178 decisions.

## Counterexamples to simple rules

- **"History keeps it" is only partly true.** Commit `ca83444`, cited in current grounding for that 178-decision trial, does not resolve here. Neither does `b75d4c4`, cited by the quick-fix spec, though its file is still readable at `e081a9597^`. Commit titles and paths lasted better than short hashes.
- **Keeping a plan live does not keep it true.** The held spec shows this.
- **Freezing has its own failure.** Frozen plans still supplied definitions, so an obsolete document could make a current reference look valid. See `design@model@a-harvested-slice-is-frozen`.
- **Not every loss matters.** The review of the pruning accepted some losses.

## Retirements that look justified

- **Per-choice accounting of the closest rival.** The owner agreed it was harmful (Q76, same transcript).
- **The record gate as a set of necessary conditions.** Its concerns remain useful as questions.
- **An automatic issue for every plan citing a retired one.** `design@methodology@retiring-plans` keeps the concern and explains the change.
- **Definitions supplied by frozen plans.**

## Suggested changes, in priority order

1. Add the opposing cost and the pruning experience to `preserving-understanding`. Say why it is a judgement and not a gate.
2. State there that evidence can outlive an abandoned proposal, using the quick-fix case. `retiring-plans` already makes the general point, but Knowledge does not.
3. Preserve the census as grounding under Check, with its correction and limits. Restore the "what a writer meant" reason and fix the stale issue.
4. Explain what an issue does that a report or plan cannot: it keeps an unresolved observation findable after the session or proposal ends.
5. Preserve the pruning results in Methodology grounding.

## Limits

- I followed selected trails through 3,301 commits, not every one. Claims that something is absent rest on text searches of the current tree.
- August and September history appears to be extracted from thaum, so some early context is missing.
- Owner statements come from commit messages and exported transcripts. The census, search and pruning figures are the project's own reports, which I did not rerun.
- v0.12.0 says agents' use of deleted plans was "measured", but the passage gives no result. I found individual uses, not a rate.
- I cannot tell whether the owner weighed the later 180-repair evidence before abandoning the spec. The deletion message does not mention it.
- The active plan's saved reports already cover part of the gate's history and the relocation losses. I found no mention of the quick-fix case there.

I made no project edits, and nothing is still running.
