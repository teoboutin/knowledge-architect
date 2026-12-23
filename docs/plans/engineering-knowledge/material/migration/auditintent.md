# Transcript review of the Knowledge migration

## Verdict

The migration respects the agreement at Q1370 to Q1374 in its actions. The
smoke study came first, the gap branch was reviewed before it was brought in,
history is linear, no behaviour changed on the main session's own authority
and nothing reached main. The record states most owner positions accurately.
Two later agreements are missing where an older view now stands alone.

The account prepared for the owner is weaker than the work. Someone returning
to `migration-report.md` could not tell what is finished, what was reviewed,
which checks passed or which choices need them most. One undecided question is
also recorded as an agreed gap. I would repair findings 1 to 5 before calling
the branch ready to merge or close to it.

| # | Finding | Kind | Weight |
| --- | --- | --- | --- |
| 1 | The owner's report gives no state of coverage, review or verification | Demonstrated | High |
| 2 | A gap treats an open scope question as agreed | Demonstrated | High |
| 3 | The outcome of the root design search is not reported | Demonstrated | High |
| 4 | Two subjects keep an earlier position where the owner later agreed something else | Demonstrated | High |
| 5 | Questions raised for the owner stayed in the supporting reports | Demonstrated | Medium |
| 6 | The agreed direction for custom registers is only half recorded | Demonstrated | Medium |
| 7 | Findings of the last two audits await a response | Partly checked | Medium |
| 8 | Later owner input has no preserved exchange | Risk | Medium |
| 9 | Two links in the plan point to a renamed heading | Demonstrated | Low |

## Scope and evidence

I reviewed commit 41465d6f7 against origin/main at fecf832ea. The gap branch
ends at a46f8d371 on this branch, so the migration proper runs from there.
Line numbers refer to 41465d6f7. The branch reached 889378a1a before I finished.
I read that difference and say where it changes a finding. It leaves the
owner's report, the working agreement and the parent plan as they were.

Q numbers refer to the numbered questions of the owner discussion. L numbers
are lines in the local text extraction of it, which ends when the work was
approved. I read the final exchanges in full from Q1364 and followed earlier
ones selectively. The extraction shows what was sent. It cannot show what the
owner read. I ran no build, test, gate or checker.

Files named without a directory are in docs/plans/engineering-knowledge.
Supporting reports are in its material/migration directory.

## How the work compares with the agreement

| Agreed | What I found |
| --- | --- |
| Study the smoke test first (L67871) | Done and independently challenged. I compared the four main corrections in `smoke-review.md` with `smoke-test.md`, and all four were applied. |
| Review, repair and incorporate the gap branch (Q1373) | Both reviews were written before the first commit was applied. The code review says its mutation checks never finished, and the owner's report says so too. |
| Organise by question across components, with an inventory (Q1370) | Done. The five registers went from 318 to 283 subjects. I found no citation of the 46 removed identifiers outside plans and changelogs. |
| Use Claude for investigation and review, keep synthesis (Q1371) | Nineteen supporting reports were preserved at the reviewed commit, all identical to their local originals. |
| Reserve responsibilities and product behaviour (Q1372) | Respected. Every Rust change after the gap branch is in a comment. Handbook edits add advice and no duty. |
| Do not open a pull request or merge, push regularly (Q1374) | No merge occurred and the branch was pushed at the reviewed commit. I did not query GitHub for pull requests. |
| A branch ready to merge or close to it (L67992) | Not yet. See findings 1, 4 and 7. |
| Look for misplaced knowledge in the root design (L67994) | Investigated in depth. The result is only partly applied and is not reported. See finding 3. |

## Findings

### 1. The owner's report does not say where the work stands

The working agreement sets two requirements for this report. It should lead
with the decisions the owner can still influence (`migration-method.md:149`).
It should also keep a short account of areas completed, uncertain coverage,
review and verification, with the next useful starting point (line 155).

`migration-report.md` opens with starting points and progress, then adds one
section for each investigation in the order they arrived. Decisions sit inside
those sections. The second requirement is unmet.

- Line 12 says independent review of the gaps “precedes integration”, although
  line 19 says they are already on the branch.
- Line 36 says the component drafts are in progress. They have been integrated.
- No line reports a gate run.
- No line mentions the closing audits.
- `README.md:58` still tells the next contributor to continue with
  methodological knowledge.

