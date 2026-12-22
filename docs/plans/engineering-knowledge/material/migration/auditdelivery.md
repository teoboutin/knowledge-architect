# Review of parent Knowledge, Methodology and delivered instructions

## Scope and verdict

I compared a46f8d371 with d961b9ec2. Line numbers refer to d961b9ec2.
I also checked whether each finding survives at 9a641292c, the latest
commit when I read it. I did not judge the uncommitted edits present in
the checkout.

The reorganisation is sound in the main. A contributor can now find why
the record lives in Git, why plain text does not repair a reference and
what a collection of reports can establish. The new accounts usually state
the limits of their evidence.

The recurring weakness lies one step away from the edits. Several
explanations were rewritten and their citations redirected, but passages
that depended on the old content still draw the old conclusion. Every
citation resolves, so the checker cannot show this. Findings 1 to 3 are
instances. I would repair findings 1 to 5 before integration.

| # | Finding | Status | At 9a641292c |
| --- | --- | --- | --- |
| 1 | Two slot subjects rest on evidence the rewritten subject no longer identifies | Demonstrated | Present |
| 2 | `id` still documents the withdrawn reason for leaving `show` ungated | Demonstrated | Present |
| 3 | The model boundary lost its changelog rule while dependents still cite it | Demonstrated | Partly repaired |
| 4 | The local guide gives two opposite directions about measurements | Demonstrated | Present |
| 5 | Three issues lost the warning that their excerpts are paraphrased | Demonstrated | Present |
| 6 | The new advice for handbook conflicts gives no way to perform its check | Credible risk | Present |
| 7 | An open issue argues with wording and a procedure that have gone | Demonstrated | Present |
| 8 | Small presentation defects | Demonstrated | Present |

## Findings

### 1. The slot account dropped the evidence two other subjects use

**The question I tried.** May I shorten the 24-hour threshold for reporting
an old lease, or drop the printed job count?

`crates/worktree-pool/docs/design/general/leases.md:81` justifies 24 hours
by the passes that “the issue named in” `design@worktree-pool@slot-persistence`
described. The rewritten subject names no issue. The base version gave the
issue's filename, the commit that deleted it, the number of sessions and
their dates. A reader can no longer check the premise from there.

`crates/worktree-pool/docs/design/general/taking-a-slot.md:215-216` was edited
in this range. It attributes eleven cold builds to the “review investigation
described in” the same subject. That subject
(`the-pool-on-disk.md:20-22`) reports figures for disk use alone and identifies no
investigation. The pointer leads nowhere useful.

The rewrite also misses its own best evidence. The deleted issue can be read
with this command.

```sh
git show 7f12ce8eb^:docs/open-issues/the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md
```

| What the issue records | What the new subject says |
| --- | --- |
| Eleven reviewers on 2026-11-07 used 0.7 to 2.3 GB each on a shared tmpfs that reached its quota. Three met build failures. | “0.7 to 2.3 GB of build output per reviewer”, with neither the tmpfs nor the failures |
| A different session on 2026-11-25 left 32 GB. | Presented as part of one investigation |
| Eleven default builds on 2026-11-16 ran the machine out of memory and forced a restart. Other work was running too. | Absent here. The build count subject has the event without its date. |

The first row is a direct observation of the third cost in the new table,
storage on a RAM-backed filesystem. Without it that row reads as a
theoretical precaution. `crates/mutate/docs/open-issues/an-environment-failure-reads-as-caught.md`
records a further consequence. A mutation read as caught because the
disk was full.

**What withstood the challenge.** Separating recompilation, peak memory and
storage is a real improvement. The caution that a CPU-based job count cannot
guarantee enough memory is right. The account of release matches the
contract it cites.

**A possible repair.** Name the source and the separate dates in
`slot-persistence`, include the tmpfs failure, and correct both dependents.

**Gap.** The statement that the owner gave memory pressure as a reason for
keeping slots is repeated in the migration report. I found no earlier
committed source. I treat it as an attributed report.

### 2. `id` documents an argument the project has withdrawn

**The question I tried.** I am adding a lookup. Does it need the validity gate?

`crates/knowledge/query/src/id.rs:13-17` says that “`show` needs no such
gate, since what it prints exists whatever else the model misses”. This
range changed the citation in that very sentence group and left the claim.

The cited subject now says the opposite under “A read can also mislead”
(`crates/knowledge/check/docs/design/run-phases.md:62-68`). The base version
of the subject already called the argument an oversight. The principle
`principle@validate-before-exploration` requires every exploration to
start from one verdict.

Someone starting from the code would copy the exemption into a new command.
The comment should say that `show` does not yet meet the requirement and
point to `issue@knowledge@validate-record-for-exploration`.

