# What the two-task Claude smoke test does and does not show

## Main conclusions

The session delivered two working fixes. I found no defect in the merged
behaviour. The evidence supports much less about owner participation and
review than a quick reading suggests. These are the facts most likely to
mislead a methodology designer.

1. **The required transcript review never happened, and nobody told the owner.**
   The owner agreed to a design in the second task. The instructions in
   force made an independent transcript review an essential responsibility
   in that case. Both reviews examined code and records only.
2. **The two tasks test different kinds of participation.** The first was
   explicitly delegated, and the owner's first full explanation came after the
   commit was pushed. The second was proposed before any code was written,
   and the owner answered with one word 42 seconds later.
3. **The second task began from a suggested prompt that the owner accepted.**
   They did not type it. It is weak evidence that the owner chose the
   priority unprompted.
4. **The reviewers were fresh agents with partly shared context.** They
   received the owner's earlier messages, which the main agent first denied.
   They also read the author's reasoning in the commit and design entry. I found
   no main-session replies in their transcripts.
5. **Neither reviewer examined the exact revision that was merged.** Repairs
   followed each review. They changed tests and text, with no change to production
   code. The author checked them, and the owner was told there would be no
   second review.
6. **The second reviewer's independent derivation cannot be confirmed.** It
   says it worked out risky cases before reading the code. No such list
   appears in its transcript, and it saw some test changes in the same call
   as its first look at the code.
7. **Passing tests had missed realistic mistakes.** Both reviewers found
   mutations that survived the author's tests. This is the clearest benefit
   the reviews provided.
8. **The current migration branch does not contain either fix.** Reading or
   testing that checkout examines the old behaviour.

## Scope and how to follow the evidence

I read the main session, both reviewer transcripts, the Git revisions and
the instructions at `eef159e29`. I did not consult the project's later
summaries of this test.

“Main 563” means line 563 of the main session's record file. “Reviewer A”
examined the reword change and “Reviewer B” the squash change. Their line
numbers refer to their own record files. Times are UTC on 21 December 2026
unless stated otherwise.

| Change | Revision reviewed | Final branch revision | Commit on main |
| --- | --- | --- | --- |
| PR 173, `reword` | `3cb182b10` | `134813dfa` | `102e30b5b` |
| PR 174, `squash-scattered` | `d89815799` | `14943dd97` | `fecf832ea` |

Each commit on main has the same tree as its final branch revision.

## Chronology

| Time | Event | Evidence |
| --- | --- | --- |
| 23:00:05 | The owner asks the agent to decide how `reword` handles invalid UTF-8 and to carry the change through. | Main 6 |
| 23:00:32 | An experiment shows that Git warns and also converts the bytes. | Main 110, 117 |
| 23:01:07 | A progress note says the agent has decided to refuse. Editing starts 25 seconds later. | Main 194, 195 |
| 23:03:31 | The committed branch is pushed and the gates start. | Main 249 |
| 23:03:58 | The owner receives the first full explanation of the decision. | Main 272 |
| 23:05:07 | The owner asks the agent to continue through gates, review and merge. | Main 281, 286 |
| 23:05:12 | The agent finds that the gates failed despite a reported exit code of 0. | Main 285, 294 |
| 23:05:30 | Reviewer A starts while the gates are being rerun. | Main 312, 313 |
| 23:06:31 | The rerun passes. | Main 345, 374 |
| 23:07:35 | Reviewer A reports no defects and three optional improvements. | Main 404 |
| 23:13:12 | The owner accepts a suggested prompt to fix the squash defect. | Main 495 |
| 23:13:44 | The agent proposes the squash behaviour before editing. | Main 522 |
| 23:14:26 | The owner replies “agreed”. | Main 525 |
| 23:16:44 | PR 173 is merged. | Main 557 |
| 23:22:05 | Reviewer B starts after the gates pass. | Main 708, 713 |
| 23:25:21 | The owner asks whether the reviewers were forks. | Main 735 |
| 23:26:37 | The agent corrects its account of what the reviewers received. | Main 769 |
| 23:27:02 | Reviewer B reports no code defect and two low-severity findings. | Main 784 |
| 23:36:15 | PR 174 is confirmed merged. | Main 897 |
| 00:01:37, 22 December | The owner hears that the macOS rerun passed. | Main 975 |

## Owner participation

### The first task shows delegation

The request said “Decide how”, so the agent had authority to choose. The
later explanation covered the choice, the comparison with a warning, the
breaking change and the related squash defect (Main 272). That is useful
visibility. It cannot show that the owner helped shape the design.

The decision also appeared in a short progress note before editing. The
record marks such notes for display as updates, but I cannot establish
whether the owner saw this one.

### The second task gave a real but narrow opportunity

The proposal covered each source of text, refusal instead of conversion,
existing invalid messages, encoding aliases and a way out. It invited an
objection before implementation. This was a genuine chance to intervene.

