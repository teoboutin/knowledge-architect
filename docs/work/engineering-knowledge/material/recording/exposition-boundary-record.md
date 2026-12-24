# Independent review: exposition, subject boundaries and shared premises in the durable record

Branch `engineering-knowledge`, range `fafa74047^` to the working tree (commits fafa74047, ea4d251d5,
8093cad7b and uncommitted changes). Standards applied: `.knowledge-architect/handbook/methods/author.md`
and `record.md` (working-tree edition). The handbook text was used as the standard, not reviewed.

## Scope and coverage

Examined in full, with every claim traced where a source was named:

- `crates/knowledge/docs/design/project-knowledge.md`: the additions to `design-subjects`, the rewritten
  introduction of `design-navigation`, and the new `shared-premises` subject.
- `crates/methodology/docs/design/project-knowledge.md`: the new `explaining-design` subject and the
  rewritten internal sections of `partition-by-argument`.
- `docs/principles.md`: the rewritten `one-home-for-a-claim` principle.
- Supporting: `docs/open-issues/which-relations-should-guide-knowledge-selection.md` (new section),
  `crates/knowledge/docs/design/methodological-knowledge.md` and
  `crates/methodology/docs/grounding/workflow-experience.md` additions, the hook issue in `crates/check`,
  both CHANGELOGs and the plan README.
- Working notes: `docs/plans/engineering-knowledge/recording.md` from "From noticing a discovery" to
  the end, including the uncommitted "Preserve reliable explanations at each point of use" (Q883–Q886).

Sources checked against: commit messages of f0b9e729c, e9be11990, 1a88eac7c, 1e0271968, eee5176f6,
9be9bdb00, 61631efe7, 3d1080101, 4eb69e1f1, 345057b43; the issue file at 2295bd4d1; the v0.12.0
`project-configuration.md` inventory and I4 in `head-rules.md` at 7843c69ee; the current history,
git, check and worktree-pool design subjects cited; citers of `design@knowledge@design-navigation` and
`principle@one-home-for-a-claim`; the checker's internal-heading finding; `cargo klarch show` on
`design@knowledge@shared-premises` (to see what a subject lookup delivers).

Reproduced in a scratch repository under Git 2.53.0 (outside the project, then deleted): the
`git commit -a` pre-commit trial (`with: new`, `without: old`, `HEAD: new`) and the failing
`post-checkout` add (exit 1, worktree listed, second add `fatal: '../w2' already exists`). Both
match the notes and `explaining-design`.

Not covered: the transcripts behind Q879–Q886 (`cargo klarch journal` refused without a session
family, and I did not guess one), so owner attributions are checked against the plan notes only. No
gates run. Handbook quality was not assessed beyond using it as the standard.

## Findings, most consequential first

### 1. The reflog example in `shared-premises` gets the project's own case backwards

**Where.** `crates/knowledge/docs/design/project-knowledge.md`, `shared-premises`, "What would make the
reasoning fail?"; repeated in the new section of
`docs/open-issues/which-relations-should-guide-knowledge-selection.md`; same example in `record.md`.

**Claim.** "Suppose both a recovery mechanism and a cleanup tool account for the expiry of reflog
entries. Replacing the recovery mechanism can leave the cleanup argument intact. Discovering that we
misunderstood expiry can undermine both." Promising to honour a recovery policy is offered as the
*other* variant, the one that creates a real dependency.

**Evidence.** The project has exactly this pair in `crates/history/docs/design/general.md`, and it is
the dependent variant:

- `##no-reflog-entry-holds-a-backup-ref-s-commits` (cleanup) gives its reason as
  "`design@history@old-head-kept` counts a commit that a reflog alone holds as lost, which is why a
  rewrite keeps a backup ref at all", and declares **Relies on: `design@history@old-head-kept`**.
- `##old-head-kept` (recovery) does not rest mainly on expiry. It says the reflog "counts as a loss
  under `design@knowledge-architect@no-operation-loses-content`", and "the owner reported that agents
  kept losing commits in history edits, and that recovering from the reflog was painful".
