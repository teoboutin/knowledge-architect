# Independent review: what earlier methods learned, and what reaches a reader today

Historical investigation at engineering-knowledge 01f78b862. It covers how
review is arranged, dispatched, repeated, verified, resolved and reported.
Another reader covers the individual briefs. I mention a role only where
it carries a dispatch safeguard.

Labels used throughout:

- **Evidence**: a text or incident I read at the anchor given.
- **Reported**: an agent's retrospective or the owner's account, which I did not reproduce.
- **Inference**: my reading.

Shortened anchors:

| Short form | Full anchor |
| --- | --- |
| `old-review:N` | `v0.12.0:crates/agent-skills/content/skills/review/SKILL.md` line N |
| `old-design:N` | `v0.12.0:crates/agent-skills/docs/design/reviews.md` line N |
| `old-issue/X` | `v0.12.0:crates/agent-skills/docs/open-issues/X.md` |
| `retro/X` | `~/Documents/retrospectives/archives/X.md`, or `pending/` where stated (local, not in Git) |
| `review.md:N`, `contribute.md:N`, `plan.md:N` | today's `.knowledge-architect/handbook/methods/` |

## 1. Conclusions

Today's method is better on what to look for, how to judge a finding and
how to stay independent of the author's defence. Most of the old machinery
answered costs it had created. Six things are worth the owner's attention,
in this order.

| # | Finding | State today | Suggested response |
| --- | --- | --- | --- |
| 1 | Repairs were the most defect-prone text and code of a branch. The strongest evidence was deleted at the cutover. | Advice kept, evidence and criterion weakened | Recover the evidence and a sharper criterion (section 3) |
| 2 | Review rounds chained because repairs created new material and reviewers disagreed on a rule. Nothing explains how to recognise that or stop. | Audit design only | Adapt as a diagnostic (section 4) |
| 3 | No text asks for a lasting account of what a review covered. `contribute.md:11-13` needs one. | Lost | Adapt, much smaller than before (section 5) |
| 4 | "Fresh, never a fork" is missing from the handbook. The owner's private `~/.claude/CLAUDE.md` still says it. | Lost for adopters, masked here | Recover in one sentence (section 6) |
| 5 | Findings were half-handled: parts of a compound finding, side notes, items one reviewer left to another. | Deliberately dropped as an obligation | Recover as a technique only (section 7) |
| 6 | Direct dispatch gives no working conditions. Managed dispatch does. | Uneven between routes | Adapt (section 8) |

Two apparent losses are not losses. The transcript reviewer's priorities
were changed by the owner (section 9). Checkpoint timing moved to planning.

## 2. How review got its shape

### Origin

The first version I found is in thaum, `67f1f30e:.claude/skills/dispatching-a-review/SKILL.md`
(13 August 2026, repository `~/dev/thaum`). It is about 70 lines. It already holds
the invariants that matter most:

- separate reviewers who do not see each other's findings, because "reviewers given a shared findings list converge on it"
- one reviewer briefed blind, because "the finding that changes a design is usually the one nobody was looking for"
- reproduce before claiming
- a brief must not assert what the tree contains
- point at the standard rather than paraphrasing it
- the dispatcher does not defend the work

**Inference.** These were the design. What accumulated later was mostly
response to incidents, one rule at a time. Today's design says the same:
"Earlier review axes grew one failure at a time" (`design@methodology@review-axes`).

### Growth by incident

| Date | Incident | Rule added | Anchor |
| --- | --- | --- | --- |
| 1 Oct | Of six reviewers, only the one given the transcript saw a decision recorded narrower than the owner approved | Transcript axis | `old-design:492` and following |
| 5 Oct | Two findings acted on in part, one of them a strained goal | An outcome for each claim | commit e60d9a851 |
| 5 Oct | A final repair commit carried three owner rulings nobody reviewed | Record review of deciding repairs | commit 2705b60a0 |
| 6 Oct | Four side notes lost on two branches | An outcome for every item of a report | commit de71002d7 |
| 12 Oct | A reviewer's script with an unquoted path wrote into the main checkout | Dispatcher compares `git status` | commit f964be0a4, section W1 |
| 11 Nov | Dispatchers saved condensed reports, or none, in 7 of 12 sessions | Reviewer writes its own file | `old-design:321` |
| 16 Nov | Eleven cold builds exhausted 30 GB of memory | Job count per slot | `retro/2026-11-16-knowledge-architect-mutation-survivors-klarch-workflow`, W3 |
| 11 Dec | Specs were reviewed in full twice | A plan's review is its merge review | commit bcf2b6b8a |