The missing facts matter. A gate run named for 4eed9e6cb reports all eight
gates passing. Later commits change source comments and records, so that result covers
neither the reviewed commit nor the current one. An earlier run named
for 9a641292c failed its test gate with 14 failing targets. One of those was a
documentation test that found several builds of the same crate, which suggests
a disturbed build directory. I did not establish the cause of the others. The
owner should hear about the failure and its explanation, or that there is none.

Coverage is also uneven in a way only a comparison shows. No subject in Model,
Check or Query has the text it had on main. In the parent register 16 of 30 do,
and in Methodology 18 of 73. Many of those were probably revised earlier, on
the branch that preceded this one. The report should say whether they were
re-examined and judged sound or not reached.

**Suggested repair.** Put the open decisions first. Follow with a short status
naming the revision covered by each review and gate run, what the audits left
open and where to resume.

### 2. A gap presents an open question as agreed

The working agreement says never to mark an undecided direction as agreed
(`migration-method.md:56`).

`crates/knowledge/query/docs/design/lookup.md:199` marks an implementation gap
for `id`. It says the common verdict “would also require every existing
citation to resolve” before `id` answers. Two choices are folded into this.

The first is whether relational validity covers ordinary citations in prose.
What the owner accepted at Q1322 and Q1323 concerned declared relationships,
and the example given was a reliance on a nonexistent subject. The principle
keeps that wording at `reading-explanations.md:77`, in
crates/knowledge/docs/design/project-knowledge. The discussion recovery said
the ordinary citation “deserves an explicit answer” (`transcript.md`, finding 1).

The second is whether `id` counts as exploration. The query investigation put
this to the owner as a question and marked no gap (`queries.md`, “Questions
for the owner”). The owner's report does disclose the choice with “I treated
`id` as exploration” (`migration-report.md:235`). It presents blocked lookups
as a consequence and does not mention that ordinary citations are themselves
an open part of the scope.

**Consequence.** Whoever implements the verdict could refuse all exploration
because of one stale citation in a comment, and cite the design as authority.
A contributor choosing a name after writing its citation would be blocked too.

The Query audit reached the same conclusion. It too drew on the discussion recovery.

**What could change this.** My assignment describes later owner input as
covering all structural and relational conditions before any exploration. That
may include both cases. I could not read the exchange. If it settles them, the
principle should say so plainly. Otherwise this passage should state present
behaviour and leave the question open.

A related choice was also made without being reported. Model's record says that
a malformed changelog entry does not prevent a model from being built, because
no identity depends on it (crates/knowledge/model/docs/design/changelogs.md:159).
The release investigation called its application to the verdict an inference
and noted that the owner had not been asked (`release.md`, “Open questions”).
The reasoning seems sound to me. It belongs in the same short discussion.

### 3. The owner's question about the root design has no answer

On approving the work, the owner asked specifically whether knowledge recorded
outside Knowledge was misplaced, naming the root design home and local
instructions that might dissolve into shipped methods.

`roots.md` answers in nine sections. Part of it was carried out. The run phases
moved to Check, the account of the Model boundary was rewritten, two subjects
moved into Knowledge and the local guide lost its ban on history. The three
issues that used a reversed rule were corrected.

The owner's report cites this investigation only for Model's role. It mentions
the guide and the three issues without connecting them to the question. It does
not say what remains. These parts were left undone and are not mentioned.

| Conclusion in `roots.md` | State at 41465d6f7 |
| --- | --- |
| Ten root issues need moving, closing or reframing (section 7) | Nine are unchanged. The tenth had a two-line edit. |
| Component explanations argue from criteria nobody can look up (section 4) | About ten passages in docs/design/components.md still appeal to the component criteria. |
| No subject explains writing for a reader who lacks this project's record (section 6) | I found none. `.knowledge-architect/release.md:54` still gives the rule without a reason. |
| A test that cannot observe an effect may reveal a gap in the interface (section 8) | I found no successor in the Methodology record or handbook. |

Leaving these for later can be right, since the agreement warns against a
general migration of other components. The omission is that the owner cannot
see the choice. The third row deserves most attention. It concerns
every instruction shipped to adopters, and the reasoning survives only in the
history of v0.12.0 and in a plan report.

### 4. Two subjects state an earlier position without the later agreement

The Methodology audit raised both cases from committed history. I checked them
against the exchanges.