- The cleanup is `backups`, which deletes the recovery mechanism's own artefacts. Replacing backup
  refs removes what cleanup operates on. The cleanup argument does not stay intact.

So, in this project: (a) correcting a misunderstanding about expiry would not on its own undermine
the recovery choice, which also rests on a loss policy and an owner report; and (b) replacing the
recovery mechanism would not leave the cleanup argument intact. The subject, the issue's trial and
the notes (Open after Q880) present the hypothetical as if it described familiar ground. Nothing says
the real record is the second variant.

**Consequence.** This is misleading dependency advice in the subject meant to teach dependency
judgement. Suppose a contributor applies it to the history record, which the example invites. They
could treat the declared `Relies on` as an "apparently dependent choice that never relied on it" and
weaken or remove it. Or, after replacing backups, they could assume the reflog reasoning in cleanup
still stands. The issue's trial ("Can a reader recover both uses of the evidence without treating
either application as the authority for the other?") will hit the declared reliance in the real
record. Unless told which variant the record embodies, the person running it could misread that as
a query defect.

**Related gap.** The opening states a failure ("A contributor replacing one solution may remove the
only account of a fact…", "when we ask the first subject to mention the fact…") without saying
whether it has been observed. I found no incident in the notes, grounding or issues. The notes
present it as a risk ("risks losing the observation"). `record.md` asks authors to distinguish what
was observed from what is suspected.

**Remaining doubt.** The owner may have deliberately chosen a stylised version in Q883–Q886. Even so,
the subject should say it is hypothetical and point to the real pair as the counter-case. The
handbook's sentence "We keep a backup after rewriting history because Git reflog entries can expire"
oversimplifies `old-head-kept` in the same way, but that is outside this review's scope.

### 2. `design-navigation` no longer resolves the problem it opens with

**Where.** `crates/knowledge/docs/design/project-knowledge.md`, `design-navigation`, opening, table and
rewritten paragraph (uncommitted).

**Evidence.** The opening still motivates the subject with: "A reader starting at the third subject can
miss a qualification obvious to someone who started at the top. Copying it into every subject makes it
easy to leave one copy wrong." The table still says a subject carries "the local consequences of any
shared premises", which implies the premise itself lives elsewhere. The old resolution answered both:
"Keep common premises in the closest enclosing introduction… A premise needed across areas merits its
own subject."

The replacement says introductions supply conventions. It adds that "two uses of a fact in a large
area give little reason by themselves to put it in every reader's path", and points to
`shared-premises`. That subject in turn accepts separate accounts at each use and relies on following
uses at revision. Nothing in `design-navigation` says:

- that the drift risk named in its own opening is now an accepted cost;
- who carries the qualification for the reader entering at the third subject (now: each subject, in
  its own terms);
- how that cost is contained (follow the uses).

**Consequence.** `design@query@...` (`crates/query/docs/design/general.md:126`, `:179`) and
`crates/check/docs/design/registers.md:87` send readers here for entry points and register checks.
Those readers get a motivation pointing one way and a resolution pointing the other, and the table
contradicts `shared-premises`. `record.md`'s rewrite test ("Could a reader now… overlook a cost?")
fails on this subject.

### 3. The drift evidence stayed in the plan while the record accepted the drift risk

**Where.** `shared-premises` "How can repeated explanations remain reliable?";
`partition-by-argument` "Why allow different accounts of the same premise?".

**Evidence.** The notes (after Q879–Q882) collect the evidence that separately maintained accounts
drift. They cite nine inconsistencies across about ten texts (eee5176f inventory, v0.12.0). They also
cite ten reports of missed repairs in an intake of 79 retrospective files (issue removed at
1c50685b4), and say these are "historical examples of drift, with no estimate of its frequency
today". In the maintained record:

- The 79-file evidence appears nowhere (only in `model-recovery.md` and this plan).
- The eee5176f inventory appears only under "When readers need the same standard", as an example of
  divergence between standards. It is not weighed against allowing different accounts of a premise.
- "Why allow different accounts" lists only benefits: local significance, and less material reaching
  everyone. The removed paragraph's argument ("Repeating the premise in each subject creates several
  places for it to drift") has no successor stating the accepted cost.
- "On revision follow the uses… Look for implications in other words and for uncited uses" is a
  mitigation that no tool supports. The open issue on relations is exploring that. The subject neither
  says so nor states how often missed repairs occurred.

**Consequence.** A later contributor reconsidering this choice cannot see what the project knew about
the cost it accepted. An attractive alternative, one home with derived delivery, could be dismissed
for a weaker reason than the real one, or not dismissed for the right reason. This is the
"Reasoning: which costs or compromises did we accept?" gap in `record.md`.

### 4. The rewritten principle lost its reasoning, and its title and slug now mislead

**Where.** `docs/principles.md`, `### Keep independently useful explanations reliable
##one-home-for-a-claim`.

**Evidence.**

- `docs/principles.md` opens by saying each principle "explains what to examine and how it can change
  a decision". The old text stated its reason: "a later editor misses it and someone acts on a false
  premise even though the reference still resolves". The new first paragraph is a set of questions
  ending "See `design@knowledge@shared-premises`". The second gives directions ("Cite…", "Preserve…",
  "prefer a common source") with no reason. Only the unchanged disposable-checkout example carries any
  argument.
- "Prefer a link or a presentation derived from that source when it gives readers what they need" was
  dropped. That changes a judgement, not just wording. The reasons are in the notes ("Selection,
  teaching, applying a rule and reaching a reader at the right moment can each justify another
  presentation") and partly in `partition-by-argument`. The principle does not say the preference was
  withdrawn, or why.
- The title names the subject-boundary concept ("independently useful explanation", per `record.md`),
  but the text is about shared premises and common standards. A reader scanning titles would expect
  guidance on subject boundaries.
- The slug `one-home-for-a-claim` implies the answer the rewrite softens. The uncommitted plan note says
  "The local principle keeps its existing identifier during the transition". That is a defensible
  decision, but it is recorded only in the plan. The one citer,
  `.knowledge-architect/open-issues/the-root-git-section-restates-its-heads-in-more-than-one-sentence.md`,
  still relies on it only for "a maintainer… needs to find the advice that depends on them". The last
  paragraph of the principle still supports that, so this citer is not broken.

**Consequence.** For every component (`Applies to: *`), the principle now delivers directions without
grounds. A reader challenging it has to find a knowledge-crate design subject first. The slug suggests
a stricter rule than the text. Until the plan retires the principle, a reader of the principle cannot
tell that this mismatch is intended.

### 5. Owner provenance has been softened or lost in two places

**(a) "The owner recalls…"**, in `design-subjects`, "How much belongs in one subject?". The record
says: "The owner recalls that trying to preserve those divisions in the record led to further splits
during review." The notes say: "The owner recalls discussion threads turning into individual decisions
which reviews then asked to split. **Other problems also contributed.**" The record drops the
qualification, so the owner's recollection now reads as the explanation of the splitting. I could not
reach the transcript to check the original wording.

**(b) The cost of repeated delivery.** "When readers need the same standard" argues: "Delivering it
several times has a separate cost in attention, sometimes justified when activities start
independently." That descends from owner rulings the notes trace (Q35, 3d1080101, 4eb69e1f1,
345057b43):

- the cost of reading material many times where it is not needed;
- an instruction "may reach the developer in each text loaded at the act it governs";
- the root `CLAUDE.md` never restating the primer.

The record gives no attribution. It also replaces the owner's dividing line (instruction versus
information, reaching the reader at the act) with a different one ("activities start independently").
It does not say whether this is a deliberate change of judgement, as `record.md` asks. The superseding
goal was retired at b587c252d, so the ruling may no longer bind. The record should still say where the
reasoning came from and what changed.

