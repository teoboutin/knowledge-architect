# Independent review: subject boundaries and shared premises (fafa74047 → working tree)

Reviewed tree: `engineering-knowledge` at 8093cad7b plus uncommitted changes in ten files
(record.md sha256 prefix `efbca6918a055b54`, read after the edit that landed mid-review).
Standards applied: `.knowledge-architect/handbook/methods/author.md` and `record.md`.
No files changed except this report. No gates run.

## Summary

The owner deliberately relaxed the old preference for keeping each fact in one place. That
relaxation is authorised. On 2026-12-17 the owner said they would "strongly advise against"
restatement. On 2026-12-20 they moved to "relaxing a lot the ask for avoiding restatements"
(Q880) and then approved Q883–Q886. The revised method mostly carries that ruling faithfully.
Some losses and risks remain:

1. **Important.** When traced to the repository, the example behind the shared-premise
   argument shows a real dependency, which the new guidance treats as hypothetical or misleading.
2. **Moderate.** The latest edit drops "cite it" from the case where a project policy supplies
   the premise. Next to "Neither needs to cite the other", the example now teaches what to leave
   out without teaching the link that keeps the advice findable.
3. **Moderate.** The design record and the delivered method now disagree about where a
   comparison shared by several subjects goes.
4. **Moderate–low.** The session's own analysis identified "maintenance locality" as a
   pressure on boundaries. The old method contained it ("changes are independent"). The
   delivered method dropped it without a recorded reason.
5. **Low.** The principle lost its preference for *derived* presentations. That preference is
   separate from the presumption against restatement that the owner relaxed.
6. **Low.** The second imagined change, "correct the premise", leads to no action for the
   author in the ordinary case.
7. **Nits.** The principle's slug now names the stance it abandons; the deferral is recorded. The
   records do not attribute the owner's change of judgement.

## What the older guidance was solving

| Source | Prescription | Problem it addressed |
| --- | --- | --- |
| 3d1080101 (2026-12-13), goals `each-statement-once-for-each-reader`, `only-what-a-developer-needs-is-written` | Two texts that reach the same developer in the same work do not both state a statement. | The owner listed two costs: tokens read on every session, and "statements that drift and must be kept true". |
| v0.12.0 `crates/agent-skills/docs/rejected.md#head-split-by-independent-reversal` | Rejected splitting wherever reversing one part leaves the other standing. | Four audits found that the test split a rule from its own exception. They replaced it with "parts losing to different nearest rivals". |
| v0.12.0 decision-recording SKILL, `##current-design` | Split a subject when its cluster exceeds a worker's word budget or when "its heads answer questions about parts of the Component that change apart". | Delivery size, and keeping together what changes together. |
| f0b9e729c | Split the holder head into three because each part defeated a different rival. | The rival-per-head rule. The commit itself notes that the one caller "states the whole set of holders and cites the other two". |
| eee5176f inventory → v0.12.0 `rejected.md#directive-hand-copied-wherever-delivered` | Restatement limited to one sentence plus a pointer. | Nine inconsistencies across about ten hand-copied texts. In one, a writer supplied a measurement but omitted the reproducing command the reviewer expected. |
| b587c252d (owner, 2026-12-17, `docs/plans/project-foundations/material/transcripts/1.txt` ≈ l.4623) | The goal was demoted to `principle@one-home-for-a-claim` ("Prefer directing readers there or deriving the other presentations from it"). | Owner: "the restatement drifts … even with a reference … if the restatement is never reliable, then the reference must always be followed, then the restatement itself is always a waste of tokens … I would not prohibit that, but I would strongly advise against." |
| c54411bfc (2026-12-20) | "Put [a shared premise] in the narrowest introduction they share", together with query changes that deliver enclosing introductions to each investigator. | A premise written once in an introduction would still reach a reader who enters at the third subject. |

The working tree keeps the defences against the core failures:

- **Rule split from its exception.** Handled by "Complete explanation … Keep decisive
  qualifications with the answer" and the worktree-HEAD example.
- **Drift between copies of one standard.** Handled by "When several readers must apply the same
  evolving standard, prefer one maintained text". This is backed by the eee5176f evidence, now
  cited in `design@methodology@partition-by-argument`.
- **Missing premises when entering partway through.** Handled by "Keep essential qualifications
  within reach on either route".

The owner's 12-17 argument that a paraphrase which must always be verified is a waste of tokens
survives as "A paraphrase everyone must verify by immediately reading the original can cost
both readings". I found no loss of the rule-and-exception lesson.

## Findings

### 1. The motivating example is a real dependency in this project (important)

**Evidence.** The method's example (record.md, "When explanations share a premise"), its rationale
in `design@knowledge@shared-premises`, the session's Q883 argument and the new open-issue exercise
all present backup creation and backup cleanup as two *independent* uses of "reflog entries
can expire". Each says that replacing the recovery mechanism "can leave the cleanup argument
intact". The Q883 message describes an arrow from recovery to cleanup as "a misleading
relationship" produced by "an indiscriminate preference for one home".