`crates/knowledge/query/docs/design/general/what-the-commands-answer.md:5`
has a related problem. It says a tool needs “at most phases 1 to 3” and
cites `design@knowledge-architect@model-crate`. That subject now explains
that the first three phases cannot establish whether premises resolve.

### 3. The model boundary no longer explains the changelog exception

**The question I tried.** Why does a malformed changelog line not stop `id`?

The base version of `design@knowledge-architect@model-crate` answered this.
Model records what it cannot read, raises no finding about it, and leaves
the judgement to the last phase. Raising it earlier would let one misspelt
category stop a lookup that never uses changelogs. The rewrite
(`docs/design/components.md:27-58`) removed the passage.

These places still cite the subject for that rule.

- `crates/knowledge/check/docs/design/changelogs.md:10`
- `crates/knowledge/model/docs/design/changelogs.md:38`
- `crates/knowledge/model/src/changelogs/mod.rs:8`

The module comment still states most of the reasoning, so the knowledge
survives in code. The designs lead to a subject that is silent. Later work
rewrote both changelog designs and removed the first two citations. The
module comment still points to the wrong subject at 9a641292c.

This exception matters to the planned common verdict. An implementer who
gathers every reading failure into it could make a changelog typo refuse all
exploration. I suggest stating the exception beside
`design@knowledge@validity-for-exploration` or in the issue that tracks the work.

### 4. The guide both keeps and forbids past measurements

**The question I tried.** Where do I put the 0.7 to 2.3 GB observation?

| Passage in `.knowledge-architect/guide.md` | Answer |
| --- | --- |
| Lines 27-28, added here | Preserve an earlier measurement with its circumstances when it explains a choice. |
| Lines 52-56, unchanged | A figure “does not carry the magnitude, which goes in the commit”. |

The older rule excepts thresholds, zeros and counts over a frozen corpus.
A build size or a duration fits none of them. One contributor would keep the
value and another would move it to a commit message. Both would believe
they had followed the guide.

The range also removed the table row saying “A measurement can remain useful
for comparison”, which was the nearest reconciling cue. The new designs keep
many dated magnitudes, so they already follow the newer rule.

Replacing the prohibition on history was justified, and the owner had asked
to reassess it (`docs/plans/engineering-knowledge/first-contact.md:231-240`).
The same plan calls the number rule “both too broad and too narrow”. Until
that is settled, the guide could limit the older rule to inventories that
a reader can query again.

The next sentence of the guide sends issue authors to “the cold-reader
standard in issues guidance”. I found no such standard in the handbook. That
pointer predates this range and was already reported by the root investigation.

### 5. Three historical issues now look more exact than they are

These issues each lost the same two sentences. One said that references in
excerpts are paraphrased. The other said where to find the exact wording.

- `crates/knowledge/methodology/docs/open-issues/verify-before-relying-lapses-recur-beyond-the-claim-check.md`
- `crates/knowledge/methodology/docs/open-issues/where-knowledge-goes-slips-recur-in-commit-messages-and-heads.md`
- `crates/orchestration/docs/open-issues/review-briefs-recur-against-the-review-invariants.md`

The excerpts remain, some in quotation marks. A reader would now take them
as exact, or would have no route to the original. This conflicts with what
`design@methodology@plain-text-exceptions` teaches in the same range about
altered quotations.

All three also say “The counts explain why people looked into this question”.
The second issue no longer gives its counts of 30 and 14 lines, and the third
no longer says there were four reports. The reader must infer them from the lists.

Restore one short provenance sentence in each. The rest of the reassessment
is good. It retires a conclusion that rested on a reversed counting rule and
leaves a question someone can investigate.

### 6. The check requested before regeneration has no method

**The question I tried.** My hand rebase stopped on a conflict in AGENTS.md.
What do I run?

`.knowledge-architect/guide.md:268-274` asks me to check that the generator
and sources reproduce the intended edition before running
`cargo klarch generate`. It names no way to find out. The read-only
`cargo klarch check` compares the file with current output, so a file with
conflict markers differs whatever the answer is. A careful reader may stop.
Another will run the command and treat the requirement as ceremony.

The base direction was easy to follow but claimed that nothing could be lost.
The assembly trials showed why that was too strong, since publication can
delete an untracked page from the handbook. The caution is therefore worth
keeping in a form someone can carry out. For example, resolve the sources,
look for untracked handbook files, generate, then compare the result with
both sides of the conflict before staging.

I did not reproduce a rebase. This is a reading of the instructions and the
documented command behaviour.

### 7. An open issue still argues with the previous text

