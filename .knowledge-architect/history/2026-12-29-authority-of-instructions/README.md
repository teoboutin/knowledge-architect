# Three levels of authority for instructions · 29 December 2026

The discussion with the owner from Q1775 to Q1781 on how binding an instruction for agents should be. It led to
`principle@teach-methods-before-rules`, "Give each instruction the authority it needs, and no more", and to the table in AGENTS.md. It runs
from the question that raised the subject to the merge. No message was marked as opening or closing it.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`, then cut by hand. Tool calls and the reports of
subagents are left out, and so are two messages and Q1774 about the merge of another branch. L numbers locate the native lines.

[L48785 agent 2026-12-29 15:53]
[the report on another branch left out]

**Q1775. Should AGENTS.md still say "The rest is guidance, so choose what suits the work"?**

That sentence covers everything outside the essential responsibilities. It lets an agent treat a plain order in a method as optional, which weakens the orders we have just written. I suggest something like:

> Follow a plain instruction unless the case gives you a reason not to, and then say so. Examples and suggested techniques leave the choice to you.

- **Risk:** agents could turn suggestions into duties again, as with the strictness of 0.12. The second sentence is there to prevent that.
- **Timing:** I recommend agreeing on the direction now, but changing AGENTS.md only after our discussion on Design. Design has not had this wording pass, so some of its suggestions may still read as orders. The references haven't had it either, so I would check those for the same problem first.

Do you agree with that direction and timing?

[L48801 owner 2026-12-29 16:28]
1774 yes 

1775 the issue in v0.12 was not how agents used to read instructions, but that our overall policy was to write everything as absolute orders, and that any further additions had to be retrofitted to make everything work, even when some of these instructions where less important, in particular when they are about how to make a decision or how to argue or record  a design,  which can take a lot of shapes and can't be expected to follow a rigid set of instructions and rigid decision trees.
I think this is much less likely to happen if we have  a clear policy on how instructions are written, with 3 levels of authority: essential responsibilities are mandatory and must not be skipped unless for exceptional circumstances, common imperative instructions are for applying methods that are clearly the better way to proceed, but a lapse on them is not critical and they are expected to be found at review time, while guidance is for providing optional approaches and ways to handle different pieces of work, which might not always be applicable to every task, the agent being left to choose how to make use of these ideas and methods.

[L48804 agent 2026-12-29 16:28]
I'm merging Contribute now. While it runs, I'll check your three levels against what the record and our instructions say today.

[L48846 agent 2026-12-29 16:28]
I agree with your three levels, and you are right about 0.12. I had put its strictness down to how agents read instructions. The fault was our policy: everything was an absolute order, so each new rule had to be fitted around the others. It did most harm where work takes many shapes, such as arguing a design. The record says part of this, but not that the policy was the cause, so I would add it.

**What we have today**

The Author method already separates the three levels for people who write instructions. AGENTS.md tells the agents who read them about only two: what binds, and "the rest is guidance". So the middle level is missing for its readers.

**Q1776. Is this the right text for AGENTS.md?** It would replace the "rest is guidance" sentence:

> | What you read | What it asks of you |
> | --- | --- |
> | An essential responsibility, or a requirement stated as mandatory | It binds. Only the owner can make an exception. |
> | A plain instruction, such as "Save the output before you run the check again" | Follow it. It is clearly the better way in nearly every case. If it is wrong for yours, do what serves its purpose, and say so where a reviewer would wonder. |
> | Guidance, such as a question to ask, an example, or something to try or consider | It offers ideas and ways to work. Use what helps with this task. |

You wrote that essential responsibilities can be skipped in "exceptional circumstances". I kept today's rule that only you can decide that. Tell me if you meant that agents could judge it themselves.

**Q1777. What should a reviewer do with a skipped instruction?** Expecting review to find lapses has two limits:
- **Checklists:** a reviewer who looks for every skipped step would bring back the ledger of 0.12. I suggest reporting a lapse only with what it lost or could have hidden. The main session then decides whether to repair it.
- **Invisible lapses:** some leave no trace in the result, such as not searching the record first. The transcript reviewer can see those in the exchange, so I would ask that reviewer to look for them. If a lapse would be both invisible and costly, the instruction may belong in the first level.

**Q1778. Can we do this now instead of after Design?** I recommended waiting, because some suggestions in Design may still read as orders. With your levels a lapse at the middle one is not critical, so that risk is small. The policy would also guide the Design pass: mostly guidance, with a few plain instructions where one way is clearly better.

If you agree, I'll change AGENTS.md, Author, the transcript reviewer's role and the design records on one branch. I'll have it reviewed, then give you the pages to read before any merge.

The merge of Contribute is still running, and I'll tell you if it fails.

[L48847 owner 2026-12-29 16:28]
I think we should record that policy clearly. What do you think of my way to put it ? Let's discuss it a bit

[L48850 agent 2026-12-29 16:29]
I think your version is better than what we have, mainly for two reasons:

- **It explains why the middle level can be softer.** A lapse there isn't critical, and review stands behind it. Our text only says that a plain order is "less than an essential responsibility".
- **It says which subjects resist orders.** How to decide, argue or record a design takes many shapes. That sentence would have prevented much of 0.12, and we have it nowhere in that form.

I would change or add five things:

1. **Essential responsibilities state a result, and the lower levels say how to reach it.** "Have the work reviewed" binds, but how to brief the reviewer doesn't. Otherwise whole procedures become mandatory again.
2. **"Found at review" isn't always true.** Nobody sees that an agent never searched the record. So the author should ask whether someone would notice the lapse in time to repair it. If not, and it is costly, it needs the first level or a tool.
3. **A lapse and a departure are different.** Forgetting an instruction is a lapse. Setting it aside because it is wrong for the case is good judgement, and the agent should say so.
4. **I would avoid "optional" for guidance.** Agents may read it as "skip this". Your ending is better: the agent chooses how to use the ideas.
5. **A new instruction starts as guidance, and a higher level needs an argument.** 0.12 grew one reasonable rule at a time, so the policy should cover additions too.

Together, that could read:

> **Give each instruction the authority it needs, and no more.**
>
> - **Essential responsibilities** are results the project cannot do without. They are mandatory, and only the owner makes an exception. Leave the way to reach them to the other levels.
> - **Plain instructions** give the way that is clearly better in nearly every case. A lapse is not critical, because review or later work can still find and repair it. An agent departs from one when the case calls for it, and says so.
> - **Guidance** offers approaches, questions and examples that do not fit every task. The agent chooses how to use them.
>
> How to decide, argue or record a design takes many shapes, so teach it mostly as guidance. Start a new instruction there, and argue for any higher level. When everything is an absolute order, each addition has to be fitted around the others, and minor instructions weigh as much as vital ones.

I would put this in our principles by rewriting "Teach the method and leave the choice", which already covers part of it. A second principle beside it would overlap. Adopting projects don't receive our principles, so Author would carry the policy for their instructions, and AGENTS.md would have the short table for readers.

Two points I'd like your view on:

- **Q1779. What did you mean by "exceptional circumstances"?** Suppose you are away and an essential responsibility cannot be met, for example because no reviewer can be launched. I would have the agent stop before the merge and wait for you, rather than judge the exception itself. Is there a case where you would want it to go ahead?
- **Q1780. Is point 5 too strong?** It protects against another 0.12. But agents skip advice, so a useful instruction could start too weak and stay unnoticed. The alternative is to choose the level afresh each time, with no default. I lean towards the default, because we have already seen rules pile up, while a skipped piece of advice can be raised once we notice it.

[L48852 owner 2026-12-29 16:33]
1776 yes I think that is right
1777 the plain instructions are supposed to bring better quality of work overall. The judgement of reviewers is done on the outputs, never on the process. A lapse in following an instructions, for instance about not shaping design records as ledger of changes, is detected from what is written down in the record. Whether the agent followed or not such instructions is not an issue, only the quality of result is. This is for plain instructions.
For essential responsibilities, owner stays the only one able to accept a deviation, the agent is expected to report to owner if something makes following them excessively hard, detrimental to work, or plainly impossible. And owner decides what to do .

[L48855 agent 2026-12-29 16:33]
That settles it, and it's simpler than what I proposed. If the result is good, a skipped plain instruction doesn't matter. If it's bad, the reviewer finds the defect itself. So I'm dropping the idea of having the transcript reviewer look for lapses. It also answers Q1779: the agent reports the obstacle, and you decide.

I'll start writing this on a branch, and nothing gets merged before you have read it.

[L48908 owner-queued 2026-12-29 16:34]
I think this is the main distinction we lacked in v0.12: when the process is itself important, versus when the result only is.

[L48945 agent 2026-12-29 16:37]
Your distinction now opens the policy, because it tells an author which level to choose:

> Ask first whether the process itself matters, or only its result.

- **The process matters** when it gives something the result can't show or replace. An independent reader sees what the author can't. When you take part in a design, you understand it. Asking before a publication respects who decides. A good result doesn't make up for skipping any of these.
- **Only the result matters** for most methods. If a design record is clear, nobody needs to know which page its author followed. If it isn't, its reader finds that out.

It also settles my worry about lapses that nobody would notice. If one would be costly and leaves no sign in the result, the process does matter. That step then needs a tool that shows the lapse, or it becomes essential.

**One limit:** some essential responsibilities are about a result, such as preserving what future contributors will need. So the first level covers "a process that matters in itself, or a result the project cannot do without".

The branch `instruction-authority` is written and all gates pass. It changes:
- **AGENTS.md:** the table you agreed to. I added your own instructions to the row that binds, and a sentence saying the agent reports an essential responsibility it can't reasonably meet, and you decide.
- **Principle:** "Teach the method and leave the choice" is now "Give each instruction the authority it needs, and no more".
- **Author:** the same policy, for people who write instructions in other projects.
- **Reviewer roles:** they judge the result. A skipped plain instruction is no longer a finding in itself.

Three reviewers are reading it now, for the instructions, the project record and the principle. A fourth will then compare the result with this discussion. After that I'll tell you what changed and give you the pages to read before any merge.

You haven't answered two of my earlier questions, so for now the branch follows my proposals:
- **Q1778:** we do this now, before the Design discussion.
- **Q1780:** a new instruction starts as guidance and needs an argument for more. That agents keep skipping it counts as an argument.

Tell me if you see either differently.

[L48971 agent 2026-12-29 16:39]
The reviewer of the principle has finished. It finds the core faithful to what you said, but three of my additions need work:

- **Lapses nobody would notice:** "Make the step essential" goes too far. It would turn even "save the output of a failure" into an essential responsibility and pull us back towards 0.12. I told you this question was settled, and it isn't.
- **Project rules in AGENTS.md:** my table says only a requirement "stated as mandatory" binds. Many binding rules are plain sentences, such as "Nobody rewrites main", so an agent could now take them as open to judgement.
- **"A new instruction starts as guidance":** the principle states this as settled, but you haven't answered Q1780. It could also mean two things: consider guidance first, or publish it as guidance and promote it later. I meant the first.

I'll wait for the other two reviewers before repairing anything, so that I can weigh all the findings together.

[L48983 agent 2026-12-29 16:39]
The instructions reviewer independently found the same two main problems: project rules now bind less, and "make the step essential" promotes too much. They also found that Author never says how to write an instruction that binds, and that the reviewer roles leave out project requirements and your own instructions. I'll repair all of this together once the project record review is in.

[L48997 agent 2026-12-29 16:40]
All three reviews are in, and they agree. I'm making the repairs now, including one the record reviewer added: the text said you want reviewers to judge only the result, without your limit that this is for plain instructions.

[L49018 agent 2026-12-29 16:42]
The repairs are pushed and all 9 gates pass. The last reviewer is now comparing the result with our discussion.

[L49027 agent 2026-12-29 16:42]
The repaired policy is on the branch, and the last reviewer is still reading. Once they finish, I'll send you the pages with a list of what changed and ask about the merge. You can wait for that before reading anything.

[L49034 owner 2026-12-29 16:43]
1778 and 1780 agreed

[L49040 agent 2026-12-29 16:43]
Thanks, both are settled: we do this now, before the Design discussion, and a new instruction starts as guidance unless there's an argument for more.

After the reviews I made the second one more precise, since it could be read in two ways. The text now says: "Ask of a new instruction whether guidance would do, and argue for any higher level." So an author can still give an instruction a higher level from the start if the argument is there. It doesn't have to be published as guidance first and promoted later.

I'm now only waiting for the last reviewer. Then I'll send you the page links with what changed.

[L49055 agent 2026-12-29 16:45]
The last reviewer finds the core faithful to what you said, and asks for a few small repairs. The most important: your diagnosis of 0.12 had dropped out of the record during my repairs, while an older sentence still blames how agents read our rules. I'm fixing that and the rest.

[L49066 agent 2026-12-29 16:45]
One sentence I just wrote gives your wish as the reason that "Look for improvements" is essential. I have no source for that, so I'm replacing it with what we actually know.

[L49072 agent 2026-12-29 16:46]
The policy is ready for you to read. Four reviewers examined it and I repaired what they found. All 9 gates pass, but nobody else has read the last repairs, and nobody has tried how agents behave with the new table.

**Pages to read**
- [AGENTS.md](https://github.com/teoboutin/knowledge-architect/blob/instruction-authority/AGENTS.md#essential-responsibilities): the table after the nine responsibilities
- [Author](https://github.com/teoboutin/knowledge-architect/blob/instruction-authority/.knowledge-architect/handbook/methods/author.md#which-authority-does-the-instruction-need): "Which authority does the instruction need?"
- [Principles](https://github.com/teoboutin/knowledge-architect/blob/instruction-authority/docs/principles.md): "Give each instruction the authority it needs, and no more"

**A correction**

I told you that a costly lapse nobody would notice makes a step essential. That was wrong: it would make most steps essential, as in 0.12. The text now asks for a second reader or a tool in that case.

**What you haven't seen yet**
- **The table's first row covers more than you agreed to.** It now also includes a permission the agent must get from you, and rules that keep someone's work from being lost. An agent that can't tell whether a project rule binds keeps to it or asks.
- **Rules in your other projects will bind less after the upgrade.** Until now, any requirement of the project was said to bind. A bare imperative now counts as a plain instruction. To make one bind, say that it is mandatory or that only the owner can allow an exception. The changelog explains this.
- **Reviewers still report anything binding that was not met**, even if the result looks right. Your "judge only the result" applies to plain instructions, as you said.
- **One worktree per task is listed as essential.** That is my choice, because one exception can harm the other sessions.
- **"Look for improvements" fits none of the reasons for an essential responsibility.** I left it where it is and recorded that nobody has examined its level.

**A risk until the Design discussion:** agents are now told to follow the imperatives in Design and the references, and some of those were only meant as suggestions. For Design that is the opposite of what you want, so watch for agents being too rigid in design sessions. I recommend making Design the next piece of work.

Contribute is merged. Its Windows run hasn't finished yet.

**Q1781. May I merge `instruction-authority` into main?**

[L49084 agent 2026-12-29 16:48]
The Windows run for Contribute passed, so that page is finished.

**Q1781. May I merge `instruction-authority` into main?**

[L49086 owner 2026-12-29 18:30]
1781 yes, you can merge
