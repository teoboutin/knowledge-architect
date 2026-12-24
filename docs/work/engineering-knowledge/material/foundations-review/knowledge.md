# Knowledge review: retiring the principles and assumptions registers

Reviewed `2d84916a` against `6f00a7d4`, as if the H4 declarations had already replaced `docs/principles.md` and `docs/assumptions.md`.

## Conclusion

**The seventeen retirements are sound in substance.** I found a usable destination for the core reasoning of each one, and the owner agreed to every family of dispositions (Q1243–1289).

The losses are at the edges, in design subjects rewritten during the move. Text there changed meaning while untouched passages still cite the old meaning. `cargo klarch check` passes because every citation resolves.

| # | Finding | Kind | Weight |
| --- | --- | --- | --- |
| 1 | The owner's ruling that migration is the *lowest* cost has weakened, and six passages still cite the old ranking | Demonstrated defect | Settle before the switch |
| 2 | "Loses nothing the project wrote" no longer contains the definitions its dependents quote | Demonstrated defect | Repair before the switch |
| 3 | The Git assumption loses every route to the checker's dependence on Git | Demonstrated loss of route at the switch | Repair before the switch |
| 4 | Two Check subjects dropped a prohibition that other passages still invoke | Demonstrated, small | Repair when convenient |
| 5 | Two clauses of retired principles have no equivalent destination | Risk | Decide deliberately |
| 6 | Two local rewrites state a narrower scope than their reasons support | Demonstrated wording, small effect | Minor |

## Findings

### 1. The migration-cost ruling was weakened without being raised

**What changed.** `design@knowledge-architect@capability-cost-before-migration` in `docs/design/versions-and-releases.md`.

| | Text |
| --- | --- |
| Before | Migration "is the lowest kind of cost: a mechanical rename argues against nothing that a lost use does not." The owner "ruled that it ranks as the lowest cost." |
| After, lines 355 and 391–392 | "Account separately for the files and references an adopter must change." The owner "gives preserving useful capabilities priority over avoiding migration." |

The new text ranks migration below lost capability. It no longer ranks migration below everything else, such as a duplicated interface or a poor name.

A companion rule softened too. A possible later break gave "no reason by itself" to keep a worse design. It now gives "little reason" (line 358).

**Evidence of authority.** Commit `c2be16977` (2026-10-19) records that the owner asked for this hierarchy and approved the draft verbatim. In Q1266–1269 the owner was asked to retain the migration principle and split it into three decisions. The agent said the principles "already have reasonably good explanations" and that it would keep the 0.x policy separate. I found no message in that exchange telling the owner that the ranking would change.

**Passages that now misattribute the ranking:**

- `.knowledge-architect/guide.md:283–287` says "a migration is the lowest cost" and calls itself a restatement of this subject. It also restates the "do not argue" rule in its strong form.
- `crates/cli/docs/open-issues/the-typed-forms-head-defeats-its-rival-by-a-migration-alone.md:11,37` says the subject ranks migration "lowest" and "last".
- `docs/design/naming-and-packaging.md:30` rejects a rival by applying the ranking.
- `crates/knowledge/model/docs/design/entities-and-headings.md:111` and `crates/knowledge/check/docs/design/registers.md:185` use the ranking as a premise. These two still follow from the narrower wording.
- `docs/open-issues/migration-cost-at-stability.md:17` refers to "the current ranking" that the owner reserved for later.

**Concrete case.** The CLI issue asks whether to keep `String`-error functions beside typed ones, when the only argument is that removing them breaks a build. Under the ruling, that argument ranks last. Under the new text, a contributor weighs adaptation work against maintenance cost and could reasonably keep both forms.

**Contrary evidence.** The new principle is better on released baselines and converters, and its general direction still favours breaking changes.

**What would settle it.** Either restore the ranking and its attribution, or ask the owner whether the narrower priority is intended and then update the guide and issues.

### 2. The write-protection subject lost the definitions its dependents quote

**What changed.** `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` used to say "Treat each byte as the project's except for three kinds". The third kind was disposable state in a directory the tool reuses. The rewrite in `docs/design/tools-and-workflow.md` (from line 235) replaces the enumeration with a principle and a table of evidence.

**Passages that quote the removed content:**

| Passage | What it attributes to the subject |
| --- | --- |
| `crates/worktree-pool/docs/design/general.md:226` | Released contents are "the third kind … no byte the project wrote" |
| `crates/worktree-pool/docs/design/general.md:353` and `docs/design/reaching-main.md:387` | It "counts as no byte the project wrote" what a take deletes |
| `crates/history/docs/design/general.md:284` and `crates/history/docs/open-issues/the-printed-undo-overwrites-an-ignored-file.md:31` | It "gives an ignored file a writer must not lose" |
| `crates/history/docs/design/general.md:273` | Overwriting files held by the backup ref is "a departure" from it |

