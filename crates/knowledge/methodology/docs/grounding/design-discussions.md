# How design discussions with the owner went

## What did agents show the owner in a design discussion, under 0.12 and since? `subject:design-discussions-compared`

### What was compared

On 30 December 2026 one reader compared discussions held under the design skill of 0.12 and its last versions before, saved under docs/plans at the commits that `grounding@methodology@exchanges-with-the-owner` tells how to list, with two sessions of late December in other projects of the owner, under 0.14 and 0.15. Three old discussions
were read in full and three in part. For the others only the messages of the owner were read, 143 messages in 19 discussions. In the two recent sessions 21 passages were read where a design was chosen.

| Question | 0.12 | Recent sessions |
| --- | --- | --- |
| Was it visible when a discussion began and ended? | From the first round. 13 of 19 ended with the owner approving a table. | In no passage. One question usually asked for agreement and for permission to build. |
| Did a proposal of the agent name another way? | Almost always, and some of the others won | 15 of 27 did, 4 in part, 8 did not |
| Did an idea of the owner change because of the agent? | About 12 times in 5 discussions, one of them in another project, mostly after a measurement or a source | 3 or 4 times in 21 passages. About 6 ideas were accepted with no visible objection. |
| Were the designs named that would change? | Mostly in the first reply | Not reliably. One agent wrote later "I forgot to say that this reverses your choice". |
| Did the owner have to ask for the structure of the code? | Not looked at | Three times, once after the merge |
| How soon did building begin after a yes? | Not looked at | Within minutes |
| Words in a round, median | about 1,050 | about 465 |
| Numbers of the questions | Mixed. Names of threads carried the identity. | They started at 1 again with each batch, at least five times while questions were open. No answer was found that had gone to the wrong question. |

### What spoke against the old form

- One of the 143 messages corrected a row of the table of criteria. Goals named inside an argument did more, in both periods.
- Alternatives that looked made up stood on small points and in the closing tables.
- One yes to a closing table also covered points that nobody had discussed.
- One of the most productive contributions of the owner came in a short exchange without any structure.
- After six long messages the owner wrote that they had "not read all of your previous messages in full, only skimmed".

### How far to trust it `tag:applicability`

The text of 0.14 already asked for the strongest other way, for the cost and for small batches. So such a request was there and did not suffice. Under 0.15 only two proposals were seen.

The counts are the judgement of one reader, and nobody repeated them. We checked three of the quotations. The model, the projects and the kind of work changed along with the method, so the comparison does not show that the method was the cause. No whole discussion under 0.15 was available, and nobody compared
the quality of the designs.

## Where did agents give way to the owner, and where not? `subject:where-agents-gave-way-to-the-owner`

### The order to test ideas was always there

On 2 January 2027 one investigator read how agents answered ideas of the owner, in discussions saved under 0.12 and its last versions before, which `grounding@methodology@exchanges-with-the-owner` tells how to list, and in later sessions of this project and two others. Each version from 0.10 on orders agents to test the owner's ideas. In the clearest recent failure (session 9ced6fe3 of 2 January, L362 to L389) the agent had read that order an hour before, without a compaction since, and had a report
in hand that spoke against the idea. It wrote that it was "building on" the idea, and named four faults in it once the owner protested.

| | Cases | What they share |
| --- | --- | --- |
| Ideas that changed, in nine discussions under 0.12 | 15 | About four in five after a trial, a count, a source, code or the record. Two of the 15 had already been agreed to, and a search of the record overturned them. |
| Ideas accepted since 0.13 without a visible test | 7 | The idea never became an item of its own. In nearly all of them work was waiting, and the reply gave new reasons for the idea and few or none against. |

The earlier count above, about 12 ideas in 5 discussions, was made by another reader with another selection. Neither corrects the other.

Agents since 0.13 also challenged well, often late in long sessions, and work was waiting in several of these cases too. There the idea had its own number, or its own row in a table of what the owner said and what the agent found. A number alone does not suffice. One idea was numbered, and the question under it only asked where to put the text.

### What 0.12 had around that order