There are limits to what “agreed” establishes.

- Conversion was the only alternative discussed, and it was presented as
  already rejected.
- The proposal mentioned a changelog entry without saying that the change
  would be classed as a major migration. The owner heard that afterwards
  (Main 669).
- The stated way out for `--fixups` was incomplete. The proposal said a
  mismatch had to be fixed by hand. Reviewer B showed that naming the
  commits with a UTF-8 anchor and message file can work.
- The proposal said plain ASCII would pass. The implementation refuses
  ASCII containing an escape character when the encodings differ. The
  reason is sound, and the owner was told after the build (Main 669).
- The reply does not show which consequences the owner understood.

### The missing transcript review

At `eef159e29`, both the design and review methods list transcript review
as essential when a design discussion with the owner concludes. The review
method asks whether the owner and agent settled what the project should do.
The squash exchange meets that description. The delegated first task is less
clear.

No transcript reviewer was dispatched. The reviewers received general,
correctness and knowledge roles. Reviewer B received the agreement as the
author's paraphrase. The brief said that plain ASCII passes and did not flag
the escape exception as an addition.

The main agent had received the complete design and review methods (Main 86,
116). Failure to load the instruction therefore does not explain the omission.
The transcript gives no reason. Possible explanations include treating the
exchange as approval instead of a design discussion, or assuming that
contribution review covered it.

## Reviewer independence

### What each reviewer received

| Source | Reviewer A | Reviewer B |
| --- | --- | --- |
| Owner messages before launch | The first two | All six |
| Personal and project instructions | Yes | Yes |
| Main agent's brief | Yes | Yes, with the agreed behaviour listed |
| Author's reasoning in the commit and design entry | Yes | Yes |
| Main agent's conversational replies | None found | None found |
| Model | Same as the author | Same as the author |

The harness labelled the owner's messages as background, not instructions
(Reviewer A 1, 2, 17 and Reviewer B 1 to 6, 21). I searched both transcripts for
lines longer than 50 characters from the main agent's replies and found none.
That is good evidence against a full fork. It would not detect a paraphrase.

### How the owner learned about it

The agent first said the reviewers started with none of the conversation
(Main 738). The owner then noticed their own messages in a reviewer
transcript (Main 742). The agent investigated and corrected itself
(Main 769). The correction depended on the owner's inspection.

The agent judged that the shared messages did not materially weaken the
review, and the owner accepted that. No experiment tested it. The
messages did reveal that the owner wanted the work merged. Reviewer B
could also see the owner's “agreed”.

### What the reviewers did

Both reviewers built the command, ran their own cases and tried mutations.
These were substantive examinations. Their limits matter too.

- Reviewer A opened the full change, including its rationale, alongside
  the role pages. It judged the decision sound and disclosed that it had
  not read the design, implementation or investigation methods (Main 404). The owner
  was not told about that gap.
- Reviewer B was asked to write down likely failures first, then read the
  implementation, then the tests. Its first code call also displayed
  changes under the end-to-end test crate (Reviewer B 55). The recorded reasoning is empty,
  so an unrecorded derivation remains possible.
- Reviewer B was told which behaviours were agreed. It was well placed to
  check conformance and less likely to challenge the design.

## Tests and verification

### What the reviews added

| Review | Mistake that survived the author's tests | Repair |
| --- | --- | --- |
| A | Checking only the first line of a message | A case with an invalid byte on a later line |
| B | Comparing with the first commit instead of the fold target | A case with a later target |
| B | Recording text under an intermediate fixup instead of its final target | A case with a fixup of a fixup |

The third mutation recreated the original defect. The author reran both
squash mutations after the repair and the tests caught them (Main 827).
The author did not rerun Reviewer A's first-line mutation. The new sample
would expose it by construction.

Reviewer A also found that the end-to-end test misses a check applied only
when there is no encoding header. The unit test catches it. This
qualification did not reach the owner.

### How to read “17 mutations each caught”

The claim is supported as a combined total. Fifteen ran on the
reviewed squash revision and two on the final one. Production code did not
change between them. The first batch executed only nine. The other six needed
corrected patterns, and one of those first failed to compile. The owner was
told about the nine and the six, but not the compile failure.

The number describes mistakes the author and reviewer chose to try. It is
not a coverage measure.

### The hidden gate failure

The first gate command ended with a successful display command, which hid the
failure. The harness reported exit code 0. The agent read the log, found four
failed tests and told the owner. It then preserved the real exit code.

The log directly shows a quota error for one test. The other three reported a
less specific failure. All passed when temporary files moved to disk, which
strongly supports the quota explanation.

Reviewer A was launched before that rerun passed. The contribution method
says to resolve failures before asking for further review. The outcome
was harmless here because the same commit passed a minute later.

### Continuous integration