`crates/knowledge/check/docs/open-issues/a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated.md`
had its citations redirected.

- Line 6 attributes to the guide a direct regeneration with `cargo klarch index`.
  The guide now gives the qualified procedure discussed in finding 6.
- Line 47 quotes “lists rows nobody asked for” as the argument of
  `design@check@a-writer-refuses-over-an-incomplete-model`. The phrase now
  survives only in a code comment. The rewritten subject argues from lasting
  omissions instead.

The missing argument is worth a sentence in the subject. An incomplete model
can add false rows as well as omit true ones, for example when an identity
is defined twice. The phase subject explains false findings but the writer
subject mentions only omission.

### 8. Presentation

- `crates/knowledge/docs/design/project-knowledge/connections.md:293-294` lacks
  a blank line before a heading.
- `crates/knowledge/docs/open-issues/validate-record-for-exploration.md:56`
  starts with a stray space, and the sentence follows a discussion of test
  cases to which it does not belong.

## Contributor questions that worked

| Question | Result |
| --- | --- |
| Can I record an agreed design before it is built? | Yes. The parent record, the participation subjects and the recording method agree. The former advice to wait in a plan is gone from the Methodology subjects I read. |
| Must a second session verify every returned conclusion? | No. `design@methodology@weighing-investigation-results` explains the old rule, why it was dropped and how to choose a check. |
| Does a repeated mistake mean an instruction should move? | `design@knowledge@interpreting-reports` gives the reasons for doubt, including unequal opportunities and duplicate reports. |
| Can a design declare reliance on a custom subject? | The new gap in `kinds-of-account.md` says what is missing and what to do meanwhile. It agrees with the trial recorded in `issue@knowledge@custom-subject-registers`. |
| May an agent publish because its shell permits it? | No. The permission subject separates the operator's access from the owner's reservation. I found no widened authority. |

### Delivered handbook changes

I compared the published pages with their sources. The three changes match.

- **Implementation** asks what a maintainer needs from a mutation recipe. It
  stays advisory and permits a recipe someone will repeat. The smoke study
  supports the example without claiming a cause.
- **Author** asks whether old examples still teach a retired procedure. It
  gives an occasion and a question. It adds no duty.
- **Recording** now says to remove the mark and keep reasoning or declarations
  that still apply. This repairs a real hazard. An earlier review showed that
  deleting the section could silently delete declared reliances.

No worker role changed in this range. The Methodology changelog already carries
a general entry for the handbook refactor in its next release.

### Relocations

I searched for the old anchors of the six moved or retired root subjects and
for the old paths. The remaining uses are in historical plan material. All
guide, principle and assumption routes to the split areas point to the new
location. The generated copy of the validity principle matches its source.
The two declared reliances added in Methodology appear in the assumptions.

### Historical claims checked

I compared these claims with commits, tagged sources or grounding. They hold.

- The figures on goal length, goal review, standing warnings, the entry test
  and the first intake
- The share of issue text outside the main account at 295007e2e and the count
  of rejected alternatives at 467cce38c
- The two split entries at ef3fede7b
- The worker incidents, including the removed checkouts and the repeated classification
- The old goal text at cb8d5a22
- The shortened preview and the mistaken advice about repair by hand from the
  smoke study

Every commit cited for these claims is on the main branch, so the project's
rule against citing a branch's own commits is respected.

Removing the claim that three branches had recorded unbuilt behaviour was
also right. An earlier review found that the cases followed the rule they were
said to have caused, and that two came from another project.

## A lead on transcript memory

`issue@transcript@memory-during-transcript-discovery` asks whether listing
retains whole conversations. The source gives a partial answer for one reader.
In `crates/transcript/src/reader/claude.rs:100-123` each selected file is read
whole and every line is parsed into a retained JSON value. In
`crates/transcript/src/reader/corpus.rs:97-111` the files of a project are
collected before sessions are derived. Memory can therefore grow with the
total size of the selected conversations.

This is a hypothesis about the reported failure. I took no measurement, did
not trace the listing command to the end and did not examine the other
harness's path in detail. The issue is right to leave the cause open.

## Limits

- I ran no build, test, gate or checker, and changed no tracked file or Git state.
- Statements about current behaviour come from source and documentation.
- Owner statements that rest on private discussion are taken as attributed.
- I read the parent Knowledge areas and the changes in Methodology, the guide,
  worktree reuse and the root. I followed Check, Model and Query only where
  these led. Their large rewrites need their own review.
- I read the migration reports after forming my first questions. They helped
  me locate sources, so I am not an independent witness to their conclusions.
- One successful reading shows that a route exists. It cannot show how often
  contributors will find it.