The project's own record contradicts this reading:

- `crates/history/docs/design/general.md:733-743`, `##no-reflog-entry-holds-a-backup-ref-s-commits`:
  "`design@history@old-head-kept` counts a commit that a reflog alone holds as lost, which is why
  a rewrite keeps a backup ref at all". It declares **Relies on: `design@history@old-head-kept`**.
- `##old-head-kept` (l.600-612) rests on `design@knowledge-architect@no-operation-loses-content`.
  It also rests on the owner's report that "recovering from the reflog was painful".

So cleanup discounts reflog entries because of a *project policy*: a commit held only by a
reflog counts as lost. Expiry alone is not the reason. That is exactly the case the method
handles separately ("If cleanup also promises to honour the rewrite tool's recovery policy,
point to that policy"). The open issue (`docs/open-issues/which-relations-should-guide-knowledge-selection.md`,
"Try a shared premise") treats that promise as something to "then add". The repository already
has it. The plan's sketch of a reorganisation (recording.md, "What keeps a commit reachable after
cleanup?") also summarises the reflog case as "A reflog can expire", which drops the policy link.

**Consequence.**

- The handbook example is labelled hypothetical ("Imagine a tool"), so it remains internally
  coherent.
- The rationale record and the owner-facing argument present the independence as a finding
  about this project. The owner approved Q883–Q886 partly on that basis.
- The plan proposes reorganising these exact history subjects. A contributor doing that under
  the new guidance could remove `Relies on: old-head-kept` as a "false dependency". The method
  and its design subject would appear to endorse that, even though the dependency is real. The
  only account of why a reflog-only commit counts as a loss would then be cut off from the rule
  that depends on it.

**Remaining doubt.**

- A narrower reading exists: cleanup could still distrust reflogs on expiry grounds alone if
  backups came from some other mechanism. The design subject's "can" is literally true.
- The general distinction (shared evidence versus reliance on a solution) remains sound and
  owner-approved. What fails is the example used as evidence for it.

**Suggested direction.** Do not treat this as a reason to reverse Q883. Report it to the owner.
Then either use the real history record as the worked case, showing that the dependency exists
through policy, or say plainly that the example simplifies it. Also add a note to the plan
before the history subjects are reorganised.

### 2. The policy-premise case lost its instruction to cite (moderate)

**Evidence.**

- The working tree before the mid-review edit had: "When a project policy supplies the premise,
  cite it and explain the local consequence."
- The current text has: "Ask which details could change without affecting the advice. For
  example, tell a reviewer to save a reproducer … A policy change could affect that advice.
  Giving the exact directory layout here could leave stale instructions …"
- The paragraph two above it says: "Neither needs to cite the other just because it mentions
  the same fact."
- The local principle still says "Cite maintained project knowledge where it governs a choice".
  However, `docs/principles.md` does not ship to adopting projects. The general "Cite the
  particular premise or explanation" in "Connect and maintain the account" sits three sections
  later.
- In the Q884 proposal the owner approved, the bullet "Make dependencies on maintained project
  knowledge discoverable" came first. It now appears in the delivered method only through the
  cleanup-promise sentence.

**Consequence.** author.md asks: "Read a shortened passage without the original. Can a reader
still … apply the exceptions?" A reader of this section now has one example where a link is
*not* needed (a shared fact) and a second example (a policy) that teaches only what to leave
out. Someone revising the disposal policy finds the reviewer advice only if it links to the
policy. That is the very failure `principle@one-home-for-a-claim` and the eee5176f evidence
describe. The policy example is also the only place where the method distinguishes the
project-policy case from the external-fact case. In the Q883 table that distinction carried
the decision about what deserves maintenance.

**Doubt.** "Connect and maintain the account" may be judged enough. The change may also be a
deliberate shortening. Nothing in the plan records a decision to drop the citation.

### 3. Design record and method disagree on shared comparisons (moderate)

**Evidence.**

- The method (record.md, "Keep the reasoning with the choice") changed from "Give a shared
  constraint or comparison a discoverable home where several subjects can refer to it" to
  "Give a constraint or comparison its own subject when it answers an independently useful
  question".
- `design@methodology@rejected-citation-direction`
  (`crates/methodology/docs/design/project-knowledge.md`) still ends: "For a shared argument,
  choose the subject where it can be maintained and link from other uses."

**Consequence.**

- The method no longer covers the case that the old sentence addressed: a comparison that
  several subjects use but that nobody would look up by itself. The shared-premise section
  covers facts, and its "Neither needs to cite" points toward restating.
- The design record still prescribes one home with links. A maintainer cannot tell whether the
  narrowing was intended. record.md's own rule applies: "distinguish a deliberate change of
  judgement from a change of wording".
- Arguments about rejected alternatives are closer to an "evolving standard" than to a stable
  external fact. So Q884's reservation about evolving standards may apply here.

### 4. The maintenance-locality criterion was dropped without a reason (moderate–low)