**The purpose of transcript review.** At Q536 (L41127) the owner put first the
match between what they saw in the conversation and what really happened, because
that is their understanding of the work. They called unrecorded knowledge
“important too, but secondary”. Q539 (L41252) confirmed protecting the owner's
understanding as the primary rationale. The subject
`design@methodology@check-the-account-the-owner-received` opens with an
earlier statement of three concerns, starting with what the agent forgot. The
quotation is genuine (L500) and the order it suggests was superseded. A
maintainer could reverse the priority of the role and cite the owner for it.
The delivered method still has the right order.

**The markers on each page of a tool response.** At Q363 and Q364 (L36574 and
L36575) the owner agreed to remove most visible transport details. They wanted
an indication only at the end, replaced by an instruction when more remains.
`former design bounded-answer (methodology)`, in Methodology's tool-responses.md, asks
for the span, sizes and next step at both ends and does not mention the
agreement. The planning investigation raised this as its first question for the
owner (`method3.md`). The owner's report covers that investigation without it.
Trials where a harness kept only the first lines are a good reason to reopen the
choice. Nobody has reopened it with the owner.

The same transcript subject says a session that leaves out an essential
responsibility “should tell the owner”. The introduction to the handbook asks
for more. The responsibility holds unless the owner deliberately decides
otherwise. The sentence should not read as permission.

### 5. Questions for the owner stayed in supporting reports

Several investigations end with questions addressed to the owner. The report
carries some of them well, such as nested archives in plans, removal of
untracked handbook files, skipped releases, short exchanges and transcript
review, and the audit inventory. These do not appear in it.

| Question | Source |
| --- | --- |
| Should opening a plan show its other documents, and may a draft leave one unlinked? | `plans.md`, `registers.md` |
| Should angle-bracketed targets and link titles stay supported? | `transcript.md`, finding 4 |
| Is the README link gap correct? The investigator asked for confirmation before integration. | `links.md` |
| Should a component inside a location still be refused, given that the recorded reason does not hold? | `links.md` |
| What is the `entries` level of the citation-free rule still for? | `language.md` |
| Is 10% a useful limit for the scanning lints when measurements fall on both sides? | `language.md` |
| Should adopters receive warning signs that our own methods are failing? This could add a responsibility. | `method1.md` |
| When can the reading of old Claude installations go? | `assembly.md` |
| Should `Report` be closed to construction outside Check? | `api.md` |

I can settle the third. At Q732 (L48773, accepted at L48781) the owner accepted
inline relative links, images and parent directory traversal within the
repository. The gap in Check's paths-and-links.md:161 follows that agreement.

One preference also went missing. At Q570 (L42072) the owner said that in the
long term they would prefer to remove the Rust extension capability. At Q574
(L42176) they connected this with distributing an installed binary. The issue
`issue@knowledge-architect@distribution-without-rust-extensions` asks the
question without recording the preference at the reviewed commit. Commit
f143e98c9 adds it accurately and keeps the decision open. The owner's report
still omits it.

Listing all of these at equal length would bury the important ones. I would
group them under a heading for smaller choices, each with a recommendation.

### 6. Custom registers record half of what was agreed

At Q1315 to Q1317 the owner agreed to three points and asked for them before
the next release. Warnings and declared reliance should become available to
custom subjects. Inventories should show internal headings. The heading-based
shape should be phased out for collections of explanations.

`design@knowledge@custom-registers` now marks the first two as a gap
(`kinds-of-account.md:402`). Two problems remain in the same subject.

- Line 419 advises extending the special declarations to another collection
  “only when a reader has a use for that meaning there”. This follows the gap
  and reads as a condition on work already agreed. The discussion recovery had
  asked for that caution to be limited to schemas.
- The planned retirement of the heading shape is absent. Only the issue and
  the roadmap lead to it.

An adopter choosing a register during the upgrade is the reader the owner had
in mind. That reader could still choose the shape we intend to retire.

### 7. The last two audits await a response

Six audits closed the work, this one included. Repairs for the delivery audit
are in 41465d6f7. Those for the record and technical audits followed in
f143e98c9 and 889378a1a. I compared the main findings of these two with the
repairs, and each I checked was corrected in the record or preserved as an
issue. Nobody independent has reviewed the repairs. One worth a trial is the new advice to
check a single commit with `<rev>^!`, which the auditor had asked to test first.
I found no statement that it was.

The Methodology and Query audits arrived last, and repairs for the Query audit were
being staged as I finished. Besides the points above, these
findings deserve attention first. I did not verify them.