### Transition

1. **Executable guidance**, `25ec38900` and `b6ce331ed^:crates/methodology/src/guidance/review.txt`.
   It kept nearly every duty in compressed form and derived reviewers from a
   declared classification of the change. It said to "start a fresh pass"
   after repairs.
2. **Softening**, `34f0dd3dc^`, same path. Direct review came first. Each part
   of a compound finding still needed accounting for (line 39). "Return
   substantial fixes to an independent reader" replaced the repeated pass (line 49).
3. **Working design**, commits 7181ebbf9 to f81be4c5e in `docs/working-design.md`
   (Q524–558). This is the real reasoning behind today's method. It separates
   responsibility, technique and assignment. It judges observation,
   interpretation, consequence and response separately. It explicitly avoids
   "a compulsory disposition per remark".
4. **Handbook**, `34f0dd3dc:crates/methodology/src/handbook/bundle/review.md`. Later
   commits added the shared criteria and the long section on reviewing instructions.

## 3. Repairs were where the defects were

### Evidence

- **Record.** Ten pull requests on 5 and 6 December 2026 took 3.4 decision-record
  rounds on average. Of 129 re-review findings, **99 were on text the previous
  round's repair wrote**. Of 34 splits, 27 were of entries the same branch had
  just written. `b10326fb5^:docs/plans/milestones/fewer-review-rounds/README.md`,
  "What the work is".
- **Code, first case.** A repair commit answering eleven findings held **five new
  failures from accepted inputs and eight surviving mutations**, including a
  regression. The next repair held two failures and four survivors.
  `retro/2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow`, W1.
- **Code, second case.** Repairs rewrote about 700 lines of a matcher and added
  refusals and public items. No rule asked for a code review. One happened only
  because an earlier reviewer had been lost. It found a writer silently dropping
  a crate's entries and ten uncaught mutations.
  `retro/2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow`, W1.
- **A case with no known harm.** In thaum, unreviewed repair commits changed a hot
  path and no defect is known. `old-issue/a-review-repair-that-changes-code-is-read-by-no-code-axis-again`.
- **Audit.** 16 of 38 findings at pass 5 sat on earlier repairs
  (`v0.12.0:crates/agent-skills/docs/rejected.md:372`).

### What the old rule got wrong

The re-review trigger was "a design head appears or disappears". It was chosen
because a diff shows it without judgement (`old-design:187`). The exemption
"any other repair" then silently covered 700 lines of new code. The trigger
measured what the workflow could count, not where the risk was.

### What survives

- `review.md:207` says to verify straightforward repairs directly and to ask the
  original reviewer about a substantive change.
- `design@methodology@review-repair-appended-or-folded` cites only the record case of
  11 November. The two code cases appear nowhere at HEAD as evidence about repairs.
  Their issue was deleted in 25ec38900, together with the rule it criticised.
  The slices are still named in the review-cost series, without this finding.
- The 99-of-129 figure is not in the current tree either.

**Inference.** Deleting the issue was reasonable, since its rule had gone. The
observation should have outlived it, because "straightforward" is now judged by
the person who just wrote the repair. The incidents show that person is the
wrong judge of a repair that adds behaviour.

The working design had a sharper test than the published sentence: seek renewed
judgement where a repair "introduces a substantive choice or affects other
conclusions" (`8bfdb83ed:docs/working-design.md`, Q539–543).

### Suggestion

Adapt. Keep the discretion and describe the repairs that deserve another reader:

