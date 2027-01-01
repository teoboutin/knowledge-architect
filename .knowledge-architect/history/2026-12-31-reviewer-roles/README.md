# How to write the role of a reviewer · 31 December 2026

The design discussion with the owner from Q1821 to Q1833, which led to the three levels in the roles of reviewers and to what a caller leaves out of an assignment.
It runs from the message that opened it to the one that closed it. Q1834 to Q1836 follow, which the owner ruled on after the close. The working document of the discussion
was not kept, since the record holds what it settled.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`, then cut by hand. Tool calls and the reports of
subagents are left out. L numbers locate the native lines. `<project>` is the directory of this repository.

[L51114 owner 2026-12-31 17:26]
I wanted to discuss a deeper Clean up of roles the same way we did to methods earlier:
- make sure their briefs are readable throughout, no dispersed instructions 
- and apply the three levels of instructions we settled on. In particular this is fairly important for reviewers, I think whe lack of this three level distinction was quite a problem there, since we had the need for reviewers to both check some strict aspects of the work and record quality, but also freely explore for mistakes that we can't pinpoint as likely before the work itself.
I think we can declare a clear policy about how to write a reviewer role, with three levels of instructions, similar to how we write methods basically.
- essential stays more about the process: investigate and verify thoroughly, write to a report with detailed informations, what we already have basically I think.
- plain orders to check given aspects of the work, that are important to be respected, I think mostly of the record here, the way entries are written and citation used for instance, or for transcript reviews what to write.
- then guidance and recommendations on what and how to examine more in depth.

[L51117 agent 2026-12-31 17:27]
I'll read the role files and what the record says about them before I answer.

[L51225 agent 2026-12-31 17:28]
The discussion on subagent roles is open. The question is how a reviewer's role should be written, so that some checks are always done and the reader still explores freely.

I've read all twelve role texts and what the record says about them. Two investigators are now reading real reviews, and I'll wait for them before proposing the policy.

**What I found in the texts**

- **No role says which of its sentences bind.** AGENTS.md explains the three levels, and reviewers receive it. The roles themselves never mark one level from another.
- **The project record role is the clearest case.** It has 4 ordered reading steps, a table of 9 concerns, 6 questions and a list of about 9 on structure. Only the wording hints at their weight: "do this first", "look for each one", "choose where", "questions to try".
- **Instructions are spread out.** For example, what to put in the report appears in five or more places: the role's own sections, "Did you start fresh?", "What would acting on it cost?", "What to return" and "Deliver your report". Safety rules for experiments are given twice, once in the review part and once in "While you work".
- **The shared part is as long as many roles.** It is about 7.6 KB, while the cold reader's own text is 0.8 KB and the general reviewer's 1.3 KB.

**What a solution must achieve** (please correct this)

1. A reviewer can see at the start what it must do, what it should check each time and what is only there to help.
2. The checks we care about are done every time, above all on the record and on the transcript.
3. The reader still looks for mistakes nobody could have listed, and doesn't stop when the list is done.
4. Each subject has one place in the role.
5. Reviews don't go back to filling a report from a list, as in 0.12.

**Where I agree, and where I have a doubt**

I agree with three levels, and with the essential ones being mostly about the process. The design already says that a process is essential when the result can't show whether it happened, and a review is exactly that: a report with no findings looks the same whether or not anyone looked.

My doubt is about aims 2 and 3 together. A list of plain orders can become the whole review, because finishing it feels like finishing the work. Our design record already warns of this: a long list "can end the search instead of starting it". If the real runs show it, exploring may itself have to be an essential responsibility, with the ways to explore left as guidance. The investigators are checking this by tracing whether the useful findings came from a listed check or from free exploring.

**Q1821. Which mistakes have you seen reviewers miss, or which useless findings have you seen them return, that made you want this change?** You've read many more reviews across your projects than I can see from here. A rough impression is enough.

**Next:** the policy and the shared part, then the project record and transcript roles, then the others.

[L51265 agent 2026-12-31 17:34]
The first investigator, on 20 of the 103 project record reviews, is back. I'll put the full case together when the second one reports, but one result already changes what I told you. **My worry that a list becomes the whole review isn't confirmed here.** No report in the sample walked through the role's lists, and the agent saw no invented findings.

It also found a different problem: some of the checks the role asks for are rarely done as written, and the reports don't say they were skipped. For example, only 5 of 18 readers opened a goal when checking for contradictions. That supports your idea of plain orders for those checks.

Almost all of these runs were launched by one session, so they may not reflect how reviews go in your other projects. That's why Q1821 still matters.

[L51279 agent 2026-12-31 17:34]
I'll check the claims that would decide the design against the transcripts before I use them.

[L51299 agent 2026-12-31 17:35]
**`reasons-for-costly-orders` is merged (PR 340).** The Windows run hasn't finished yet.

Both investigators are back. Together they counted things across 284 reviews and read 41 closely. I re-ran three of their counts: two matched, and one didn't hold up (last bullet).

**What it says about your idea**
- **General orders get dropped without a word.** "Read the methods that govern the work" is in every role, but only 6 of 81 correctness reviewers opened Implement, and 30 of 47 instructions reviewers opened Author.
- **Concrete orders and demands on the report get done.** Once the role asked what acting on a finding would cost, correctness reports that covered it unprompted went from 3 of 17 to 13 of 13.
- **Exploring gives few findings, but valuable ones.** Only 14 of about 200 came from something neither the role nor the assignment named. One was the archived discussion that vanished when a reader tried our documented workflow. Most came from trying the real thing or from searching every place of one kind.
- **Nobody fills in a list row by row today.** That could change if we turn questions into orders.
- **Limits:** nearly all these reviews were launched by this session, with long assignments. They can't show what reviewers missed.
- **Correction:** I told you that few record readers opened a goal (5 of 18). A looser count finds a goal named in the commands of 50 of 103 runs, so I don't rely on that.

**Q1822. Should every reviewer role have this shape?**

    What you are here to find           two or three sentences
    Essential responsibilities          the same for every reviewer
    Start here                          reading order, where it matters
    Check each time                     plain orders, about six at most
    Where to look further               guidance: questions, techniques, examples
    Your report                         everything about the report, in one place
    Working safely                      everything about slots, Git and processes

- **Why:** the reader sees the weight of each part from its heading, and each subject has one place. The policy itself would go in Author.
- **A check has to earn its place:** it's concrete, right for nearly every review of that kind, and easy to skip unnoticed. It names the page to judge by, such as Record for how entries are written.
- **Cost:** all eleven reviewer roles are rewritten. Some have few real checks, such as the cold reader, and theirs would stay short.
- **Strongest other way:** only mark the levels in today's texts. That's much cheaper, but the instructions stay scattered.

**Q1823. Are these the right essential responsibilities for a reviewer?**
1. Start without the conversation that produced the work.
2. Examine the work itself, and don't rely on what its author says about it.
3. Look beyond the checks and the assignment for what nobody named.
4. Try to disprove each finding before you report it.
5. Return every finding you established, with what acting on it would cost.
6. Say what you examined, and what you couldn't.
7. Leave everyone else's work untouched.

I differ from you on the third. You put exploring under guidance. I'd make it essential that it happens, and leave how to do it as guidance. Agents tend to treat advice as optional, and a list of orders makes it easier to stop at its end. Against this, today's readers do explore without being told to.

**Q1824. Should the report have one line for each check?** For example: "Open issues: read the 14 on this component, none became false." A skipped check would then show, which it doesn't today. The risk is a return to filling in forms as in 0.12, so only the few checks would get a line, never the guidance. The lighter way is to name only the checks that were skipped, but a reader who forgot one won't name it.

**This would change** the design of the reviewer roles, which now says to offer examples as choices. That would still hold for the guidance, but no longer for the checks.

Q1821 is still open: what have you seen reviewers miss, or return for nothing, in your other projects? It's the part I can't see from here.

**Next:** the checks for the project record and transcript roles, then the other roles, then what the caller should still write in an assignment.

[L51313 agent 2026-12-31 17:44]
The Windows run for `reasons-for-costly-orders` passed, so that piece is finished.

The discussion on reviewer roles is waiting for you, with Q1821 to Q1824 open.

[L51315 owner 2026-12-31 18:02]
Q1821 I'm not the one receiving these review reports, agents working in my projects are, so I can't answer that.
I'd just call it good practice to make the task to perform as clear as possible.
I don't think the list itself is a problem if we make it clear that after having fulfilled it, they are expected to look further, for correctness of meaning, direction and implementation, and not just at the structural requirements that are mostly about shape of the work.

In particular a out this question, it is hard or even not possible to notice that "something was missed" by the review, this can only happen later on, by further review and investigations noticing preexisting errors. Around v0.11 to v0.12, I think several discussions had been held, around retrospective report handling, related to what we can conclude from review findings.

Q1822 yes I think that is a good shape
Q1823 yes. Agreed on your push back, exploration is an essential responsibility, how to do it is the guidance part I would say.

Q1824 a bit doubtful about this one. But overall I guess we can't really measure whether reviewers follow these instructions properly if we don't ask to leave a small trace this way. So I lean for it, with the limits properly stated so it does not devolve.

[L51318 agent 2026-12-31 18:02]
Q1822 and Q1823 are settled, and so is Q1824, with limits to spell out. Before the next round I'll look for those earlier discussions on what review findings can tell us.

[L51355 agent 2026-12-31 18:03]
I found them, and they settle how to read the new report lines. From the second round on we keep a working document, so I'll start its branch before I answer.

[L51369 agent 2026-12-31 18:04]
Settled: the shape of a role (Q1822), the seven essential responsibilities with exploration among them (Q1823), and one line in the report for each check, within limits (Q1824). These notes are on a new branch, `reviewer-roles`. No role has been changed yet.

**You're right about Q1821, and I shouldn't have asked it that way.** I found the discussion you mean. On 30 November you said that watching lapses "can only ever report lapses that were caught at review time in any case, which is biased data of little use". This limits what the new lines can tell us:
- **They can show** that a reader says it made a check, and which ones it left out.
- **They can't show** that the review was good, or what it missed. We shouldn't count them or compare reviews with them.

**Q1825. Are these the right limits for the lines?** The shared part of every reviewer role would say:

> **After your findings, give each check one line:** what you looked at, and what came out. If you left a check out, say so and why.
>
>     Open issues: read the 14 titles of this component, opened 3. None became false.
>     Lost conditions: not done, the change moves no text.
>
> "Nothing found" is a good result, so never look for a finding to fill a line. The section on where to look further gets no lines.
>
> **The checks are mostly about the shape of the work. When they are done, the review is not.** Go on to ask whether the work means what it should, goes in the right direction and is built well.

The last paragraph is your point, and it would stand right after the checks.

**Q1826. Are these the right checks for the project record role?** It would start with today's reading order: the result before the diff. Then come six checks, each judged by the Record method:

| Check | What the reader does |
| --- | --- |
| How entries are written | Do they explain the present state, sit in the right place, and use citations and tags as Record says? |
| Reasons | Take the owner out of each reason. Is one left? Does it cover what was added? Does each fact about users have a source? |
| True statements | Open the source, or run the count or search again. |
| Lost conditions | Put old and new side by side wherever text was moved or shortened. |
| Contradictions | Name the designs and goals of the area that were compared with the work. |
| Open issues | Read the titles, and open those about what changed. |

**Where to look further** would keep the rest as guidance: what became false outside the edits, whether a newcomer would find the explanation, whether the structure misleads, and what knowledge has no home.

- **Why these six:** they gather today's six questions and the parts that overlap them. Most answer a habit in our register that leaves no sign in a text that reads well.
- **My doubt:** "Contradictions" is about meaning more than shape. I'd still order it, because the author can't notice it and nobody else is asked.

**Q1827. Are these the right checks for the transcript role?** It would start with the exchange, before the diff and any report. Only about 15 of the 42 runs we could place did that.

| Check | What the reader does |
| --- | --- |
| Agreements | For each "the owner agreed", find what they had been told by then. |
| Doubts and conditions | Do "I think" and "only if" survive in the result? |
| Requests | Was each request of the owner carried out or answered? |
| Reports | Did every point of a reviewer or investigator get an answer? |
| Claims of completion | Trace "tested", "reviewed" and "done" to their evidence. |
| Knowledge | What did the exchange establish that would be lost with it? |

**Where to look further** would gain something new: try what the owner was told, for real. In the seven transcript reviews read closely, three of the five findings that didn't come from the assignment came from a trial or a wide search, which the role never suggests.

**Next:** checks for the other roles, several of which need only two or three. Then what the caller still writes in an assignment, since today it decides most of what gets looked at.

[L51371 owner 2026-12-31 18:14]
1825 to 1827 agreed, those checks are what matter most to me, and I think they cover pretty much every thing we can anticipate as likely to be wrong and for which we can name the mistake before hand, which I think is the clearer condition for something to belong in those named review checks, instead of my earlier "mostly about shape of the result". It is "the likely mistake we anticipate", and the reviewer must check what could not be anticipated, which is probably related to the "meaning" of what was written and implementated, because that changes a lot depending on project and task.

[L51374 agent 2026-12-31 18:14]
Your criterion is clearer than "shape", so I'll record it before the next round.

[L51384 agent 2026-12-31 18:15]
Q1825 to Q1827 are settled, with your criterion: **a check is for a likely mistake we can name beforehand, and the rest of the review looks for what nobody could anticipate.** It also settles my doubt about "Contradictions". That check is about meaning, but the mistake is common and we can name it. So the paragraph that follows the checks becomes:

> **The checks cover the mistakes we could name beforehand. When they are done, the review is not.** Go on to look for what nobody could anticipate. It usually lies in what this work means and does, so it's different each time.

**Q1828. Should we add one condition: that the reader can say what they looked at?** "The design may be too complex" is a likely mistake we can name, but a reader can only give an opinion on it. As a check it would produce a line that says nothing, so I'd leave such points in the guidance. The criterion also needs a brake, since our register of agent habits already names 26 mistakes and each could ask for a check. "Likely" should mean that we've seen it happen, or have a good reason to expect it in most work of that kind.

**Q1829. Are these the right checks for the other roles?** I applied the criterion to today's texts and to the register. These lists are my judgement, since few of these mistakes have been counted.

| Role | Starts with | Checks |
| --- | --- | --- |
| **Correctness** | What a caller can rely on | <ul><li>Would a test fail if the behaviour broke?</li><li>Does the expected value come from somewhere other than the code?</li><li>What is left after an error, and can the caller recover?</li><li>Can another path reach the same state and skip the new rule?</li><li>Is there a guard or an old form that nobody needs?</li></ul> |
| **Fitness for purpose** | One real use, followed to its end | <ul><li>Does each promise in the docs, help and changelog still hold?</li><li>Do the goals it touches still hold?</li><li>What did the replaced thing do for its users?</li></ul> |
| **Architecture** | One operation, followed through the code | <ul><li>Is a decision mixed with files or processes?</li><li>Does the same rule stand in two places?</li><li>Was code added to a file only because it was open?</li><li>Do the types allow a state that makes no sense?</li></ul> |
| **Agent instructions** | What actually reaches the reader | <ul><li>Does it arrive before the moment it's needed?</li><li>Can its level be misread, as advice or as an order?</li><li>Was a condition or a permission lost?</li><li>Does it contradict another instruction for the same choice?</li><li>Where would following it too far do harm?</li><li>Does a costly order show what it's worth?</li></ul> |
| **Foundations** | The owner's own words | <ul><li>Was a purpose lost or weakened?</li><li>Was a solution written as a requirement?</li><li>Did a doubt of the owner disappear?</li><li>Did a changed introduction alter the goals below it?</li></ul> |
| **Spec-first** | The source, before our reading of it | <ul><li>Is a requirement missing?</li><li>Is a departure not declared?</li><li>Is one possible reading presented as the only one?</li></ul> |
| **Cold reader** | The document alone | <ul><li>What did you have to guess?</li><li>Which pointer couldn't you follow?</li><li>How would you know that you succeeded?</li></ul> |

The **general reviewer** would have none of its own. When it stands in for the specialists on a very small change, it uses the checks of the project record role, and of any other role whose question it was given.

**Q1830. Should callers stop repeating the checks in the assignment?** Today the assignment decides most of what gets looked at. In the 41 reviews read closely, readers mostly answered what the caller had asked.
- **I propose** that the caller writes only what the role can't know: the revision and paths, what the work is for, where a mistake would cost most, and questions special to this work. It also names `report.md`, because a rule of Claude Code against report files otherwise wins.
- **Why:** callers in your other projects may write much shorter assignments than mine, so a role has to work without help. A check that is repeated only sometimes also looks optional when it's missing.
- **The case against:** the reading order was followed in 9 of 10 reviews when the assignment repeated it, and fully in neither of the 2 where only the role asked. Two is very few, and the order will now stand first in the role. The new lines will show whether readers follow it.

**Next, probably the last round:** the investigator's role, the safety rules that stand twice, and whether to try the new roles on work with planted mistakes before we merge.

[L51386 owner 2026-12-31 18:19]
1828 to 1830 agreed, go on with the last round
1830 yes tbh it was a significant issue we had introduced earlier by creating the conditions for reviews depending on questions raised by the work, that were transmitted to the reviewers, since this amounts pretty much to the implementer deciding on what is likely to be wrong, which is were he is likely to be wrong about himself. However I think it also had the advantage of promoting more in depth review on the named questions, and overall I feel it led to more structural and fundamental findings of root causes behind bugs, and improvement of architecture. But I can't say for certain on this, so I'd lean to removing this for now and observe before reintroducing.

[L51389 agent 2026-12-31 18:19]
Agreed and noted. For the last round I'll check whether we can try the new roles on real past work whose defects we already know, which would tell us more than planted mistakes.

[L51402 agent 2026-12-31 18:20]
Q1828 to Q1830 are settled. This should be the last round, and it ends with a proposal to close.

**Q1831. Should the reader choose the questions to go deep on, in place of the caller?** Your point goes further than what I'd proposed: I had kept "questions special to this work" and "where a mistake would cost most" in the assignment. The author chooses both, so both should go.

The advantage you felt fits what the investigators saw. In the correctness, transcript and instructions reviews read closely, 55 of the 64 findings that mattered answered something the assignment asked, often through a case nobody had named. They can't show that the question caused the depth. But we can keep the depth without the author steering it:

> **After the checks, choose the two or three questions whose answer matters most for this work,** and follow each to the root. Say in the report which ones you chose and why.

- **What the caller still writes:** the revision and paths, what the work is for in a sentence or two, what the owner required, and `report.md`. Some readers also need material, such as the exchange for the transcript reader. A second look at a repair names the earlier finding.
- **What remains:** the author still picks which reviewers to send. That's limited because nearly all work gets the record and transcript readers, and any reader can name a question outside its own.
- **When to look again:** if reviews become shallow, or root causes stop appearing. We'd notice that only by impression.

**Q1832. Should the investigator get the same shape, without the checks?** Its caller has to name the question, so the argument above doesn't apply. It would get essential responsibilities, guidance on how to search, one section for the report and one for working safely. That last section would be shared by all twelve roles, so the rules on slots, Git and processes, which now stand in two places, would stand once.

**Q1833. Should we try the new roles on past work with known defects before the merge?** Three such commits are still in the repository, and what reviewers found in them is known:

| Past work | Known defect | Reader |
| --- | --- | --- |
| Worktree lock | `prune` could delete the only copy of a report | Correctness |
| History commands | Following our advice removed an archived discussion | Agent instructions |
| A wide rewrite of the record | Several reasons and limits lost | Project record |

- **I propose** one reader each, with the new role and the new short assignment. The usual reviewers of this branch would use the new roles too.
- **What it can show:** whether a role works without help from the assignment, whether the checks get their lines, and whether readers go on after them.
- **What it can't show:** how often anything is found. One reader each is too few, and missing the known defect wouldn't prove the role is worse.

**If you agree, I propose to close the discussion.**
- **Decided:** Q1822 to Q1830, plus the three above.
- **Dropped:** only marking the levels in today's texts, naming only the skipped checks, and questions from the caller.
- **Designs that change:** what a reviewer should know at the start, how perspectives are selected, and which safeguards the record reader holds. The first two now tell the caller to describe the risk or the problem.
- **Still open:** whether reviews lose depth, which I'd keep as an issue to watch, and Q1820 on old stories used as reasons, which comes after this.
- **How:** I'd build directly, without a separate plan, since the working document already holds everything. I'd do the policy in Author and the shared part first, then the project record role, and show you that one on GitHub before I write the others. It sets the pattern for the rest.

**Do you agree to Q1831 to Q1833, and to close the discussion so that I can build it this way?**

[L51409 owner 2026-12-31 18:21]
1831 to 1833 agreed, you can close the discussion

[L51412 agent 2026-12-31 18:21]
The discussion is closed. I'll build the policy, the shared part and the project record role now, and show you that role before I write the others.

The discussion was closed here. What follows are the later rulings of the owner, with the messages they answer and the results of the trials. Progress messages between them are left out.

[L51508 agent 2026-12-31 18:26]
The texts are complete. The project record role is rewritten and pushed, all 9 gates pass, and nobody else has reviewed it yet. It's the pattern for the other ten reviewer roles, so please read it before I write them:

**[The project record role on GitHub](https://github.com/teoboutin/knowledge-architect/blob/reviewer-roles/.knowledge-architect/handbook/roles/knowledge.md)**

It now runs in this order, and it's a little shorter than before (19.7 KB, was 21.1 KB):

| Part | Weight | Shared by every reviewer? |
| --- | --- | --- |
| What you are here to find | – | No |
| Essential responsibilities | Binding | Yes |
| Start here: the result before the diff | Order | No |
| Check each time: six checks | Order | Only the introduction, with the limits of the report lines |
| Where to look further | Ideas | The introduction and the general techniques |
| Your report | Order | Yes |
| Deliver your report, Working safely | Order | Yes, with the investigator too |

**What I decided while writing**
- **The report lines are explained before the checks, not after them.** At the end, the rule looked like part of the last check.
- **Reading the Record method is now step 1.** As a general order, "read the methods that govern the work" was mostly ignored.
- **Real use comes first among the ideas,** then searching every place of one kind, because that's where most of the unexpected findings came from.
- **Working safely says it once.** The rules on experiments and processes that stood in two places are merged, and each rule starts with what it's about.
- **The policy is split in two.** Author, which is close to its size limit, has the three levels and your criterion. The handbook page has the outline for projects that write their own reviewer role.

**In the project record,** I added a design that explains the three levels, with your criterion and your doubts about the report lines. I also added a finding on how reviewers use their roles, and an issue to watch whether reviews lose depth without the caller's questions.

**Still to do on this branch:** the other ten reviewer roles, the investigator's role, what Review tells callers to write, the trial on the three past works, and the reviews.

**Q1834. Does this role read the way you want, so that I can write the others on the same pattern?**

[L51510 owner 2026-12-31 19:36]
1834 yes, write the other roles on the same pattern.
Maybe get this one reviewed first

[L51527 agent 2026-12-31 19:37]
Q1834 is settled, and two readers are now at work on the new role:

- **The instructions reviewer** examines the role itself, the parts all reviewers will share, and the policy in Author.
- **A trial reader** uses the new role on an old commit that rewrote 66 files of the record and lost several reasons and limits. Its assignment is short and passes on no questions. I told it to look at nothing later than that commit, and it doesn't know this is a trial.

I'm holding the other ten roles until both report, because what they find may change the shared parts. I'll then tell you what they found, what I changed and what I declined, and go on with the others on the corrected pattern.

[L51695 agent 2026-12-31 19:47]
All the roles are now written on the pattern and pushed, and the gates pass. **The first trial of the pattern went well.**

**The trial**
- **Assignment:** a short one with no questions from me, on the old commit that rewrote 66 files of the record.
- **What it found:** the main known loss, your permission to merge without waiting for Windows, plus four similar ones. All of them have since been put back on main.
- **The form held.** Each of the six checks got one entry in the report, and it didn't turn into a filled-in form.
- **It went further.** It chose three questions of its own, and one led to a common cause: "the owner required" had been treated like "the owner agreed".
- **One slip:** it printed the commit message before reading the result. The role now names the command to avoid.
- **A limit:** it's a single reader. I also told you it didn't know this was a trial, but it did: Claude Code had copied your messages about the roles into its context.

**What's on the branch now**
- **All ten reviewer roles** have the three levels. The general reviewer has no checks of its own and borrows those of the roles it stands in for.
- **The investigator** has the same outline without checks.
- **The cold reader and the spec-first reader** must save their own view before they open anything else. Otherwise "look further than the assignment" could have sent them to the answers too early.
- **Review** now tells callers to pass on no questions and not to say where they expect trouble. A question you ask of a review is still passed on.

**Running now:** two reviewers on the whole branch, and the two other trials, on the worktree lock and on the history commands. After their repairs, the transcript reviewer comes last, and then I'll ask you about the merge.

Q1835 is still open: should "what became false elsewhere" be a seventh check in the project record role? I recommend it.

[L51798 agent 2026-12-31 19:53]
Both reviews of the branch are in, and their repairs are committed locally but not pushed yet. The correctness trial is still running stress tests on the worktree lock.

**What the reviewers found, and what I did**

| Finding | Repair |
| --- | --- |
| The reading order had no line in the report. | It now gets one. **This corrects something I told you for Q1830:** I said the new lines would show whether readers keep the order, and they wouldn't have. |
| "Pass on no questions" also banned questions that aren't the author's guesses. | The caller still passes on a question from you, one raised by another reader, and a task that a method gives to the reader, such as looking for users before a removal. |
| The correctness role ordered readers to break the code on purpose every time. Our designs argue against that, and you once saw overengineering when it was compulsory. | The reader always asks whether a test would notice, and breaks the code only if reading doesn't settle it. |
| The general reviewer had no guidance when the caller names no role. | It chooses the questions itself, and tests first whether behaviour really stayed the same. |
| Callers weren't told to give the foundations reader the discussion, or to leave the requirements out for the cold reader. | Review now says both. |
| Our evidence left out two counts that speak against dropping the caller's questions. | Both are in the finding now. For example, whether a newcomer could find the explanation was reported in 9 of 10 reviews when the caller asked, and in 1 of 10 when they didn't. |

That last count shows what Q1831 may cost: a matter that is only an idea in the role mostly goes unreported once nobody asks about it. The issue we keep on this now says that such a matter may belong among the checks.

**This also strengthens the case for Q1835.** "What became false elsewhere" is an idea in the role today, and callers will no longer ask about it.

When the last trial is back, I'll record the results of all three trials. After that comes the transcript reviewer, and then my question about the merge.

[L51847 agent 2026-12-31 20:00]
The third trial missed its known defect, so **the new roles aren't ready to merge yet**.

| Trial on past work | Known defect | Result |
| --- | --- | --- |
| Rewrite of the record | Reasons and limits lost | Found the main one and four similar ones. |
| History commands | Our advice erases an archived discussion | Found, as its first finding |
| Worktree lock | `prune` can delete the only copy of a report | **Missed.** The reader said it found no way the lock loses work. |

**What happened in the third trial**
- **The earlier review** had a question from me that led to this defect: does splitting `prune` into turns go wrong when another command works in between? That reader built the case, and the report was lost 30 times out of 30.
- **The new reader chose nearly the same question by itself,** but answered it by reading the code: "I found no harm". That was wrong.

So it knew where to look, but didn't go deep enough. That may be the depth you felt the named questions gave. One reader could also be chance: this one found some things the earlier reader missed.

**What I'm trying**

I've added a rule to the part all reviewers share: "I found no harm" needs as much support as a finding, so build the worst case and run it, or say that you only read. Three more readers are now on the same commit with the same short assignment: two with the new rule, and one with the role from the first run.

Three readers can't give a rate, but they can show whether the miss repeats. I'll bring you the results before anything else happens on this branch. If the new rule doesn't help, dropping the caller's questions (Q1831) is the first thing to look at again.

[L51937 agent 2026-12-31 20:15]
**The new roles hold up.** All three extra readers found the defect that the first one had missed, each as its first finding. In total, five of the six trial readers found the known defect of past work, with short assignments and no questions from me.

| Past work | Readers who found the known defect |
| --- | --- |
| Rewrite of the record | 1 of 1 |
| History commands | 1 of 1 |
| Worktree lock | 3 of 4 |

- **No sign that dropping the questions costs depth.** All four readers of the lock chose the decisive question by themselves. Three tried it for real, and one only read the code. I'd keep Q1831 as agreed.
- **The rule I added isn't proven.** "I found no harm" needs as much support as a finding, but the reader without that rule found the defect too. I kept it because it costs little, and the record says we saw no sign that it helps.
- **What this can't show:** six readers don't give a rate, and we picked commits whose defects we already knew.
- **The form held.** In the five reports I checked for it, each check had one short entry and nobody walked through the ideas.

All the repairs and the trial results are pushed, and the gates pass.

**Two things are left before the merge: your answer to Q1835 and the transcript review.** I'd like Q1835 first, so that the last reader sees the final texts.

**Q1835. Should the project record role get a seventh check, "what became false elsewhere"?** The reader would search the places that cite or repeat what changed, in files the work didn't touch. I recommend it: it's one of the most common findings, it can be named beforehand, and callers will no longer ask about it.

**Q1836. May the archive of this discussion go on this branch?** It would hold our exchange from your message on cleaning up the roles to the one that closed the discussion, plus your later rulings on it. I'd leave out anything about your other projects, home paths and dotfiles, and show you the file before I push it.

You can read any role on GitHub meanwhile. [Transcript](https://github.com/teoboutin/knowledge-architect/blob/reviewer-roles/.knowledge-architect/handbook/roles/transcript.md) and [correctness](https://github.com/teoboutin/knowledge-architect/blob/reviewer-roles/.knowledge-architect/handbook/roles/correctness.md) show the pattern best, and [Review](https://github.com/teoboutin/knowledge-architect/blob/reviewer-roles/.knowledge-architect/handbook/methods/review.md#give-readers-a-clear-starting-point) has what callers now write.

[L51938 owner 2027-01-01 00:00]
Q1835 yes good idea to add that
1836 yes
