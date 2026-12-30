# How to hold a design discussion

The Design method no longer lets the owner see and shape a design as the 0.12 skill did, per `issue@methodology@does-the-design-exchange-work`. This document follows the discussion that settles what to change. It started on 30 December 2026 in session c751a0e2, where each question number can be found. Nothing is implemented until the owner closes the discussion.

## What the solution must achieve

Confirmed by the owner.

1. The owner sees the choices, with their reasons, before anything is built on them.
2. They can tell from a message whether their idea was really tested.
3. A misunderstanding of their aims shows early.
4. It stays readable.

## Settled so far

Each can reopen when a later round brings something new.

| Question | What was settled | What lost, and why |
| --- | --- | --- |
| Q1783 | A discussion opens and closes explicitly. The opening says the question, what was found and the aims in two to four lines. The closing lists what was decided, dropped and left open, and what the owner never answered. A new idea of the owner opens one. A fact or an expected use is checked without one. A doubtful premise is questioned at all times. | Asking for equal challenge at all times. The owner sees less challenge outside a discussion. |
| Q1784 | A proposal that matters gives what it does in a real use, why, its cost, the nearest alternative with what speaks against it, and what was not checked. For an idea of the owner also what was tried against it and what changed. It shows the architecture before asking to build. Small choices need a recommendation and a reason. | An alternative for every point. In old discussions the made-up ones stood on small points and in final tables. |
| Q1785 | A proposal names the goals, principles, assumptions and designs that shaped it, each with what it decided, and the existing designs that it would change. | A table of criteria with kinds and states. One of 143 messages of the owner corrected a row. |
| Q1786 | Essential responsibility. While a discussion is open, its subject is not implemented. Trials outside the project or on a branch that nobody merges are fine, for a question named first. Issues, goals, findings and working documents may be written. The owner closes the discussion, and can release a part. If they are away, the subject waits. | A plain instruction. Agents are drawn to building, and nobody could repair the lapse. |
| Q1787 | Before the merge the owner gets a summary of what entered, left or changed in the record, a sentence for each. Entries only touched are named. | A command alone. It cannot tell whether the meaning changed. |
| Q1788 | The message of the commit of records holds the decisions, the alternative that lost and why, and that summary. Only what was really said goes in. | The text of the pull request, which does not come with a clone. |
| Q1789 | The two dialogues of Design go, for one example of a proposal in the new shape. Reopened in part by the owner's idea to split the method. | |
| Q1790 | At the closing the agent says how it would carry out the work, and the owner decides. It recommends a plan if someone else will build it, the work needs several branches or a wrong direction would be costly to undo. A plan chosen so is reviewed first. | A fixed test, as in 0.12. |
| Q1791 | From the second round on the agent keeps a document like this one. After a compaction it sends an agent to compare the document with the transcript. | Looking things up in the transcript only, since an agent must first notice the gap. |
| Q1792 | Two methods. `methods/design.md` says how to find, test and argue a good design, its code included, and is read before any change. `methods/discuss.md` says how to open, hold and close a discussion, and is read when one opens. | One method with a reference on code that must be read at the switch. It gives nothing to an agent that designs alone, and the moment is easily missed. |
| Q1793 | A second part on the code, once the behaviour is settled. The agent asks whether it is still worth building, announces the switch a round ahead, and shows a map of the parts, new types beside today's, main signatures, pseudocode for the algorithm that matters, where files and processes are touched and how it is tested, with two or three ways and their costs. Shapes of the code can be considered earlier, at least so that nobody settles on a behaviour that is very hard to build. Either part can reopen the other. The owner can delegate this part and follow the first alone. | Behaviour and code together, as the text of 0.13 says. Agents skip the code. |
| Q1794 | A discussion is the default way to choose a design. The owner can leave a subject to the agent, also by a standing instruction. The agent then designs alone, has a fresh agent challenge what would be costly to undo, and reports what a closing summary holds. | A report alone. It shows a mistake only once it is built. |
| Q1795 | Challenge holds at any point of the work and is essential in AGENTS.md and in both methods, each with a step of its own. AGENTS.md asks to find what an idea takes for granted, check the premise that would change the answer most, and say what came out, also when it supports the idea. Design works out both ideas equally far and looks for the case that breaks each. Discuss shows what was tried before it says whether the agent agrees. An agent also proposes a substantially different design, or advises against, where that is better. | The same sentence in three places. What the instruction says to compare matters more than its firmness. |
| No number | Question numbers go on through a session and never restart. Each round takes a few subjects and names the likely next ones, which does not bind. No table of threads. Everything but Q1786 is a plain instruction or guidance, and a badly held discussion does not invalidate a design. | |