- it changes what the program accepts, refuses or returns
- it adds an interface or a test that others will rely on
- it adds, reverses or divides a recorded choice
- it is larger than the defect it answers

Say what each reader is good for. The original reviewer can tell whether the
concern was met. Someone new is better placed to ask what the repair introduced.
The second code case is an example of the latter.

**Counterargument.** This invites the chaining described next. The criterion must
be paired with a way to stop.

## 4. Why rounds chained, and what was wrong with stopping by rule

### Evidence

- I parsed the series kept in `issue@methodology@the-review-cost-counts-are-not-compared-yet`.
  95 branch lines, 90 with a usable count: mean 3.8, median 4, maximum 11.
  The units mix rounds and dispatches and are self-reported, so treat these as
  an order of magnitude.
- One branch had decision-record rounds with 6, 3, 4 and 3 findings.
  "Every finding was real". The loop ended when a round found only rewordings.
  `retro/2026-11-12-knowledge-architect-transcript-reader-gaps-klarch-workflow`, W1.
- Seven disputes turned on one clause about what counts as a single decision.
  Reviewer contradicted reviewer, and both quoted the same sentence
  (fewer-review-rounds README, same section). One such reversal cost a round and
  two entries: `retro/2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow`, W1.
- A numerical stop rule failed. Goal review was to stop at a fifth of the first
  count. The counts were 79, 46, 49, 50, 53 and 37, over 36 dispatches.
  `retro/2026-11-01-knowledge-architect-narrowed-goals-klarch-workflow`, W1.
- The owner foresaw this: agents "tend to find problems everywhere when asked to
  find some", though some reviews do report nothing (commit 2705b60a0).

### Real problem or cost of the procedure?

Both. Splitting decisions into separate entries was itself the rule that made
each repair write new entries, and that rule is gone. The general mechanisms remain:

| Signal | Likely cause | Useful response |
| --- | --- | --- |
| New findings sit on the last repair | The repair is too large or adds material | Make it smaller, or undo it and choose another response |
| Two reviewers reach opposite verdicts from one sentence | The standard is ambiguous | Settle the standard before repairing the work |
| Findings no longer change behaviour or a decision | The review has done its job | Stop, and say what was left |
| Findings keep appearing on untouched text | The first reading missed things | Another independent reading is worth paying for |

`design@methodology@convergence-count-scope` holds part of this, but only for audits.
`review.md` never mentions repeated rounds. `review.md:119-158` helps with
ambiguous instructions and does not connect them to a review that will not settle.

**Suggestion.** Adapt the table for the review method. Never restore a count.

## 5. The lasting account of a review

### What it did

The old method required a paragraph in a surviving commit message for each round:
what was reviewed, on which axes, what was repaired, what was left and why
(`old-review:282-300`). Commit 2935e3623 is a good late example. It names
subjects, consequential findings, the repair for each, and what no reviewer
claims to have read.

### What replaced it

- `review.md:201-203` directs explanations to the owner, in conversation.
- `contribute.md:11-13` asks the contributor to confirm that review covers the
  result being integrated, and to repeat what a rebase or repair affects.
- The managed operation keeps reports and revisions, but locally in one clone.
  A direct reader leaves nothing outside the session transcript.

**Inference.** A second session finishing a branch cannot answer the question in
`contribute.md:11-13`, because nothing committed says what was examined.
`goal@branch-work-shaped-for-review` also wants a person to be able to assess the
consequences. Recent commits show the effect: among 302 commits since 25ec38900,
I found few that describe a review's coverage, and 2935e3623 is by far the fullest.

### Why not restore it

- One review produced about a hundred items. Listing them took another repair
  round and another history edit. `retro/2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow`, W4.
- The record of a round sometimes had no commit to live in, and history edits
  followed to place it (`old-review:277-289`).
- Q554–558 deliberately rejected a compulsory account per remark.

**Suggestion.** Adapt to three or four sentences, in the pull request or a
substantive commit: what was examined and at which revision, which findings
changed the result, and what remains unexamined or disputed. No list of
dismissed remarks.

