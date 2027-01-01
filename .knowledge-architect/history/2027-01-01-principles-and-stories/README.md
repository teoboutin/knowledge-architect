# How to write a principle, and why stories are no reasons · 1 January 2027

The discussion with the owner from Q1840 to Q1845. It led to general reasons in place of stories in the handbook and in our principles, to a page on
writing a principle or an operating assumption, and to five principles that became ordinary parts of their subjects.
It begins with the list of stories that an investigator had found, and ends with what the owner ruled and what they were told was built.

Two statements of the agent in it were wrong. Author did already have the three cases that the last message calls a hidden gap, in another table. The real gap was that the handbook taught where knowledge gets lost
only for instructions. And three of the four new principles that it counts here were retired by this work.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`, then cut by hand. Tool calls, short progress messages and the reports of
subagents are left out. L numbers locate the native lines. `[...]` marks what concerns another project.

[L52137 agent 2027-01-01 00:37]
An investigator read all 54 source files of the handbook and found 20 stories used as reasons, half of them in "Recover knowledge". I checked its proposals against the texts and agree with them. I haven't changed any text yet.

**Replace with a general reason (10)**

| Page | The story now | What it would say |
| --- | --- | --- |
| Author, on firm rules | "We required a review of everything... We do not know why it did." | "They know the words of the rule and not where it was meant to stop. If a rule says that every change is reviewed, the repair of a finding is a change too, and so is the repair of that repair." |
| Recover, closed issues | Two paragraphs on an old issue about splitting files | "An issue can close because its proposed remedies no longer apply, while the problem it describes remains. So a closed issue does not tell you that the problem is gone, nor which remedy anyone favoured." |
| Recover, expired arguments | Two paragraphs on a trial about attaching collections | "A later change can remove the fact that ruled out an alternative. The discussion still says that the alternative is impossible." |
| Recover, tests | "Six of our tests compared a workflow with a copy of itself..." | "A test that compares a file with a copy of itself passes when something is missing from both." |
| Recover, short quotations | "We once cut the words 'under adversarial conditions'..." | "If a condition was cut, the quotation can allow more than the owner did." |
| Recover, finding a discussion | "In one of our own searches we..." | "Such a request need not name the incident or the choice, so a search for those can miss it." |
| Recover, invented reasons | How the worktree pool got its name | The same case in general terms: you name a tool without a reason, the agent supplies one, and the record presents it as yours. |
| Recover, redirected citations | "A script did this in 27 files..." | "That shows that the new text exists, and not that it says what the citing passage took from the old one." |
| Habits, where to say a rule | "In 103 of 126 sessions..." | "Whoever read a rule hours earlier may not think of it when the moment comes. Repeating it then helps, and agents can still slip." |
| Gather by subject | "We gathered four of our methods..." | "Each rewrite can lose something, even when every sentence survives." |

**Remove, since a general reason already stands beside it (6)**
- **Review:** "four of six readers of a 66-file change". It also suggested more than the trial showed.
- **Recover:** the 156 backups, and the two entries that "looked equally empty".
- **Setup:** "Our own older instructions led to this."
- **Habits:** "Earlier instructions of ours did this", and "In one study it helped in some cases".

**Keep (4),** because the facts themselves tell the reader something:
- which of our versions caused invented reasons, which you required for migrating projects
- how far to trust the table of habits
- the study whose wording is the advice itself
- what the Codex sandbox allowed in a trial, to which I'd add the version

Four of these events aren't in the project record today, so I'd save them there before taking them out of the pages.

**Q1840. May I make these changes?**

**Q1841. Should `docs/principles.md` follow the same rule?** Every agent of this repository reads it in full, and it holds a few such stories, for example "233 of the 491 tests of their crate failed". It's generated from the designs, where stories do belong. I'd move each story out of the principle and into the design around it. The record keeps it, and agents no longer read it at every start. This only concerns our own project.

[L52138 owner 2027-01-01 09:50]
1840 yes
1841 for these I think it is a bit less critical because the context is overall clearer, since it is the context of the current project. But yes, overall I believe this has little purpose, especially in the text that is marked as principle and that every session reads. The instance can be kept in a detailed form in another heading of the subject holding the principle, beside the principle itself. Overall principles are pretty much agent instructions customized for the project, and stored in a design register which holds the full reasoning behind it, so they have to follow the same authoring methods and rules I believe. 
Maybe we are not providing enough guidance and instructions about how to write a principle, and how to review one,  to target projects btw

[L52141 agent 2027-01-01 09:50]
Agreed on both. I'll make the changes, and look at what we actually teach about writing and reviewing a principle, so I can answer your last point with facts.

[L52208 agent 2027-01-01 09:53]
**Your changes from Q1840 and Q1841 are made** on `stories-as-reasons`. They're pushed and the gates pass, but nobody has reviewed them yet.

- **Pages:** the ten stories are replaced and the six are removed. The events that only stood there are now in the record.
- **Principles:** 7 of our 19 held a story, a count or your words as proof. Those now stand under a heading of their own in the same subject, beside the principle. The Codex example that we kept now names its version.
- **Correction to come:** the changelog says "fourteen reasons", and it's sixteen. I'll fix that with the next commit.

**You're right that we give too little guidance on principles**
- **Writing one:** we teach goals over most of a long reference, and principles in about 20 lines of it. Those lines say a principle should tell when to act, how and why, and should be tried on a second case. They don't say that every session reads it, or what to leave out.
- **Reviewing one:** the foundations reviewer is sent for a changed principle, but its four checks are really about goals.
- [... on another project]

I agree that a principle is an instruction, with one difference from a method: it guides a judgement and seldom gives steps. So here is my proposal, as a short design discussion.

**Q1842. Should we teach this about writing a principle?** It would be a section in Foundations, with a pointer from Record where a principle gets proposed.

| In the principle, which every session reads | Beside it, in the same subject |
| --- | --- |
| When it applies | The cases and counts behind it |
| What to do or ask then | Who proposed it, and your words |
| Why, in general terms | The alternatives that lost |
| Where it stops, and what can outweigh it | What was tried, and its limits |

It would follow Author's rules, with two tests before adding one:
- **Would sessions decide differently without it?** Every session pays for reading it.
- **Can someone use it who reads nothing else of the subject?**

**Operating assumptions are different.** They state a condition, and a reader has to know where it comes from to trust it. So the source stays inside, in a few words.

**Q1843. Who should review a new or changed principle?**
- **I propose** a fifth check for the foundations reviewer, used when a principle or an assumption changes: does it tell when, what, why and where it stops, and does it carry anything that belongs beside it?
- **The other way** is to send the instructions reviewer as well, since a principle reaches every agent. That's an extra agent each time, mostly for the same questions.
- **One thing to settle with it:** our table in Review already sends the instructions reviewer when "instructions an agent receives" change. It would have to say that the foundations reviewer covers principles.

**If you agree, this can also close the discussion.** I'd build it on this branch, without a plan, and have it reviewed together with the stories. I'd also try the new section on our longest principle, the one on the three levels of authority: it's about 4 KB, and much of it repeats Author.

[L52215 owner 2027-01-01 09:58]
1842 overall agreed, but I'm not sure why we consider principles as related to goals/foundations.
From my observations, a principle coming out of a design discussion, or being reworded from one, is a fairly frequent happening. While goals rarely need to be touched. I'd consider splitting the reference. Record would keep texts about identifying one from the design.

1843 this waits on the above for now

[L52218 agent 2027-01-01 09:58]
Good question, and one I can check. I'll count how often goals and principles actually change, and look up why they were put together.

[L52239 agent 2027-01-01 09:59]
Your observation holds, so I'd go further than my first proposal.

**What I checked**

| Since 24 December | Principles | Goals |
| --- | --- | --- |
| Knowledge-architect | 4 new, 20 rewordings | 3 commits touched the file |
| [... another project] | | |

These are rough counts from the Git history.

**I found no argued reason in the record for teaching them together.** It argues the opposite: only you can change a goal, while a principle is revised "under the project's ordinary design authority", like any design. The only link is that turning a goal into a principle changes who may revise it. That's one sentence on the goals page.

**Q1844. Should we split the reference this way?**

| Page | Holds |
| --- | --- |
| **Foundations** | Goals only: finding the purpose, wording a goal, examining the goals together |
| **A new reference on principles and assumptions** | What goes in and what stays beside it, Author's rules for it, the two tests before adding one, how to limit it, reword it or retire it |
| **Record and Design** | Recognising one. Design already says to try a reason on another decision, and Record says where it goes. Both would point to the new page at the moment someone writes one. |

- **Why:** someone who words a principle after a design discussion would open one short page, not a long one about goals.
- **Cost:** one more reference in the list every session receives, and three paragraphs to move.
- **The other way:** put it all in Record. That page is 350 bytes from its size limit, and most of its readers aren't writing a principle.
- **Assumptions** would go with principles, since both are declared in a design subject and read in full by every session. The page would say where they differ: an assumption keeps its source inside.

**Q1845, in place of Q1843. Should the project record reviewer check principles, and the foundations reviewer only goals?** Your point changes my answer here too:
- **Why:** a principle is part of a design subject, and nearly all work already gets the record reviewer. Sending the foundations reviewer for something this frequent costs an extra agent each time, with checks meant for goals.
- **How:** the check "How entries are written" gets one more point. For a new or reworded principle, open the new page, then ask: does it say when, what, why and where it stops, and does it hold a story, a quotation or a count that belongs beside it?
- **Nothing gets lost:** whether a principle conflicts with a goal or another principle is already the "Contradictions" check.
- **The foundations reviewer** stays for goals, and for starting a project or changing its direction.

**If you agree to both, I propose to close the discussion** and build it on this branch, together with the stories. I'd try the page on our longest principle first and show you the result before the merge.

[L52246 owner 2027-01-01 10:03]
About the principle repeating authority: I think we had an observation, between 0.12 and 0.13, about the fact that our authoring and recording methodologies should avoid being made as principles, because it is delivered in another way to target projects, through the handbook. And we want to place the development conditions of knowledge architect closer to a target project.
So these methods are ordinary subjects with no principles, that explain the contents of our methods, and agents here receive it from the methods at the start of a session. Agents still receive more reasoning about the methods here due to our own record, but we can't do more about this.

1844 agreed
1845 agreed

[L52249 agent 2027-01-01 10:03]
Agreed on both. I'll look up that observation first, then check which of our 19 principles repeat what the handbook already teaches.

[L52322 agent 2027-01-01 10:07]
Your recollection was right, and the rule was already in our record. We had broken it with five principles, and one of them was hiding a gap from your other projects.

**Principles that repeated our own methods**

These five are now ordinary parts of their design subjects:

| No longer a principle | Where agents get it |
| --- | --- |
| Give each instruction the authority it needs | Author |
| Ask whether an agent would think of it | Author |
| Put quality before a rigid rule | AGENTS.md |
| Past use does not always tell you about future use | Design |
| Trace where knowledge was lost | Author, and the assessment reference |

- **The hidden gap:** the first one named three cases for an essential responsibility that Author didn't: the mistake can't be undone, the choice is yours, or one exception would harm the others. Our agents knew them and adopters didn't. They're in Author now.
- **14 principles remain,** and what every session reads here goes from 35.7 KB to about 23 KB.

**What else is built**
- **The new page:** "Write a principle or an operating assumption", about 5 KB. It has one rule from your message that we hadn't discussed: advice the handbook already gives doesn't become a principle, in any project.
- **Foundations** is about goals alone, and its reviewer is sent only for those. The project record reviewer checks principles.
- **Record and Design** point to the new page at the moment someone would write a principle.

**One thing to check on that page:** it says agents may revise a principle without your ruling, but should tell you, since it changes how every later session decides. The first half is what we had. Telling you is my addition.

The gates pass, and two reviewers are now at work, for the instructions and for the record. After their repairs comes the transcript reviewer, and then I'll ask you about the merge. You can read the page meanwhile.