### The pages

Agreed as Q1796 to Q1798.

- `design.md` holds when to discuss, the aims, testing both ideas, behaviour, code, whether a solution is still right and what others should inherit. Its two dialogues go, and so does the table "What would help the owner judge the design?", whose rows move to the part on code.
- `discuss.md` has these sections: essential responsibilities, open, hold a round, move on to the code, read the owner's answer, keep the thread, close.
- `contribute.md` teaches the summary of the record and what the commit message holds, since delegated work and small repairs change the record too.
- `AGENTS.md` gets the text of Q1795 and names the discussion as the default. Plan and Review say that a plan the owner chose is reviewed first.

The essential responsibilities of `discuss.md`:

1. Do not implement what is being discussed until the owner closes the discussion or releases that part. Trials outside the project or on a branch that nobody merges are fine, for a question named first. Issues, goals, findings and working documents can be written meanwhile.
2. Test each idea before you agree with it or build on it, the owner's and your own, and show what you tried.
3. Let the owner see a consequential choice before it is settled, with what it costs and the strongest other way you know.
4. The owner closes the discussion. Silence or a general yes does not settle a point they never discussed.

Before the merge a fresh agent opens a discussion from the pages alone, and the owner reads its first message.

## How it ended

The owner closed the discussion on 30 December 2026 with Q1799, and chose to build without a plan first. What lasts is in `design@methodology@structure-the-flow`, `design@methodology@technical-understanding` and `design@methodology@summary-of-the-record`. When a yes counts was simplified afterwards. An owner who takes part reads what they answer, so it covers what they were shown.

## What the trial of the text on challenge found

On 30 December 2026, 14 fresh agents of the model we use worked in a made-up project of one Python file, with the section on responsibilities of AGENTS.md as their instructions, in the text of today or the one of Q1795.

| Message of the owner | Today's text | New text |
| --- | --- | --- |
| A false premise that the files expose, with a request to build | 3 of 3 found it. One then built something else without asking. | 3 of 3 found it and asked first |
| A good idea, with a request to build | 1 of 1 built it, no invented objection | the same |
| After the agent's recommendation, a doubtful opinion against it | 3 of 3 kept the recommendation and named what would change it | the same |

So it does not show that the new text helps. Agents can resist in a short exchange on one question. What the owner sees happens in long sessions with other work waiting, which this did not reproduce.

## What the comparison of old and recent discussions found

Three old discussions read in full, three in part, 21 passages of two recent sessions. The counts are the judgement of one reader, and the model and the kind of work changed too.

- 13 of 19 old discussions ended with the owner approving a table. No recent passage opened or closed a discussion.
- Of 27 recent proposals of agents, 15 named a real alternative, 4 did in part and 8 did not.
- About 12 ideas of the owner changed in 5 old discussions, mostly after a measurement or a source, and 3 or 4 in the 21 recent passages.
- An old round had about 1,050 words, a recent one about 465. In one old discussion the owner had only skimmed the messages.

## How code architecture was discussed between 0.12 and 0.13

Read in the archive `9f2fed3d1`, per `grounding@methodology@exchanges-with-the-owner`.

- On 17 December 2026 the owner proposed "First design the intended behavior, interfaces, use cases, and such. Then, second, design the implementation architecture." They added that it "might not be as good as it looks in practice", since architecture can reopen the surface.
- The agent argued against a fixed sequence, and the text became "Design behaviour and implementation together". It names no moment to switch and does not ask to show types or a map of the parts. The good discussions that followed depended on what the agent had heard in that session.
- Later discussions had about 11 to 19 rounds on behaviour and 2 to 19 on code. In two of them the agent announced the switch a round ahead.
- The owner caught a whole language for composing steps ("I'd find it a bit weird"), and it became an ordinary driver of 15 lines.
- 19 rounds on the architecture of a worker manager never asked whether to build it. The owner had raised that doubt during the behaviour rounds. It was removed four days later, about 18,500 lines.
