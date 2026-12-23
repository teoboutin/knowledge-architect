# Foundations review of `goal@independent-review` at 63a6d5231

L<n> is a line of the session transcript c751a0e2. "Review", "Plan method" and so on are handbook
methods in .knowledge-architect/handbook/methods/. "The plan" is docs/plans/native-delegation/README.md.

## Conclusion

The goal records the wording the owner approved (L1062, Q1468, L1065), word for word. It protects the
right thing and contradicts no other goal. Nothing the owner still wants disappears from the goals with
the two removals. The opening, group introductions, principles and assumptions are unchanged from
origin/main.

Three places in the short wording reach further or less far than what the owner was told and what the
methods say. They matter because the goal outranks the methods and only the owner can revise it.
Findings 1 to 3 deserve one combined question to the owner. The rest are smaller.

## Starting point

I started without the main session's conversation. My context held the user's standing instructions and
the assignment, with no copied owner messages. I read the goal and the other goals before the exchange.
The assignment named the plan sections, so the authors' table of implications was known to me before I
finished judging. I treated it as a claim to test.

## Findings

### 1. "One such examination" can be read as one reviewer. The owner agreed to one round of questions
Kind: wording that loses an agreed distinction.

- The owner's words are "what is mandatory is one **round** of review" (L980).
- The message proposing the goal explains the round as "**each question the work raises** gets one
  independent answer" (L1062). The owner had already made answering these questions essential
  (Q1459, L852 and L855).
- The goal says "have it examined by **someone**" and "**One such examination** is required."
- Review requires an answer to each question, and always a separate agent for the cold, transcript
  and spec-first readings.

Case. A session settles a behaviour with the owner and changes code. It sends one general reviewer and
skips the transcript reading. The goal is met to the letter, and "repeated rounds should earn their cost"
seems to support stopping. Review calls the same work incomplete. There is no strict contradiction, since a
goal can set a minimum. But a later contributor could cite the goal to trim the separate readings as
beyond what the owner requires. PR 174 already lost its transcript reading without a word.

Possible repair, for the owner: "One round is required, in which each question the work raises gets an
independent answer." Or the shorter "One round of examination is required", leaving the questions to Review.

### 2. "Before the project relies on a piece of work" sets a different moment from the methods
Kind: ambiguity that changes what is owed. Needs the owner's intent.

Review, Contribute and AGENTS.md put the duty before **integration**. The goal puts it before **reliance**.

- **Wider.** Implementing from a plan, or designing on an investigator's finding, relies on it. Literally
  each needs an examination first. Review only advises asking early, and the Plan method says "consider" and "when
  practical". `design@methodology@early-scrutiny` deliberately refuses an earlier duty, because it "could
  turn an iterative discussion into a succession of mandatory dispatches".
- **Narrower.** Code merged behind no caller, or an experimental crate, is arguably not yet relied on.
  A session could merge it unexamined under the goal. The methods forbid that.

The owner agreed to "Have a plan examined before building on it" in the text of Q1459 (L852), under "Choosing the
moment". Whether they meant a duty or advice was not asked. I found that sentence in the plan and in neither
Review nor the Plan method.

To settle: must a plan be examined before anyone builds on it, or is integration the only deadline? If the
latter, "before a piece of work is integrated" is closer. If the former, the methods and the design subject have to change.

### 3. The goal has no exemption, while Review exempts typos and observation issues
Kind: conflict between a goal and a method, small in practice but recurrent.

"A piece of work" covers a corrected typo, a regenerated file or a dependency bump. All are relied on once merged.
Review says a typo raises no question. The owner agreed to the exemption for observation issues (Q1464).
The word typo appears in no message of this session to or from them; that exemption is in Review and in the plan's table. The plan's explanation for
typos, "nothing changed", is not in the goal, and the only explanation an adopter has is Review's.

The opening does not help. It ranks quality above efficiency, which favours the strict reading.

Case. A reviewer of a one-word documentation fix finds it was merged unexamined. Under Review nothing is
wrong. Under the goal a commitment only the owner can waive was broken.

Tying the goal to the questions the work raises (finding 1) would repair this too: no question, no examination.
Avoid listing exemptions in the goal.

### 4. The goal says who must be examined, and leaves unclear what our product owes adopters
Kind: ambiguity, probably an editorial repair.

The owner's sentence was "**the workflow asking for** mandatory independent reviews with fresh start should be a
goal" (L980). Neighbouring goals say what we provide: "Give agents", "Help projects", "Let developers".
This one is an instruction to a contributor, and "the project" may be this repository or any adopter.