**Consequences:**

- **Ignored files.** The old default covered them by implication. The new subject never mentions them. Someone proposing `git rebase`'s behaviour, which overwrites ignored files, would follow the citation and find no such commitment.
- **Released slots.** The reason has changed. The old text said the bytes were not the project's. The new text says the holder agreed to give them up. The pool quotes the old reason.
- **Recoverable overwrites.** The principle now counts recoverability, so the history update may no longer be a departure at all.

**Contrary evidence.** The owner agreed at Q1274 to reconsider the conservative wording, so the direction is authorised. The local passages also keep their own reasons. History, for example, explains that `CLAUDE.local.md` "holds work no commit holds". The knowledge survives locally, but its claimed authority does not.

**Repair to consider.** State the default for ignored and untracked files in the subject, then revise the pool, history and reaching-main passages. Restoring the whole old list would undo an agreed improvement.

### 3. Nothing leads from the Git assumption to the checker

**What disappears.** After the switch, `assumption@git-development` loses both of its routes to dependents.

- Its `Applies to` list names `check`, `create`, `model`, `git` and six others. The plan retires these lists.
- Its two incoming citations outside the plans were removed in this range. One was the Git design's explanation of how the checker finds a repository (now `crates/git/docs/design/general.md:86`).

`cargo klarch show assumption@git-development` now lists only a plan reference.

**Why the prose does not compensate.** The passage tells a contributor supporting a project without Git to revisit "planning, review, worker isolation and historical investigation". It omits the checker. Yet `design@model@git-supplies-the-walk` takes the whole set of examined files from `git ls-files`, and a missing worktree exits 2.

**Concrete case.** Someone follows the assumption to scope support for another version control system. They miss the component that would fail first.

**The wider pattern.** No assumption is the target of a declared reliance in either revision. `cooperative-participants` and `main-session-coordination` have no incoming citations outside the plans. The planned generated view will therefore show no declared applications for any assumption, while the project introduction tells readers to "check which designs depend on it".

**Contrary evidence.** The plan gives good reasons for dropping mandatory lists, and the other seven passages describe the activities that rely on them. Q1287 was right that requiring a discoverable `.git` needed its own argument. Repairing that attribution did not require removing the route.

**Repair to consider.** Name file discovery in the assumption, or declare the walk's reliance on it. Before the switch, use the old component lists once as leads for missing relationships.

### 4. Two Check subjects no longer prohibit what others say they prohibit

Q1273 agreed that sharing a computation need not restrict how many commands expose it. The rewritten subjects follow that. Their dependents were not updated.

- **`design@check@a-generated-file-s-currency-is-the-check-s-question`** now says a preview in `generate` "would be possible".
  - `crates/cli/README.md:246` still says currency is "not this command's question" and cites the subject.
  - `crates/knowledge/check/docs/open-issues/index-staged-leaves-the-working-tree-s-generated-file-stale.md:47` describes an "open divergence" from the old exclusive rule. That divergence may no longer exist.
- **`design@check@check-judges-no-given-commit`** now says a second entry point "could share that computation".
  - `crates/knowledge/query/docs/open-issues/no-command-lists-the-entries-two-commits-differ-by.md:30` says it "bars" `check` from doing so.

Both identifiers also still read as the old answer. A contributor could spend time reconciling a conflict the project has already dissolved.

### 5. Two clauses have no equivalent destination

**Requirements imposed by tools.** `principle@responsibilities-and-techniques` ended with "Apply this test to requirements imposed by tools too." The test was to demand stronger reasons as recurring cost or restriction grows.

- Author applies it to instructions.
- `principle:structure-for-judgement` applies it to fields, classifications and relationships.
- `principle:preserve-opportunities-for-judgement` covers confirmation flags.
- A new refusal, gate or lint outside those cases has no such prompt.

By the project's own test in `principle:additional-local-choice`, this is a local choice. The plan's first disposition listed it as one. Q1255 retired the principle without mentioning this clause. One sentence in `principle:structure-for-judgement` would cover it.

**Failures where the boundary is unstated.** `principle@judge-failures-in-context` gave a default: start with ordinary intended use, including interruptions, mistakes and unusual valid inputs. It added that "an unaddressed hypothetical alone does not establish a defect."

