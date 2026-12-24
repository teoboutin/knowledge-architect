# Foundations review of 63a6d5231..9ebdc7d66

**Question given:** do the commitments still fit together and say what the owner wants? It is raised by the
rewording of `goal@independent-review`. Also asked: does the range change any principle, operating assumption
or other commitment, or who may depart from an essential responsibility?

L<n> is a line of session c751a0e2. "The plan" is docs/plans/native-delegation/README.md. "The earlier review" is
its material/review/work-foundations.md.

## Conclusion

The goal carries the wording the owner agreed to (L1545, "Q1471 agreed" at L1546), word for word. It contradicts no
other goal and fixes the faults the owner was shown. Nothing blocks the goal itself. One leftover sentence contradicts
the owner's ruling on standing exceptions (finding 1). Two consequences of the new goal wording were not put to the
owner (findings 2 and 3). The permission for reviewers leaves out the repeat review the goal leaves to the
contributor (finding 4).

## What changed

| Commitment | Change | Owner's authority |
| --- | --- | --- |
| `goal@independent-review` | "Before the project relies on" became "before integrating". "Have it examined" became "each question it raises answered". "One such examination" became "one answer to each question". | Q1471, exact text shown |
| Who may depart from an essential responsibility | Still only the owner. Now for one case or as a standing exception recorded with its scope. | Q1472 |
| Launching paid workers | The harness's own agents need no permission for a mandatory review. | Q1470 |
| Review, essential responsibilities | Adds a checkout for every reviewer, and a look at how parts fit together. | The owner stated the first (L782). AGENTS.md already required the second. |
| Other goals, register opening, group introductions, docs/principles.md, docs/assumptions.md | None | |

## Findings

### 1. AGENTS.md still tells a reader to ignore a standing exception
Demonstrated contradiction in the text. Observed effect on an agent: not tested.

AGENTS.md:116 and :281 now allow a standing exception. AGENTS.md:122-127, a few lines below the first, is unchanged:
"If a standing instruction or request conflicts with a responsibility, surface the conflict ... Follow the
responsibility unless the owner has deliberately decided to depart from it **in this case**."

Case. An owner records that a throwaway examples directory needs no review. That record is a standing instruction that
conflicts with a responsibility. The paragraph written for exactly that situation says to raise it again and to review
anyway. The owner said yes to being able to settle this once (Q1472).

The source is crates/knowledge/methodology/src/handbook/bundle/project.md:100-105. It also reaches all the published
role pages. The same leftover is in the design record, independent-scrutiny.md:566-568: departing from transcript
review "requires a deliberate owner decision for the case".

### 2. "One answer to each question" lets a plan's review count for the work
Gap between the goal and an explicit owner statement. The methods cover it today.

The owner said: "the reviews done on a plan do not count for the same rounds as reviews done on the work itself" (L907).
A plan and its implementation often raise the same question, for example whether the change serves users without breaking
a promise. Read alone, the goal says one answer to that question is required, and the plan's reader has given it.
The old wording attached the examination to a piece of work, so the new unit makes this reading easier.

AGENTS.md and the review method state the owner's rule, so nobody is misled now. But they can be revised through ordinary
design, and a later session could cite the goal to call the second reading a repeated round. The plan's table of
implications (docs/plans/native-delegation/README.md, "A goal for independent review") says the goal's wording implies
the separate examination. It does not.

The earlier review (its finding 6) suggested offering the owner the sentence "A plan and the work that carries it out are
examined separately." The message at L1545 did not offer it, and the plan does not say it was set aside. The same holds
for its finding 4, on whether the goal binds contributors or describes what our workflow provides. The plan credits that
review only with Q1471 and Q1472.

### 3. The goal now requires nothing when the author finds no question
Consequence for the owner to confirm. I do not claim the wording is wrong.

The old goal required one examination of every piece of work. The new one requires answers to the questions a piece
raises, and does not say who identifies them or that work normally raises some. The review method's tables supply them.

- **The author decides.** An author restructures a module and believes behaviour and interfaces are unchanged. By the
  table's own conditions ("if the work changes how code behaves"), that belief removes the correctness question. It is also
  the belief an independent reader would test. If the owner took part, the transcript row for unsupervised work does not
  apply either. The goal is met with no reader. AGENTS.md is stricter, since it asks for "each part of the work" to be examined.
- **Who can revise it.** Removing a row from the table now reduces what the goal demands. That is an ordinary design change.

The owner was told that the old text had no exemption for typos and that one general reader satisfied it. They were not
told that the minimum of one examination would go, or that the table would set the goal's reach. A question for them:
should every contribution beyond a trivial correction still get at least one reader?