**Evidence.**

- Old method (34f0dd3dc): "Separate them when readers ask distinct questions, **changes are
  independent** or a precise address would help."
- v0.12.0 SKILL: split when heads "answer questions about parts of the Component that change
  apart".
- The session's own Q879 analysis listed "Maintaining knowledge: Keep material likely to change
  together in one place" among five pressures.
- The delivered four-concept table covers understanding, finding, shared context and landmarks.
  It has no maintenance consideration.
- The plan records "A distinct implementation site alone would make a poor reason to split".
  That is narrower than change-together.

**Consequence.**

- When two subjects state the same mechanism for different callers, the new guidance accepts a
  local restatement. Under the old criterion the explanations would stay together because they
  change together.
- The history explains why splitting by *independent reversal* was rejected. It does not explain
  dropping the converse heuristic of *keeping together what changes together*.
- This matters more now that restatement is permitted.

**Doubt.** Owner Q880 argues that independently useful explanations are easier to maintain even
with restatements. That may be the intended answer. If so, the record should say so.

### 5. The preference for derived presentations disappeared (low)

**Evidence.** HEAD principle: "Prefer a link or a presentation derived from that source when it
gives readers what they need." The working tree keeps only "prefer a common source" for evolving
standards.

**Consequence.**

- Deriving a presentation, for example a generated register, an assembled fragment or a checked
  quotation, is a way to restate without drift. The owner relaxed the presumption against
  restatement. A presumption in favour of derivation is a different thing.
- The plan and the open issue still investigate checked quotations and generated registers. With
  the preference gone, nothing tells an author facing a restatement to ask whether a tool could
  derive it.
- The Q884 proposal text also omitted derivation. The owner may have approved the omission
  without weighing it.

### 6. The second imagined change gives the author nothing to do in the ordinary case (low)

**Evidence.** The table's second row ("Correct the shared premise … check both the recovery and
cleanup arguments") describes what a *later corrector* must do. For an ordinary fact without a
shared account, the method gives the *author* no action that follows from that row: no link, no
grounding, no searchable term. `design@knowledge@shared-premises` puts the burden on revision:
"Look for implications in other words and for uncited uses as well."

**Consequence.** author.md's "Give the reader a way to succeed": the exercise lets the author see
that a correction would affect both uses. It then leaves the corrector to rediscover them by
concept search. This is the risk the owner accepted. Even so, the author is not told which wording
would make the uses findable. For example, the author could name the Git behaviour in the same
terms in both places.

### 7. Nits

- `principle@one-home-for-a-claim` is now titled "Keep independently useful explanations
  reliable". The slug names the stance the change abandons. record.md says to reconsider a slug
  that "now implies a false answer". The plan records the deferral and its trigger ("before
  retiring it"), so this is a tracked transition.
- Neither design subject attributes the relaxation to the owner (Q880, Q884). Neither mentions
  the owner's earlier 12-17 stance. The plan's "Q883 through Q886 settled" does not say who
  settled them. Principles can be revised through ordinary design authority, so this mainly
  costs a future reader who is weighing whether to tighten the principle again.
- `design@knowledge@design-navigation` still opens with "Copying it into every subject makes it
  easy to leave one copy wrong". Its new paragraph says that two uses give "little reason" to
  move a fact to an introduction. These are compatible ("every" versus "two"), but no sentence
  connects them.

## Old prescriptions that no longer earn their place

Losing these is justified:

- "narrowest introduction they share". The owner approved Q885 on a sound argument: putting a
  fact into an introduction makes every reader encounter it. The delivery tooling from
  c54411bfc still serves conventions and orientation.
- "changes are independent" as a reason to split, read as independent *reversal*. v0.12.0 already
  rejected that reading.

The remaining mechanical README-navigation rules in "Organise subjects for readers" predate the
scope. I did not judge them.

## Coverage and uncertainties

**Read in full:**

- record.md, both before and after the mid-review edit, and the bundle copy, which is identical
  modulo substitutions;
- author.md;
- the diffs for record.md, principles.md, both `project-knowledge.md` design areas, the plan and
  the open issue;
- the knowledge review role.

**Traced:**

- 3d1080101;
- the b587c252d foundations transcript excerpt;
- the v0.12.0 rejected entry and the split criteria in the SKILL;
- the f0b9e729c message;
- the c54411bfc and 34f0dd3dc origins;
- the history crate's reflog and old-head records;
- the owner's answers to Q872–Q886 in the main session transcript under `~/.codex/sessions/2026/12/15/`.

**Not done:**

- I did not re-run the Git trials or the checker.
- I did not read the v0.12.0 `restatement-size-test` text itself. I relied on the summary in the
  17 December transcript.
- I did not assess the fafa74047 exposition tables beyond the boundary and premise questions.

**Uncertainties:**

- The record.md text changed during the review, so a later edit may already address finding 2.
- Findings 4 and 5 may reflect intent the owner expressed orally but no record captured.