**Consequence.** A future contributor weighing fragments against single sources may think the
judgement is the session's own and open to free revision. They could also miss that the owner once
drew the line differently and had reasons.

### 6. The "same standard" material is filed where its readers will not look

**Evidence.** "When readers need the same standard" sits inside `partition-by-argument` ("Organize by
the question the reader brings"). Its question is how one evolving standard reaches an author and a
reviewer, which is a delivery question. Fragments and delivery are discussed in
`crates/methodology/docs/design/instruction-delivery.md` (`project-additions`, `teaching-a-method`).
The principle's "prefer a common source and check that each receives the criteria at the point of use"
cites nothing.

**Consequence.** Someone deciding whether to share a fragment between author and reviewer roles would
search delivery, not subject boundaries, and would miss this. `record.md`'s own heading test ("Can a
reader anticipate the answer…?") fails for this section. Moving it, or giving it a landmark that
`instruction-delivery` points to, would fix the route.

### 7. Smaller accuracy and pointer problems

- **Wrong pointer.** `shared-premises` ends "See `design@methodology@partition-by-argument` for how
  authors can recognise that risk". The risk is a resolving reference beside an invalidated inference.
  `partition-by-argument` does not discuss revision or following uses. The handbook's "Connect and
  maintain the account" and the principle's last paragraph do.
- **Possibly nonexistent mechanism.** "Even a checked quotation could match unchanged words…" refers
  to a capability the project does not have. Verbatim quotations at destinations are only a candidate
  in the open issue. A reader could infer the mechanism exists.
- **Overstated report.** `partition-by-argument`: "The commit reports that the original caller still
  needed the entire definition" (f0b9e729c). The commit reports that the one citer "keeps its citation
  of the kept slug, which states the whole set of holders and cites the other two". "Needed" is a fair
  inference, but the commit does not report it.
- **Related pre-existing gap.** The real case illustrates the transitive-reliance question the
  handbook raises. `backups-drop-only-what-another-ref-holds` declares reliance on the holder subject
  and `another-backup-ref-holds-nothing`, but not on `a-worktree-head-holds…` or `no-reflog-entry…`,
  although the holder set is their union. Worth an issue if the history record is revisited. It was
  not introduced here.
- **Unmarked predictions.** "Teaching only failure cases could lead writers to invent a defect"
  (`explaining-design`) and "Moving it to an introduction can obscure its local significance"
  (`partition-by-argument`) are reasoned predictions without observed grounds. They are hedged with
  could/can, which is adequate. If either becomes decisive for a later choice, mark it as anticipated.

## Verified without concern

- `explaining-design`: 1a88eac7c treated the failed worktree as the run's own creation (it cites the
  principle on writes the tool made). The 1e0271968 final review reproduced a failed checkout removing
  work. `take-resets-slot` now states that "no release relinquished it". The hook issue and the 9be9bdb00
  owner ruling are represented accurately, including that the reason for hook support remains open.