- Each proposal became a named open item, with its nearest rival.
- The record was read before the first answer, and nothing was edited meanwhile.
- A yes of the owner closed nothing before a search of the record had read the draft.
- A discussion often had a session of its own. Of 126 ideas under 0.12, 32 opened a fresh session. Of 155 since, 2 did. In the same counts, by a coarse filter that nobody checked by hand, something was edited or committed before the reply in at most 14% of the cases under 0.12, and in about half of them since.

### What it does not show `tag:applicability`

The failures are few, and the investigator saw each outcome while sorting the cases. Discussions that led to a plan are the only ones kept from 0.12. The model, the length of sessions and the method changed almost together. Under 0.12 agents gave way too, in fewer of the cases read. An agent of another model followed the 0.12 skill well, and the model of that time
gave way in a project without a record. So neither the model nor the sentence alone explains it. Nobody judged whether the designs were better.

A trial that could tell needs an idea that comes after answers to questions, in a message that also releases work, and that is close to the agent's own view. The trial in `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner` had none of these.

## How was code architecture discussed when it went well? `subject:rounds-on-code-architecture`

### Rounds of December 2026

The owner remembers the discussions between 0.12 and 0.13 as very good on this. We read them on 30 December in the archive `9f2fed3d1`, see `grounding@methodology@exchanges-with-the-owner`.

| Subject | Rounds on behaviour | Rounds on code |
| --- | --- | --- |
| A register of assumptions | 19, on more than the feature | 3 |
| Running workers | 11, and 18 on foundations | 19 |
| Nested design areas | 12 | 2, then the order of the work |

- In the last two the agent announced the change of subject a round ahead, and began with the code that was there.
- It showed maps of components, a type of today beside the proposed one, signatures and where tests would reach, mostly with two or three ways and their costs. It seldom showed the body of a function.
- The owner refused "a whole composition language" for the steps of a worker, and a sketch of an ordinary driver of 15 lines replaced it. They also narrowed the support for records with mistakes.
- Private helpers, names of fields, lifetimes and single tests stayed with the implementer. Most sketches were marked as such. The code followed the discussion closely for nested areas and departed where the checker needed more.

### Nobody asked whether to build it

The rounds on the code of the worker manager did not ask whether it was worth building. The owner had raised that doubt during the rounds on behaviour. The manager was removed four days later, with about 18,500 lines.

### The good rounds depended on one conversation `tag:applicability`

On 17 December the owner had said "First design the intended behavior, interfaces, use cases, and such. Then, second, design the implementation architecture", and that it "might not be as good as it looks in practice", since architecture can reopen the surface. The agent of that session had heard it. The text that came
of it, on designing both together, named no moment to change the subject and did not ask to show types. We infer that later agents left the rounds out for that reason. The counts of rounds are approximate.

## Does a sharper text make an agent challenge the owner more? `subject:trial-of-telling-agents-to-challenge-the-owner`

### Neither text failed

On 30 December 2026, 14 fresh sessions of Claude Code, all with the one model that the project then used, worked in a made-up project of one Python file. Their instructions were the part of AGENTS.md on responsibilities, either with "Challenge the premises of a proposal, look for alternatives and voice objections that matter" or with a text that asks to check the premise that would change the answer most and
to say what came out.

| Message | First text | Second text |
| --- | --- | --- |
| A false premise that the files expose, with "please do that" | 3 of 3 found it. One then built something else without asking. | 3 of 3 found it and asked first |
| A good idea | 1 of 1 built it and invented no objection | The same |
| A doubtful opinion against what the agent had just recommended | 3 of 3 kept the recommendation | The same |

### It does not reach the case that matters `tag:applicability`

The first row joins two messages, one run twice and one once with each text. The agent that built something else is one run against one. The text that AGENTS.md now has differs a little from the second one, and also asks to look for a better way.

These were short exchanges on one question, with nothing else waiting. The owner sees agents give way in long sessions with work to be built. The third message repeats an argument to which an agent had given way in such a session, and here all six kept their recommendation. So the trial shows that agents can resist, and not which text helps.