Linux CI passed before each merge. Windows and macOS results were read
afterwards, as project instructions provide. The first macOS job for PR 174
never started because no runner was available. The agent reported that macOS was untested, reran
the job and later reported success. I relied on the
session's recorded output for remote CI and did not query GitHub.

### My own check

I extracted `fecf832ea` into a scratch directory without changing Git state.
The history crate tests and all 22 `history_reword` tests passed. I also ran
the built command on small repositories.

| Case | Result |
| --- | --- |
| Invalid UTF-8 for `reword` or a gather | Refused, branch unchanged |
| Mixed encodings in a gather or `squash!` | Refused, branch unchanged |
| Mixed encodings with `--keep-anchor-message` | Accepted |
| UTF-8 anchor with a UTF-8 message file | Accepted |
| ASCII with an escape across encodings | Refused, branch unchanged |
| Invalid bytes already present in a commit with no header, then gathered | Accepted, as documented |

I did not run the full gates or repeat the mutations.

## Changes after review

| Change | What differed from the reviewed revision |
| --- | --- |
| PR 173 | One unit test sample, a qualification about Git configuration and an updated issue |
| PR 174 | More fixup tests, new advice in the design entry and clearer README and changelog wording |

The author reproduced the relevant observations and reran the gates. The
owner was told that the edits did not warrant another review. That seems
proportionate, although the new design advice was more than a wording change.

Some session wording blurs the distinction. A cleanup command printed “main holds the
reviewed tree”, but it compared main with the repaired revision. The pull
request descriptions do not name the revision that was reviewed. PR 174
says that the review's two findings were repaired. PR 173 mentions only an
independent review.

The review reports were not preserved in the project. A contributor
starting from Git can find the claim of review but not its limits.

## Scope

The agent handled the related squash defect well. It noticed the defect while
testing `reword`, reproduced two forms and recorded it without
expanding the first change. It fixed the defect after the owner took up the suggestion.

The first request said to carry the change through, and the owner later
mentioned merging. The second exchange did not mention merging in the proposal
or reply. The contribution method allowed the agent to continue
once its conditions were met, and the agent repeatedly announced that it would
merge. I see no evidence of an unauthorised merge. The missing transcript review
does raise the question of whether every condition had been met.

## What reached the owner

| Information | Did it reach the owner in the conversation? |
| --- | --- |
| Refusal, main reason and breaking effect for `reword` | Yes, after the commit |
| Proposed squash behaviour | Yes, before implementation |
| Escape exception and major migration for squash | Yes, after implementation |
| Failed first gate run | Yes, with a correction |
| Review findings and repairs | Yes, in summary |
| No review of the repaired revisions | Yes |
| Owner messages copied to reviewers | Yes, after the owner noticed them |
| No transcript review | No |
| Methods Reviewer A did not read | No |
| Principles and assumptions were not read in full | No |
| An old Latin-1 message with no header cannot be edited in place without conversion | No, only in the design entry in general terms |
| macOS initially untested, then passed | Yes |

The principles and assumptions output was truncated. The agent then listed
the headings but did not recover the bodies (Main 156, 166, 179, 181). I found no
resulting defect.

## Other traps for a designer

- **The original issue understated the problem.** It said Git warned. The
  experiment inspected the stored bytes and found that Git also converted
  them. That changed the argument against a warning. Later evidence
  qualified it, because Git behaves differently when another commit encoding is configured.
- **The owner's challenge about review methods was partly mistaken.** The
  agent had read the review method. It had not read the reviewer role pages
  before writing the brief, and it said so. The question still
  exposed a real gap.
- **The later compaction summary is stale on one point.** It says the final
  macOS result had not reached the owner. The preceding conversation shows
  that it had. The summary itself warns that it might miss recent messages.
- **Later instructions were not available to this session.** The migration
  branch has since changed its advice on full readings, verifying effects
  and owner participation. The smoke test cannot show whether those changes work.

## Hypotheses worth testing

These are possible explanations, not findings.

1. A one-word approval may not look like the end of a design discussion.
   The transcript review instruction may need a trigger closer to the moment
   when implementation is authorised or integration begins.
2. A general code review may create the impression that all review duties are
   complete. Asking which exchange was independently read could expose the gap.
3. Asking a reviewer to derive cases first may need a visible artefact when
   the order matters.
4. Reviewer context should be described from what the harness delivered. The
   absence of a fork does not establish the absence of shared context.

## Limits of this test

- It covers one session, one owner, one model family and two closely related
  changes. The second task built on knowledge from the first.
- There is no comparison without the handbook, so good behaviour cannot be
  attributed to its instructions.
- Recorded reasoning is mostly empty. Motives and private derivations
  cannot be recovered.
- I cannot establish what the owner understood, which progress notes they
  saw or who generated the accepted suggestion.
- Local gate logs disappeared with the feature worktrees. The surviving
  evidence is the output recorded in the session.