Case. The trial fails on Codex and someone proposes to ship no fresh-start route there. Read as a rule for
contributors, the goal is silent: an adopter must find a reader somehow. Read as the owner put it, our workflow
must ask for the review and make it possible. `goal@supported-agent-harnesses` ("preserve the essential
capabilities") supports the second reading, and `design@knowledge-architect@supported-clients` states it in design.

A few words would settle it, such as "The workflow we provide has each piece of work examined ...".

### 5. The shipped waiver is narrower than the owner's authority elsewhere
Kind: tension around the goal, in the methods more than in its wording.

AGENTS.md and every method say only the owner can waive a responsibility, "for the case at hand". The goal
states no waiver. The plan's table says the owner can waive "for that case, as for any commitment".

Case. An adopter's owner decides that a throwaway examples directory never needs review, and writes it down.
`goal@owner-direction-and-authority` (deliberately delegate decisions) and `goal@project-specific-capabilities`
(adapt the shared methods) allow this. The design subject in instruction-delivery/delivering-instructions.md also
provides for "a standing departure" that names the ruling and its scope, and the shipped Authoring method (author.md:31)
teaches how to record one. The waiver sentence, repeated in that same method at line 16, rules it out.

The goals can be read together, since the opening puts the owner's authority first. The goal needs no
change. Let the shipped sentence admit a recorded standing departure, or ask the owner whether they meant to exclude it.
They saw "for the case at hand" at L1062 and did not comment on it.

### 6. "The goal you approved already covered it" overstates (L1613)
After approving the goal, the owner added that reviews of a plan "do not count for the same rounds as reviews done on the
work itself" (L1138). The goal supports this only if a plan and its implementation are two pieces of work. Someone can call
them one piece, examined once. The same goes for work added after a review, and for how separately examined parts fit together.

AGENTS.md, Review and the design record do state the plan rule, so nobody is misled today. It is the owner's
own clarification of the commitment, though, and it currently sits where a later session can revise it. When findings 1 to 3
go to the owner, offer to add: "A plan and the work that carries it out are examined separately."

### 7. Does an owner's own reading count? (minor, open)
The goal accepts any "someone who took no part in producing it". The plan says "the owner is not the author". An owner
who shaped the design and then reads the whole diff could be counted either way. A team colleague clearly qualifies, so the
goal can be met without launching agents. This is mostly harmless because the owner can waive. No wording change needed.

## What the two removals leave without a home

| Outcome | After removal | Judgement |
| --- | --- | --- |
| Main agent available to the owner, concurrent work | No goal. `goal@extensive-agent-assistance` covers substantial delegation only. | Accepted by the owner with all three promises before them (L804, Q1460 at L807). |
| Continuing an exchange without repeating the investigation | `goal@lifetime-economy`, `principle@lifetime-cost-of-work`, and Review ("go back to a reviewer") | Sound |
| Independent investigation | `goal@independent-review` covers judging work, not investigating. Investigate teaches a fresh start as an option. | Consistent with Q1450, where investigations matter less |
| Programs combining agents and mechanical steps | Nothing | Explicitly dropped by the owner (L326) |
| Selecting and combining project knowledge with tools | `goal@discover-and-use-project-knowledge` | The plan's claim holds |
| Complete role in the agent's context | Design only | Agreed at Q1461. It was the owner's "most important" reason for definitions (L326), so keep that attribution in `design@methodology@agent-definitions`. |

Two loose ends.

- **The good practice promised at Q1460 is only partly taught.** The plan says to teach all three outcomes. Review teaches
  continuing a reviewer and that a slot stays fixed "while you keep working". I found nothing in Review, Investigate,
  Design, Plan or Implement about staying available to the owner or avoiding blocking on agents. Without the goal,
  the methods are the only home left. I searched by keyword, so confirm before acting.
- **"In combination" in `goal@supported-agent-harnesses` loses its clearest meaning.** Once managed workers go, a reader
  could still cite it to defend cross-harness workers, which the owner "barely" needs. The plan reads it as sessions
  of different harnesses on one project and says that reading is its own. The owner heard it at L887 and did not object, which is no agreement.
  `design@knowledge-architect@supported-clients` still says a session "can use another backend for independent workers". Settle both when the goals go.

Outside docs/plans/, only crates/orchestration/docs/open-issues/orchestration-ownership.md cites the two goals. It goes with the
crate. No design subject loses a declared ground.

## Challenges the goal withstood

- **A fork reviewing its own plan.** Ruled out, as the owner wants.
- **The transcript reviewer**, who reads the author's reasoning as evidence. The goal says readers "start" without it, so this is allowed.
- **Endless rounds on repairs.** The second paragraph protects the discretion the owner asked for (L980). The opening's preference for
  quality could have pushed the other way, but the specific sentence governs.
- **Ignoring a finding.** "The contributor judges how to respond" gives no licence to hide it. `goal@visibility-of-delegated-decisions` and Review still apply.
- **Moving a rule from principle to goal.** The owner first chose a principle (L416), was told that a principle could later be relaxed
  (L927) and chose a goal (L980). The change in who can revise it was seen and accepted.
- **Principles and assumptions.** `principle@lifetime-cost-of-work` asks to keep independent scrutiny. `principle@preserve-opportunities-for-judgement`
  asks for reasons before a mandatory step, and the design record gives them. `assumption@independent-engineering-judgement` supports leaving repairs to the contributor.
- **A project without subagents.** A colleague can review, so the obligation can be met.

One dependency: Q1470, whether the mandatory round carries its own authority to launch agents, was unanswered in the transcript I read.
Until it is settled, an adopter's session can owe a review it believes it may not launch.

## Coverage

Read in full: goals.md at both revisions (diff), principles.md, assumptions.md, the plan, Review and Foundations. Read in part: the
design subjects on independent scrutiny and on goals, `supported-clients`, Contribute, Investigate, the Plan method and the two earlier reports.
In the transcript I read the exchanges behind Q1448 to Q1470 (L325, 326, 413 to 416, 492, 499, 614, 804, 807, 852, 855, 887, 927, 977, 980, 1062,
1065, 1138, 1613, 1671, 1754), extracted by script. I did not read tool calls, or the older conversation behind the lower question numbers that earlier
reports cite. I ran no experiment and edited nothing in the checkout.