- The new table in Implement (line 423) sorts cases into supported, unsupported and independent guarantees. All three assume the reader already knows the boundary.
- Shared reviewer guidance asks who would encounter the problem, which covers much of this.
- No surviving text says plainly what to do when nobody stated the boundary.

This is a risk. I have no evidence of a reader being misled.

### 6. Two rewrites are narrower than their reasons

- **Test access.** `docs/design/naming-and-packaging.md:80` limits the rule on public items to "Model and Check". Line 55 of the same subject says Check also re-exports `Entry` and `EntryKind` from Git, which creates the same exposure. The old principle applied everywhere, and Implement still teaches the general question.
- **Rewording commits.** `crates/history/docs/design/general.md:95` now says old commits returning "matters here because we preserve individual commits" through this repository's merge policy. The history commands also serve repositories that never adopted that policy. The old text tied the concern to any linear workflow that does not squash. The decision itself is unaffected.

## Where the seventeen went

"Holds" means I could act on the destination without the old declaration.

| Retired principle | Main destination | Result |
| --- | --- | --- |
| `judge-design-and-timing-separately` | Design; `fork-choice-in-weak-form` keeps the owner's observation | Holds |
| `judge-failures-in-context` | Implement; correctness role; `no-root-operating-condition` | Holds except finding 5 |
| `scope-of-a-decision` | Design, including unanswered proposals | Holds |
| `preserve-knowledge-for-future-decisions` | Record; `preserving-understanding` | Holds |
| `recover-the-problem` | Design; Author; `design-subjects` | Holds |
| `preserve-uncertainty` | Record; Investigate; searcher role | Holds |
| `purpose-of-structure-and-citations` | `structure-for-judgement`; `citation-purpose`; Record | Holds |
| `reliable-explanations` | Record; `shared-premises`; `methods-together` | Holds |
| `tools-and-judgement` | Design and Implement on recurring operations | Holds |
| `responsibilities-and-techniques` | Author; `value-of-guidance` | Holds except finding 5 |
| `actionable-guidance` | Author; `experience-into-guidance` | Holds |
| `economy-of-delivery` | Author's four forms of economy | Holds, improved |
| `evidence-for-methods` | `evidence-scope`; Author | Holds |
| `verify-claims-before-reliance` | Investigate; `testing-an-answer`; `reuse-investigations` | Holds |
| `distinguish-review-findings` | Shared reviewer guidance; Review | Holds |
| `permissions-and-authority` | Design; `managed-resource-lifetime`; `owner-reservations` | Holds, clearer |
| `test-observable-behaviour` | Implement; the consumer interface subject | Holds except finding 6 |

## Challenges the proposal withstood

- **Inventory.** Of the 30 principles, 13 keep their identity and 17 retire. Two are new, giving 15. All eight assumptions have one home each.
- **Dangling uses.** I found no live citation to a retired principle outside the plans, including in hidden directories and code.
- **Wording drift.** I compared each draft with the active register. Most are identical. The substantive shortenings are `structure-for-judgement` and `conventions-for-modelled-knowledge`, and the surrounding subjects carry most of what was cut.
- **"Can an owner find out what the agent was told?"** This clause left `actionable-guidance`, but `goal@usable-development-methods` already requires it.
- **Trusted publishing.** The rewrite separates configuration from enforcement and is clearer than the original.
- **Do the old problems still apply?** Reluctance to reverse recorded choices, surviving worker processes and leaked test directories all still have an explanation at the point of use.

## Smaller knowledge at risk

- `conventions-for-modelled-knowledge` loses its worked example for requiring inline links over reference-style ones. The remaining design (`crates/knowledge/check/docs/design/paths-and-links.md`) argues only for accepting every form. If the restriction is still a live idea, it needs an issue.
- `docs/open-issues/heads-stand-on-heads-they-do-not-cite.md:53` quotes a sentence about `trustpub_only` that the rewrite removed.

## Coverage and limits

- I read both registers, every subject containing a new declaration, the full diff outside the plans, and the Design, Investigate, Record, Review, Implement and Author methods. I read other roles and subjects selectively.
- I formed findings 1, 2 and 4 before opening the plan's latest sections. The plan and owner exchanges then informed the authority judgements, and informed findings 3 and 5.
- I read the owner exchanges for Q1243–1289 but not the whole session. An earlier or later ruling on migration cost could change finding 1.
- I listed earlier worker reports in the journal but did not read them, so some points may repeat theirs.
- `cargo klarch check` passed on the assigned revision. I ran no tests and did not simulate the reader switch. The post-switch part of finding 3 is inferred from the plan and the current `show` output.
- I made no edits to the checkout and left no processes running.