| Finding | Where the audit places it |
| --- | --- |
| A partition can silently omit a damaged goal or issue inside its own selection, although the subject promises a refusal | query/docs/design/selection.md:74 |
| A Model subject still says other registers can be examined while one is malformed, which the owner withdrew | model/docs/design/registers/subjects.md:88 |
| Whether `anchors` falls under the common verdict is recorded only in the plan | query/docs/design/lookup.md:235 |
| The retired verification rule is described as stricter than it was | methodology/docs/design/participation/working-with-owners-and-agents.md:169 |
| No shipped method says that the main session carries its own implementation, and the design does not say so | methodology/docs/design/planning-and-implementation/planning-and-implementation.md:393 |

Paths in the table start at crates/knowledge. The first one could send workers
out with an incomplete assignment today.

One lead from the gap code review also has no trace that I could find. The
public `ShowArgs` has a `tag` field whose type an embedding project may be
unable to name (crates/cli/src/cli/mod.rs:416).

### 8. Later owner input has no exchange behind it

Two statements come from messages after the discussion extract ends. One gives
memory pressure as a reason to keep reviewer slots. The other asks for a single
Model function that covers every condition for exploration.

Both are recorded faithfully as my assignment describes them.
`design@worktree-pool@slot-persistence` separates repeated compilation, peak
memory and storage, and attributes only the general reason to the owner. The
verdict may be cached on its model as a boolean, takes no account of the query
and is marked as unbuilt. The work stays in
`issue@knowledge@validate-record-for-exploration`, with no code change.

A later reader cannot check either attribution. The delivery audit also found
no source for the first. The second now shapes the wording of a principle and,
as finding 2 shows, its exact scope matters. Preserve the relevant messages,
or a dated excerpt with the question they answered, in the plan's material.

### 9. A renamed heading broke two links

The heading in `recording.md:696` changed from “Open after Q1331” to “Settled
after Q1331”. `README.md:55` and `implementation-gaps.md:5` still link to the
old fragment. The gap record review had warned that renaming it needed care.
The checker does not examine fragments, so a pass reveals nothing here.

## What the owner could understand today

| Topic | Could the owner judge it from the report? |
| --- | --- |
| The single verdict and why it is deferred | Yes, apart from its scope over ordinary citations |
| Whether Check and Model should merge | Yes. It is presented as open, with a trial to run first. |
| Untracked files removed from the handbook | Yes. The problem, alternatives and recommendation are all there. |
| Skipped releases | Yes |
| Participation and transcript review of short exchanges | Yes |
| Mistakes during the work | Mostly. The stray staging attempt and the unfinished mutation checks are disclosed. The failed gate run is not. |
| The root design question | No |
| Readiness for integration | No |

## Challenges the work withstood

- **Attribution to the owner.** I listed the statements about the owner added
  since a46f8d371 and compared about fifteen of the more consequential ones with
  the discussion or the earlier record. I found no invented position. For
  example, the owner did call anchored paths “excessive ceremony” (L47506)
  before returning to them at Q721. The weakness I found is an older statement
  standing without its later qualification, as in finding 4.
- **Older statements.** The remarks on symbolic links, the generic anchor and
  compaction are absent from the extract but present in the earlier record.
- **Authority.** The requirement to mark deliberate gaps is a new essential
  responsibility. It was part of the assignment settled before the owner left.
- **Setup as a method.** The new gap rests on Q1036 and Q1037, both accepted.
- **Recovered reasoning.** The case for anchored paths, the comparison with
  frozen decision records and the test for committing derived files now have
  maintained homes. The advice to keep agreed designs in plans is gone.
- **Mutation recipes.** The handbook follows Q1366 to Q1369. It asks what the
  next maintainer needs and avoids a general rule against precedent.

## Remaining gaps

- I did not judge the technical accuracy of the Model, Check and Query records
  beyond the points above. The other audits cover much of it.
- I sampled the attributions. A subtle overstatement could remain.
- Searches for missing lessons used likely wording. A differently phrased
  account could exist.
- The claim that migrated text drew on every important old reason was not
  tested subject by subject.

## What I would do before the owner returns

1. Respond to the Methodology and Query audits, starting with partitions that
   omit damaged entries. Run the gates on the resulting commit.
2. Decide from the actual exchange whether ordinary citations and `id` fall
   under the verdict, then align the principle, the gap and the report.
3. Rewrite the opening of the report around decisions and status, including the
   answer to the root question.
4. Restore the later agreements in finding 4, then correct the custom register
   subject and the two plan links.