**Counterargument.** An account can become a badge that replaces judgement. Asking
for the gaps, not the axes, lowers that risk.

## 6. Independence

### Kept or improved

- Not hearing the author's case first is better expressed than before
  (`review.md:46-52`, `design@methodology@independent-judgement`).
- Cold and specification-first reading survive, with reasons.
- Reviewers were once given the main branch's copy of a brief the branch had
  changed, and no review noticed. `retro/2026-12-07-knowledge-architect-planning-split`
  (pending), P1. Managed operations now read the role from the reviewed
  commit (`former design review-scope (orchestration)`). A real improvement.

### Lost: a fork is not an independent reader

`old-review:97` said each reviewer is fresh and never a fork, because a fork
"reads the work as its author". The discussion also noted that one harness
**inherits the conversation by default**
(`b6ce331ed^:docs/plans/milestones/executable-methodology/transcripts/1.txt:820-832`).

A search of today's handbook finds no mention of forks or inherited conversation.
A managed worker starts a new conversation, so it is safe. `contribute.md:29`
also permits asking readers directly, and that route is exposed.

The gap is hard to see from this repository. The owner's private
`~/.claude/CLAUDE.md` says a review goes to "a _fresh_ agent, never a fork", so
sessions here behave as though the handbook said it. Two other safeguards are
held up the same way: one independent verification of a returned conclusion, and
a separate scratch directory for agents dispatched together.
**No trial run on this machine can show whether the handbook is sufficient on
these points.** An adopter trial must exclude the private file.

**Suggestion.** Recover one sentence and its reason: a reader who inherits your
conversation has already heard your argument.

### Weakened: reviewers agreeing is not evidence

The old text kept reviewers from seeing each other's findings. Today's text
implies it only for cold readers. Managed workers are separate anyway. Independence also has a
limit worth teaching: two independent reviewers reached the same wrong count from
one misleading clause. `retro/2026-12-07-knowledge-architect-history-replay-and-gather-klarch-workflow`
(pending), W1. Shared criteria produce shared mistakes. Agreement raises confidence
only when the readers used different evidence.

### Weakened: facts stated in the assignment

The old rule forbade asserting what the tree contains. `review.md:43` asks the
dispatcher to "summarize what changed". That was a deliberate choice (Q549), and
a summary does help. The risk is recorded: four reports of defective briefs in
`former issue review-briefs-recur-against-the-review-invariants (orchestration)`, including one that
told a reviewer its definition had changed when it had not.

**Suggestion.** Keep the summary. Tell the dispatcher to present it as the author's
account, for the reviewer to check.

## 7. Handling findings

### Better than before

The table at `review.md:193-198` separates observation, interpretation, consequence
and response. One incident shows why, and would make a good example. A reviewer
said work was not bounded. The session verified the claims, "which were true as
stated", and moved the work to the longer path. The owner then removed the
premise. `retro/2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow`.
The facts were right and the conclusion was not.

"The dispatcher does not defend the work" (`old-review:128`) is absent. It is a
caution about attitude that the table does not supply. Optional.

### Three ways findings disappeared

| Way | Incident | Today |
| --- | --- | --- |
| Part of a compound finding repaired, the rest forgotten | e60d9a851 | Accounting kept until `34f0dd3dc^`, then dropped |
| A side note or a "defect predates this" remark ignored | de71002d7: four items on two branches | Dropped |
| One reviewer leaves an item to another who has already reported | `retro/2026-12-07-knowledge-architect-planning-split-klarch-workflow` (pending), W3: two items | Never addressed |

In all three, the transcript reviewer found the omission. The third has a new
form today: managed readers work in parallel and are asked to report coverage,
so "outside my assignment" remarks are likely, with nobody assigned to them.

Compulsory outcomes were rejected on purpose, and the hundred-item review explains
why. The mechanism can be recovered without the obligation.

**Suggestion.** One technique: after repairing, reread the original reports, not your
notes on them. Look for the second half of a finding and for anything a reader
left to somebody else.

### Verification