### 4. The launch permission leaves out the second look the goal leaves to the contributor
Demonstrated in the wording. It affects projects without a standing permission like this owner's.

The goal says the contributor judges "whether a repair deserves another look", and the owner wanted this "fully left to
agent discretion" (L782). AGENTS.md exempts only "a mandatory review" from asking. A review of a repair is optional
by definition, so launching one, or possibly continuing the original reviewer, still needs permission. The review method
recommends both. An agent will tend to skip the look, or stop and ask.

This follows what the owner was asked at Q1470, so it is a gap in the question and no misrecording. Q1473, open at L1668, asks to
cover "any of the harness's own agents that a method calls for". Its example is only the investigator. Name reviews
of repairs when settling it, and early readings such as a plan's, whose mandatory status is unclear (finding 6).

### 5. AGENTS.md counts by part, the goal by question
Ambiguity, low severity.

This range changed the entry to "Once is enough for each part." One general reader who examines every part, with no transcript reading,
meets that sentence. That is the shortfall Q1471 was meant to close. The next sentences point to the review method for the
questions, and its text is clear. A reader who stops at AGENTS.md can still draw the old conclusion.

### 6. Examining a plan before building on it is advice under the goal
Faithful edit, with a consequence worth one sentence to the owner.

"Before the project relies on it" could require a plan to be examined before implementation. "Before integrating" does not.
A plan and its implementation on one branch integrate together. The earlier review asked whether this was meant as a
duty. The owner was told only that "relies on" leaves the timing unclear, though the same message said the methods now
cover examining a plan first. AGENTS.md and the review method place it outside the essential responsibilities. That matches the text
agreed at Q1459, where it stood under "Choosing the moment" (L682).

`design@methodology@early-scrutiny` still says only to "leave the timing to the circumstances". It does not explain why a
plan is now singled out.

### 7. Two stale statements
- docs/design/agent-configuration.md (`supported-clients`): "The usual route has yet to be tried from the definitions."
  The plan in the same range reports the Claude Code trial. Codex remains untried.
- The plan, lines 584-587, still gives "Only the owner can waive it, for the case at hand" as the text for AGENTS.md, with
  no note that Q1472 replaced it.

## Challenges the changes withstood

- **Skipping the transcript reading after a design discussion.** The old goal allowed it. The new one does not.
- **Endless review rounds.** One answer per question and the unchanged last sentences protect the discretion the owner asked for.
  One general reader can still answer several questions, so cost need not grow with the number of questions.
- **A typo or an observation issue.** Neither raises a question, as agreed at Q1464 for issues.
- **A reviewer forked from the author's session.** Still ruled out.
- **Self-granted exceptions.** AGENTS.md reserves exceptions to the owner. Author and the handbook reference require the ruling
  and its scope to be stated. This fits `goal@owner-direction-and-authority` and `goal@project-specific-capabilities`.
- **A role that cannot be launched.** Review stays mandatory, and integration waits for an answer or an owner's exception.
- **Principles.** `principle@preserve-opportunities-for-judgement` asks for strong reasons before a mandatory step. The design record gives them.
  `principle@lifetime-cost-of-work` asks to keep independent scrutiny.
- **`assumption@cooperative-participants`** says we "can give reviewers the instructions from the revision under review". Native
  agents on Claude Code get them only if the session starts in the right worktree. The range now explains this limit in
  `design@methodology@agent-definitions` and the review method. The assumption says "can", so it still holds.

`cargo klarch check` passed in the slot with no findings. It does not test meaning.

## Coverage and limits

I started without the author's conversation, and received no copied owner messages. My context held the owner's standing
instructions, and an AGENTS.md matching this range. I read the new goal text before the exchange and the earlier review.

Read in full: docs/goals.md and its diff, AGENTS.md, the earlier review. Read in part: the review
method (all but a few lines near its end), Foundations, Author, the handbook reference, the plan, the
design subjects on scrutiny and instruction delivery, and `supported-clients`. I read the diffs of the methods and design
records that apply the goal, not the code changes.

From the transcript I read the messages at L645, 682, 683, 712, 744, 781, 782, 848, 849, 907, 1301, 1419 and 1428, and all message
text from L1530 to its end at L1668. I did not read tool calls. The rest I searched by term, so an owner remark
in other words could have escaped me. I ran no agent on the wording, so the readings in findings 1, 4 and 5 come from the text alone.
I changed nothing in any checkout. The slot's working tree is clean.