- Both Git trials reproduce under Git 2.53.0 as stated.
- `experience-into-guidance` and the "Report form incidents" grounding match the issue at 2295bd4d1:
  13 of 45 searchers; 113 lines refused, of which 72, 38 and 3 fall in the three categories.
- The eee5176f inventory: the v0.12.0 `project-configuration.md` reports "about ten texts… nine
  inconsistencies" in the installed text at that commit. I4 at 7843c69ee is the measurement/command
  case. The design hedges the "fail review" scenario with "could" and calls it a judgement.
- `partition-by-argument`'s claim that the model and query records cite `design-navigation` for
  different reasons holds: model `entities-and-headings.md:54`, `:102` (shared namespace); query
  `general.md:126`, `:179` (entry points).
- The checker does report a design subject without an internal heading (`finding.rs:35`), consistent
  with the claims about the trial example.
- The plan marks Q883–Q886 as settling the "Open after Q880" questions. The plan README reflects the
  new state.

## Overall judgement

The exposition material (`explaining-design`, the `design-subjects` addition and the grounding) is well
sourced and mostly accurate. The shared-premises change is where the record falls short of its own
standard. Its central example contradicts the project's real dependency (finding 1).
`design-navigation` now argues against its own resolution (finding 2). The accepted drift cost and its
evidence stayed in the plan (finding 3). The principle that every component inherits lost its
reasoning (finding 4). Findings 1 to 3 should be repaired before integration. They concern exactly the
dependency judgement this change sets out to teach.