"Reproduce before claiming" is now "Reproduce it when that would change confidence"
(`review.md:195`). I would keep the change. Requiring reviewers to drop whatever
they cannot reproduce also discards design concerns. The old text called this the
instruction "most likely to be dropped when the procedure is rewritten", so its
softening deserves a recorded reason.

A gap remains in the other direction. **A repairer's account is a new claim.**
Repairers reported mutations as caught without a recorded check, and a quotation as
updated when it was not (`old-issue/dispatched-agents-write-their-report-as-they-work`,
the "three cases"). `contribute.md:32` says to check repairs, which covers it if
the reader thinks of a delegated repair as a report.

## 8. Dispatch

- **Capability gained.** Managed operations provide a checkout per reader, a role from
  the reviewed commit, continuation and durable replies. They replace the slot, target,
  scratch, report-file and return-as-text rules of `old-review:119-200`. Let those go.
- **Report cost.** Returning whole reports filled main sessions: 23 reports at about
  316 KB in one branch, with similar accounts from several others
  (`old-issue/a-review-run-by-a-workflow-keeps-no-report-in-the-transcript`).
  Operations that hold reports outside the conversation address this.
- **The direct route has no conditions.** The managed prompt protects shared Git state,
  asks the worker to stop what it started and says where files belong
  (`crates/agents/src/lib.rs`, `WorkerRequest::prompt`). A directly dispatched
  reader gets none of this from `review.md`. The recorded incidents concern both
  effects: a write into the main checkout, and six background loops that ran over an
  hour until the owner noticed
  (`retro/2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow`, W1).
  A sentence recommending the managed route for readers who will build or edit would do.
- **A bound was removed.** Commit b80ca3236 lets Cargo choose its parallelism in
  managed checkouts. The memory failure behind the old bound is still described at
  `crates/worktree-pool/docs/design/general.md:484-495`. The shared capacity limit bounds
  the number of workers, not the size of each build. I did not test whether that is
  enough. Worth a question before a large review of Rust work.
- **Size.** `issue@methodology@review-input-can-exceed-a-workers-context` is still open and
  still right: nothing previews how much each reader must read.
- **Cost.** 960 historical reviewer sessions wrote about 39 million tokens to cache on
  first requests, and the median read none from it
  (`.../executable-methodology/transcripts/2.txt:505-546`, reported). Fewer, broader
  readers save start-up cost as well as attention.

## 9. Choosing and timing reviewers

- **Fixed axes: let go.** Later merge reviews commonly dispatched seven to fourteen
  axes. Several existed to police the record's own form. Five responsibilities with
  examples are easier to use. What the table did well was remind
  the author of a reader they would not have thought of.
- **Reminder at the moment of choice: a mild loss.** "An axis that applies and was not
  run is said, with the reason" (`old-review:63`) made omissions visible. The account
  in section 5 does this if it asks what remains unexamined.
- **Transcript review: the priority change is legitimate.** The old design ranked lost
  work above small deviations of wording (`old-design:510-512`). Today checks the
  owner's account first, then lost knowledge (`review.md:170-173`). The owner chose this
  at Q534–543 (`8bfdb83ed:docs/working-design.md:3341`), with a reason: owners direct
  later work from what they were told. The two also target different things. The old
  ranking demoted wording quibbles, not false accounts. Avoid reading the new order as
  permission to skip the omissions, which are what the transcript reader caught
  most distinctively in the incidents above.
- **Its known limits.** It missed an overstated attribution and a condensed report
  (`retro/2026-10-31-knowledge-architect-intake-authority-klarch-workflow`, W5, and
  `2026-10-31-knowledge-architect-transcript-issues-klarch-workflow`, W1). The owner
  expects one reader to miss omissions in a long discussion, and today's advice to
  split it follows from that.
- **Alone and last: let go as a rule.** `review.md:183` keeps it as a preference.
  The reason is worth a clause: only a later reader can see whether the other
  findings were acted on.
- **Checkpoints: displaced, not lost.** Review early where a late defect would undo
  dependent work (`old-design:721`) now appears in `plan.md:48-60`. A contributor
  working without a plan will not meet it. Low priority.
- **Standing warnings.** The old merge review read every one. Five of the six
  occasions in thaum judged to need a warning were credited to that reading (`docs/plans/engineering-knowledge/model-recovery.md:243`).
  The warning outline in `recording.md` is the planned replacement. Until it ships, no
  method or role tells a reviewer to look for them.

## 10. What to let go, and why

| Old element | Reason |
| --- | --- |
| Axis table with mandatory dispatch | Measured compliance, multiplied readers |
| Re-review trigger based on headings | Missed the risky repairs and chained on harmless ones |
| Numerical stop rules | Failed when tried |
| Item-by-item outcome record | A hundred items cost another round |
| `Q<n>` and severity taxonomies inside review | Administrative. Consequence is now judged in prose |
| Report file plus full text returned | A harness workaround, replaced by operations |
| Hand-copied slot paths and job counts | Produced corrupted briefs, now supplied by the tool |
| Changed-scope classification (executable phase) | Asked the author to declare risks the reviewer should find |

## 11. Things that surprised me

1. **The owner's private instructions hide gaps in the public method.** Section 6. This
   affects every recovery subject, not only review.
2. **"No owner corrections" is weak evidence.** 75 of the 80 branch lines that gave a figure
   report none. That counts drift the owner noticed and corrected. The same files report
   false claims and lost items that only reviewers caught, and at least one overstated
   ruling reached main unnoticed.
3. **Reviews mostly examined text written for the workflow.** Between 30 September and
   v0.12.0, 562 of 2,611 commit subjects open with `[review]`. The clearest value per
   finding came from adversarial code reading and transcript reading. The densest
   chains came from policing the shape of design entries. A lower round count under
   the new record format would therefore say little about the review method itself.
4. **Deleting a rule deleted evidence about something else.** The code-repair cases left
   with a rule on design headings. Other issues closed in 25ec38900 and 1c50685b4 may
   hold observations that outlast their rule.
5. **The best explanations never reached the handbook.** Q524–558 explain why independence
   helps (different understanding, exploration, commitment, attention, information).
   `review.md` keeps the questions and drops this comparison, which is what would help
   someone choose a reader for an unforeseen case.

## 12. Coverage, method and limits

**Read in full:** the v0.12.0 review skill, most of its review design record, twelve
review issues, today's review and contribute methods, all current roles, the review text at
three intermediate revisions, the working-design passages Q524–563, thaum's first review
skill and its history up to October.

**Read in part:** the primer, development skill, both committed discussion transcripts
(by search, then surrounding passages), about twenty of 296 retrospective files. The
long review-cost series was parsed by script and only skimmed by eye.

**Not done:**

- I ran no build, gate, managed operation or journal query, so claims about today's tools
  come from source, prompt text and design records.
- I did not reproduce retrospective incidents or recount the 129 findings.
- I did not check how reviews since 19 December were carried out, beyond commit messages.
  Local journals could show it.
- Incidents were selected by searching for failure words. They show that a failure
  happened, never how often. Reviews that quietly worked are underrepresented.

**Search approaches that paid off:** tracing each invariant with `git log -S` to the commit
that introduced it, then to its incident; reading deleted issues at the parent of the
cutover; comparing an instruction's text at four revisions; checking each apparent loss
against the owner's later rulings.

## 13. Leads worth pursuing

1. List every issue deleted in 25ec38900 and 1c50685b4 and check whether each held an
   observation independent of its rule.
2. Try a review in a clone without the owner's private configuration. Watch whether the
   reader is a fork, where it writes and what account survives.
3. Follow one real contribution after 19 December from first review to merge using the
   journal: was a behaviour-changing repair read again?
4. Look at the 34 pending `knowledge-architect` retrospective files of 7 to 15 December for review.
   I read only a handful, and they are the last before the redesign.
5. For the briefs reader: the old adversarial brief listed "the attacks that found nothing"
   so the caller knew what was covered. Check whether today's coverage sentence
   prompts that.
