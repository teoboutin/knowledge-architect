# Changelog of knowledge-architect-methodology

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, patch: parts of methods/record.md have moved. If your own files or additions link to one of the old headings, change the link. `check` does not notice.
  - "What depends on the passage you are editing?" is "Who draws a conclusion from what changes?" in methods/investigate.md.
  - "What changed when you made the discovery?" is "Is the record wrong, or the software?" there.
  - "What should survive a replacement?" is in methods/design.md.
  - "Change or retire an existing account" is gone. What it asked of the text stands under "When you change an explanation that exists".
- Workflow, minor: in a design discussion your yes no longer ends a question. Agents give each idea of yours a number, search the record and your earlier words for what speaks against a choice, and say in a line why it stands and what would reopen it, before they start the work that you released. They ask for your objections and not for your agreement. It is meant to stop ideas from slipping through untested, and answers can take longer. Whether it helps is not measured.
- Workflow, minor: a discussion with several lasting subjects has a few named threads, which hold the numbered questions. You see where each one is when it changes or when you come back. Before the close, the agent tries once to defeat the result as a whole. You still close the discussion.
- Workflow, minor: where two ways would both do, agents record just that, and no more that you picked one. A choice of yours against their advice, or between ways that differ, still holds until something new speaks against it, and how you weigh one cost against another is recorded as an argument. An entry that protects a pick of yours between equal ways needs no change until someone works on it.
- Workflow, minor: if you leave a whole design to an agent, it tells you once what that costs and explains the result, even if you may not read it.
- Workflow, minor: agents choose an identifier that tells what its entry teaches, and rename one that would mislead, however many citations change. A rough idea of the subject and its answer is enough, as long as it does not mislead. For a goal they ask the owner first. Up to now they were told to keep it where they could. Expect renames in your record when entries change. The reviewer of the project record reads each title and identifier by itself.
- Workflow, minor: the form of an issue has a page of its own, references/knowledge/issues.md, which agents read before they open one.
- Workflow, patch: where a step goes worse without a reference, the methods, references and roles now tell the reader to read it, and when, since agents pass over "see". Author asks the same of your additions. A link that only cites a page stays as it is.
- Workflow, patch: about thirty small safeguards of 0.12 that were lost in 0.13 are back, most of them as a few words. The ones you may notice:
  - Agents state a number only as surely as they know it, and do not make much of one that was slightly off. They say what they searched for when they found none.
  - Before a merge, they give you the reason for each entry that was removed, and name rules that went from inside an entry.
  - A vague answer of yours leaves a question open. In a discussion, they tell you what an open issue says against the idea.
  - A yes to their recommendation is no longer recorded as your choice. Both the reviewer of the project record and that of the exchange check what is attributed to you.
  - An author sees each new test fail once. The correctness reviewer asks why a removed check or test existed.
  - The reviewer of the project record compares the work with the warnings in your designs, and reads the issues that the work deleted. That of the exchange looks for what became weaker than you agreed.
  - Nothing in an issue settles a question, what you once said there included.
  - A plan names the step or the issue that holds each thing it puts off.
  - An agent that finds a fault in klarch or the handbook tells you, so that you can report it to us. It shows you the text before it asks to send anything.
  - A plan that is reviewed goes to the reader of the project record, who also looks for designs that the plan does not mention and checks what it says about the code. The reader for fitness comes as well if the plan changes what users can do.
- Workflow, patch: Review and Contribute ask agents to name a commit of the branch by its subject in a plan, a handoff or a message, and no more by its hash, which `commits` refuses.
- Workflow, patch: Review names a repair that adds or changes what the code does among those that deserve another reader. The choice stays with the agent.
- Workflow, patch: whoever takes up a plan, or brings in other people's commits while working on it, also looks for designs and issues on the subject that were added or changed.
- Workflow, patch: an agent that searches the history for the origin of a line first fetches the full history in a shallow clone, where Git names a wrong commit without an error. A session report that tells how the harness behaved names the harness and its version. Setup says to put a departure from our advice close to where a reader acts on it.
- Workflow, patch: AGENTS.md says what `check` is for and that it never verifies what a text means, and asks agents to claim no more of a tool's result than what the tool judged.
- Workflow, patch: Record says not to clear a finding by putting the citation of an existing entry into plain words, and the reviewer of the project record looks for passages that rely on an entry without citing it.
- Workflow, patch: about twenty orders in AGENTS.md and the methods now say in a sentence what the step is worth, such as the reviews, the check of a premise before you agree with an idea and the restoring of the methods after a compaction. These steps cost much or question something that the agent is sure of, and owners see agents skip a step when they see only its cost. Whether they now skip it less is not measured.
- Workflow, patch: Author says when an order needs its reason in the text, what such a reason says and what to try first. The assignment of an investigator names its report file.

- Workflow, patch: agents learn of a command that splits commits holding both code and records, so they can give a branch its final shape even if both were committed together.

- Migration, patch: the roles of the reviewers and of the investigator have new headings. If your own files or additions link to one of the old ones, change the link. `check` does not notice. If you have an addition to a role, say in it whether it holds a check to make each time, an idea or a requirement, since a check gets a line in the report.
- Workflow, minor: every reviewer has a role in three levels. It starts with what binds each of them, then names a few likely mistakes to check each time, and then gives ideas on where to look for what nobody could name beforehand. The report holds one line for each check, so you can see what was looked at. The general reviewer borrows the checks of the roles that it stands in for.
- Workflow, minor: agents no longer pass on their own questions to a reviewer, or say where to look, since they are likely to be wrong where they do not think to ask. The reader chooses up to three questions of its own and follows them to the root. We observe whether reviews lose depth this way, and would like to hear of it.
- Workflow, patch: Author and the handbook page say how to write a role for a reviewer of your own.
- Workflow, patch: sixteen reasons in the methods and references no longer tell a story from our own projects. Most now say in general terms why the step matters.
- Workflow, patch: a new reference, references/knowledge/principles.md, says how to write a principle or an operating assumption. Every session reads them, so they are written like instructions, and the events and quotations behind them stand under another heading of the same design subject. You may want to look through docs/principles.md with it.
- Workflow, patch: references/foundations.md is now about goals alone, and the foundations reviewer is sent for these. The reviewer of the project record judges principles and assumptions.
- Workflow, patch: references/assessment/knowledge.md says how to find out why someone missed what the project knew, before you write it down a second time.

## 0.16.0

- Migration, patch: an imperative in your own instructions now counts as a plain instruction, which an agent may depart from where it is wrong for the case, though one in doubt keeps to a rule of the project or asks. Before, any requirement of the project was said to bind. If one of yours has to bind, say that it is mandatory or that only the owner can allow an exception. If one was only a suggestion, word it as such.
- Migration, patch: the method Design is now two, methods/design.md and methods/discuss.md. If your own files or personal instructions name design.md for discussions with you, add discuss.md. An addition of yours to `design` that is about the discussion belongs to `discuss` now. Design has room for about 10,000 bytes again before Codex would cut it.
- Migration, patch: start a new session after you upgrade. A session that already ran can go on giving its reviewers the old text of their roles. From this version on a role holds a fingerprint of its text, so that the agent looks for it in its checkout and follows the text there if it has changed.
- Migration, patch: headings in five methods are gone. If your own files link to one, change the link. `check` does not notice.
  - methods/design.md: "Whose choice is it?" and "What if new evidence undermines an agreement?" are in methods/discuss.md under the same headings, and "Read the answer, then follow where it leads" is there as "Follow where it leads".
    For "Talk it through with the owner", "Show the owner enough to judge" and "Ask questions that let the owner think" see "Hold a round" there, for "What would help the owner judge the design?" also "Move on to the code", for "What does the owner's answer settle?" "Read the owner's answer", and for "When can the discussion end?", "Keep the exchange" and "Choose how to carry the design into the work" "Close the discussion".
    For "Argue the proposals together" see "Find and test the proposals" in methods/design.md, and for "Design behaviour and implementation together" see "Start with the behaviour" and "Then design the code". "What can a discussion uncover?" has no successor. The title is now "Design".
  - methods/assessment.md: for "Choose a question you can learn from" see "Settle the direction with the owner", and for "When would working notes help?" see "Keep working notes".
  - methods/author.md: for "Did you mean an order, a choice or an offer?" see "Which authority does the instruction need?".
  - methods/investigate.md: for "Try reading the record as if the change had shipped" see "Read each entry as if the change had shipped".
  - methods/record.md: for "Save the discussion while you have it" see "Archive the discussions behind this branch" in methods/contribute.md.
- Workflow, patch: design discussions with you have a visible form. The agent opens one when a choice is consequential or you bring an idea whose solution is open. It says what it found and what a solution has to achieve, and takes a few subjects in each message, with question numbers that do not start again. A proposal that matters comes with its reasons, its cost, the strongest other way, what was tried against your idea,
  the goals and designs that shaped it and the designs it would change. While a discussion is open, the agent does not implement what it is about, also when you are away, and a consequential choice that it meets while working alone waits for you too. You close it, and choose then whether a plan comes first. A plan you choose is reviewed before anyone carries it out. Before, that was the agent's choice.
- Workflow, patch: once the behaviour is settled, a discussion goes on to how the code is built, with a map of the parts, types and signatures. You can leave that part, or a whole design, to the agent, also by a standing instruction in your project. A fresh agent then challenges a choice that would be costly to undo.
- Workflow, patch: before a merge, agents tell you which entries of the project record are new, gone or now say something else. The commit message holds the same, with the choices that mattered and the alternative that lost.
- Workflow, patch: before a merge, agents archive the design discussions that led to the branch, each from the first proposal it took up to its close, in two commits at the end of that branch. They open no branch for it, and archive no conversation outside a discussion and none that a single message settled. Before, they were to save the useful exchanges of a substantial discussion.
- Workflow, patch: AGENTS.md tells agents which authority an instruction has. An essential responsibility binds, and if one is impossible, excessively hard or harmful to the work, the agent tells you and you decide. A plain instruction is followed unless it is wrong for the case. Guidance offers ideas to choose from. Before, agents were told that whatever is not required is guidance.
  Author says how to choose the level. Reviewers judge the result, and do not report by itself that a plain instruction was skipped.
- Workflow, patch: AGENTS.md asks agents to check the premise of an idea that would change the answer most, and to say what came out, before they agree with it or build on it, and to look for a better way. A small trial did not show that this works better than the text before.
- Workflow, patch: some steps that the methods and references only suggested are now asked for, because nobody would notice that one was skipped. Agents read an entry on the area as if the change had shipped before they set it aside, look for what would prove an answer wrong before a choice rests on it, search the record before they treat a problem as new, and compare the conditions of an earlier investigation with theirs.
  Where a consequential choice depends on nobody else using something, and no check reaches every place that could hold a user, someone independent looks for users once, which costs one more agent. For a small change a reviewer can do it. Agents ask you about a lost reason that could change a decision. In the other direction, Design and a few references no longer order what was only meant as a suggestion.
- Workflow, patch: agents read what a failed check printed before they run it again, and save it if they do not know the cause. If the check then passes, they still find out why it failed, or put the output in an issue. They go on with the work if the failure clearly has nothing to do with it. Contribute names what decides whether a repair or a rebase is read again, and says what the last line of the gates' report means and where the full output of each gate is. It leaves out this last part where you replaced the integration procedure.
- Workflow, patch: when you ask broadly what could be better, agents look around briefly, show you up to three questions worth pursuing, and start once you have agreed on a direction. They keep working notes from the start. When they see a sign that it is time to stop, they tell you what is left, and
  you decide, unless you left that to them. Before you leave them to work alone, they settle with you what they may decide. They also look for another way to serve a purpose where nothing is wrong, look for a common cause of findings that look alike before they repair any, and list the cases before they say that something holds for all or none.
- Workflow, patch: whoever launches a reviewer names its report file in the assignment, since agents otherwise often left it out, and takes the line numbers of a session only from `klarch transcript`. Under remote control Claude Code keeps a second copy with other numbers.

## 0.15.0

- Migration, major: the page references/setup.md is now the method methods/setup.md and the references setup/tools.md and setup/harnesses.md. If an addition of yours has the target
  `references/setup`, `generate` refuses it. Choose one of `methods/setup`, `references/setup/tools` and `references/setup/harnesses`. Change links to the old page too. `generate` or `check` reports them, but not a page that your text names without a link. `generate` can name a line of AGENTS.md for a link that is in your sources, and stops at the first one, so search .knowledge-architect/handbook-src/ for `references/setup`.
  Once `generate` has written the new edition, read methods/setup.md before you finish this upgrade. It asks to compare your own instructions with what changed in ours, which the edition you upgrade from does not mention.
- Migration, patch: the lists of methods and references in AGENTS.md give each file by its path below a directory named once above the list, and no longer as a link. A script that reads the links finds them in .knowledge-architect/handbook/README.md.
- Migration, patch: headings of seven methods are gone. If your own files link to one of them, change the link. `check` does not notice.
  - methods/author.md: for "Which methods contribute to the same choice?", "What depends on the answer?" and "Where does the reader’s question change?" see "How will this method work alongside others?" there and "Write a method that works with others" in references/handbook.md.
  - methods/design.md: for "Which methods belong alongside design?" see "Which other methods join in?", for "Premortem · How could a sound implementation disappoint?" see references/premortem.md, for "Keep the discussion coherent"
    see "Talk it through with the owner", "What does the owner's answer settle?" and "Is the solution still right?", and for "What did the owner understand?" see "Keep the exchange" and, on the reader who compares the discussion with the result, methods/review.md.
  - methods/implement.md: for "What can a test establish?" see "What can a test show of unfinished code?".
  - methods/investigate.md: for "Which ideas transfer?" and "When replacing an existing system" see references/outside-sources.md.
  - methods/plan.md: for "What has to happen first?" and "Where would it help to divide the work?" see "What comes first, and where should the work divide?".
  - methods/record.md: for "What will another contributor need?" see "What deserves a place in the record?", for "Choose a home for the knowledge" see "Where does it belong?", for "Connect and maintain the account" see "Connect the account with citations"
    and "Change or retire an existing account", for "Would readers use this knowledge as a collection of its own?" see references/handbook.md, for "Where will a later reader find it?" see references/knowledge/recovery.md, and for "An opportunity to do something new" see "A first design subject" in references/knowledge/design-examples.md.
  - methods/review.md: for "Choose useful perspectives" see "Who should answer them?" and "Where should a reader dig?", for "What deserves a closer look?" see "Where should a reader dig?" and "Has the work been examined enough?", for "What should happen after the findings?" see "Repair what you accept",
    for "What would resolve the remaining uncertainty?" see "Judge findings", "Repair what you accept" and "Has the work been examined enough?", and for "What if the role cannot be launched, or is out of date?" and "What if an agent stops without a report?" see references/setup/harnesses.md.
- New features, minor: the part of Contribute on the shape of a branch can be replaced, with `branch-shape` under `[replace]`.
- Workflow, patch: Agents write records and comments that explain why the project is as it is now, and tell what they changed in the commit message. The Record method has a new section on it. The reviewer of
  the project record reads the result before the diff, to find sentences that only someone who knew the earlier version understands. When your own records already hold such accounts, agents
  repair an entry as they change its explanation, and do not go through the rest. We do not know yet how well this works in daily use.
- Workflow, patch: Every agent reads docs/assumptions.md in full before it concludes anything from what it observes, and docs/principles.md before it takes a decision. A new section of AGENTS.md asks for it. Before, only Investigate did, and only for project decisions. In a project with many principles each agent uses more tokens at the start.
- Workflow, patch: The methods say plainly which steps are an order and which are the agent's choice, since agents tend to skip what is worded as advice. Record, Design, Review and Investigate begin with a short list of responsibilities that links to how to fulfil them, and treat each subject in one place. Some examples and tables are gone or shorter.
- Workflow, patch: AGENTS.md tells agents that a reference which a method says to read before a step is part of the method for that step. The other links stay offers. Agents had seldom opened the references that a method only offered. If you wrote references of your own, give them an occasion that not all work has.
- Workflow, patch: when a project adopts the workflow, agents give most of their time with you to its goals and to what only you can tell, and do the installation mostly by themselves. At adoption and at each upgrade, they compare the project's own instructions with our methods. They bring you what contradicts, and what may
  cause trouble that nobody has traced to an instruction. The method for setup also lists what `generate` does not do at an upgrade, such as finding retired commands in your own instructions. Agents do that, and leave your personal instructions to you.
- Workflow, patch: When a fact behind a choice of yours turns out to be false, agents tell you even if the choice still holds. If the choice has to be reopened with you, the work that depends on it waits for your answer. When you leave an
  important question unanswered on a choice within their discretion, they ask once more, go on with their proposal meanwhile and say so in their report.
  They hold the merge until you answer if merging would reach users at once or be costly to undo.
- Workflow, patch: If you name a directory for session reports, in the project introduction or in your
  personal instructions, agents leave a short report there after a substantial piece of work and tell you in a few lines what it says. You can browse them and notice trends. Nobody owes a report an answer. The retrospective page is rewritten around this, and also says how to ask a collection of reports a question.
- Workflow, patch: after the last review, agents gather the commits that hold only records into one, with their final text, and keep focused commits for the code.
  So you meet fewer texts that a review corrected. Agents skip it where it takes much effort. If you prefer another shape, replace this part of Contribute.
- Workflow, patch: agents search the project with `klarch search`, giving it synonyms, and check with `--phrase` that a corrected sentence is gone.
- Workflow, patch: In the record, agents still keep what you mention in passing when it can help with a later question. They do not turn it into a general rule, and leave out
  what teaches nothing. They also keep what you refused, prohibited or allowed. Before they add to a file, they compare the addition with its title and opening, and start a new area if it does not belong there. The Implementation method asks the same for code. In a project that has entries already, they open two before they write their first of a kind.
- Workflow, patch: The Record and Design methods fit in one read of Codex, which leaves out the middle of a page longer than about 40,000 bytes. Both are close to that, so an addition of yours of about 500 bytes to methods/record.md or 800 to methods/design.md makes Codex agents miss a part, unless they read the page in pieces.
- Workflow, patch: After an edit, agents read the page or entry again and look for recorded statuses that a new result ends. The reviewer of the record reads the sentences that cite what changed, asks whether citations and declared reliance are missing, and
  looks for open issues that the work made false or settled, or whose awaited event has come. The general reviewer looks for such issues too, also in a change to code alone, if no reviewer of the record was sent.
- Workflow, patch: The last reviewer, who compares the exchange with the result, also checks that every point of the earlier reports got an answer, and looks at consequential findings and repairs. Declining a point with a reason is an answer. When agents send a reviewer, they say where a mistake would cost most,
  without saying what they suspect there. At a handover they say what was examined, at which revision and where the reports are.
- Workflow, patch: Before you leave agents to work alone, they take one real case through the plan, settle each policy that the work depends on and check whether they are allowed to integrate or publish. Whoever takes over a plan checks that you have seen its important commitments,
  and brings you those you have not seen, unless an agent could decide them alone. If a plan relies on a list of everything that uses what changes, and nothing would show a missed one, someone independent challenges the list.
- Workflow, patch: The review of a plan is the agent's choice also when another agent carries the plan out on the same branch. Before, a plan for someone who had not seen the discussion called for a cold reader. A plan that is merged on its own still needs its review.
- Workflow, patch: The Implementation method says how to go back after a trial without losing other edits, and what to look at before a Git command that discards. If edits are lost all the same, agents look for them in the transcript of the session before they write them again. They save the output of a failure
  before they try again. Before they repair code, they read what else a repair could change.
- Workflow, patch: where main is local and also published, agents look for commits of others whose push failed before they push.
- Workflow, patch: When agents write instructions, the Author method has them ask whether an agent would think of something, and not only whether it knows it, and look for a case where an order would be wrong. Before an example goes, they find what still relies on it.
- Workflow, patch: The new page references/gather-by-subject.md says how to put a page of instructions in order when one subject stands in several places. You can ask for it for the methods, references and roles of your project.
  When an agent adds much to a page or changes much of what it says, the Author method asks it to look for the signs and to tell you if it sees them.
- Workflow, patch: The page on what agents tend to do has new habits, such as making much of an unimportant detail, settling alone what was yours to decide, telling the change in place of the reason, not raising an idea that nothing suggests, and adding to the file at hand what barely belongs there.

## 0.14.0

- Migration, patch: three headings of the handbook page methods/review.md are gone. For "When could an independent reading change
  the work?" see "When should you ask?", for "How could you divide the questions?" see "Choose useful perspectives", and for "Has the work received enough
  scrutiny?" see "What deserves a closer look?". Most headings in the shared part of AGENTS.md
  changed too. If your own files link to one of these headings, change the link. `check` does not notice.
- Migration, patch: a design may no longer rest on the owner's agreement alone. Designs written under 0.13.0 may still do so, and `check`
  does not notice. Ask an agent to look through them once.
- Workflow, patch: When agents notice a task that your contributors or your users would repeat by hand, they ask whether it is worth a tool, and
  propose one if rebuilding it takes effort or can go wrong without a sign.
- Workflow, patch: A design rests on facts and arguments, and never on your agreement. Agents no longer have to tell which of your
  words are a ruling. If you pick between ways that would all do, the pick holds until something new separates them.
  Then agents ask you before a change that users would notice or that is costly to undo. They make any other change themselves and report it. They propose
  a lasting requirement as a goal if it concerns the whole project, and otherwise record it as yours. Your instructions and reserved choices are followed as before. The reviewers of the record and of the exchange look for designs that only say you agreed.
- Workflow, patch: Reviewers look for seven defects that agents easily miss in their own work. 0.13.0 asked about some of them only in passing. They
  are a contradiction with a recorded design, a case that an argument does not cover, a false statement, a condition lost in a rewrite, a doubt of yours that
  became a certainty, a goal read in only one way, and a fact about your users that nobody told them. Each reviewer also names a question that matters and lies outside its assignment.
- Workflow, patch: Before agents keep an old function, name or format beside the new one, they name who still needs it or which promise covers it.
  Reviewers report one that has neither.
- Workflow, patch: A new handbook page, `references/habits.md`, lists what agents tend to do and what helps. Use it when you write instructions for them.
- Workflow, patch: The shared part of AGENTS.md is almost a third shorter and says each thing once. It lists the essential responsibilities in nine lines, with a
  section on each, and explains the methods beside their list.
- Workflow, patch: For a large branch, agents tell you which few places
  deserve your attention first, and why.
- Workflow, patch: Before you settle a choice, agents tell you if their proposal contradicts a recorded design, and which reading of a goal
  they took if another would change the choice. They ask you what your users do and expect, or say that they guess. For a wide change they may send several
  readers of the record.

## 0.13.0

- Workflow, major: Complete refactor of the documentation structure,
  instruction delivery and development methodology. Agents choose more themselves and no longer follow the fixed
  forms of 0.12, such as the sections "Decided" and "Met outside the task", the offer of a retrospective in every session, the
  review of every plan or a mutation for every claim. If you want to keep one, ask for it in your project's introduction.
- Workflow, patch: Someone independent answers each question the work raises, once, before
  integration. Each question gets a reviewer of its own, except in a very small
  change. An ordinary fix takes about four agents, and the session tells you when it sends fewer. Reviewing a plan
  or a repair is left to judgement.
- Workflow, patch: A session launches agents of its own harness without asking. It asks before launching more than
  about ten at once, and for workers with a separate bill. If your project's
  instructions discourage launching agents because of their cost, look at them again. Agents
  may otherwise do a review or an investigation themselves.
- Workflow, patch: Agents record a design once it is agreed, even before it is built, and mark what the software does
  not do yet with `tag:implementation-gap`. In 0.12 it stayed in the plan. Do not read a design as proof that the
  software does it.
- Workflow, patch: The design method explains why "nobody uses it" is an argument for
  removing a feature and not enough to conclude. During your migration, ask what a feature
  was for and whether anyone was told about it before you drop it.
- Workflow, patch: Agents ask what a reader will learn from a statement when they write it and again when
  they find it out of date, in the record, the methods and comments in the code. They used to correct the
  facts of sentences that taught nothing. The Record method has examples, and warns against dropping
  something because a reader could work it out from the code, as 0.12 asked.
- Workflow, patch: The methods explain how agents become more autonomous in a
  project. Answers of the owner that are recorded need not be asked for
  again. If you know facts about your users
  that only live in conversations, a migration is a good moment to record them.
- Workflow, patch: AGENTS.md says what to do when following a rule makes the work
  worse. Quality comes first, and only the owner can set an essential responsibility aside.
  The Author method explains when a firm rule helps and how agents overextend one. Look at the
  rules your project wrote for itself with both in mind.
- Workflow, patch: The setup reference lists in one table what a project has to
  arrange. Go through it when you upgrade.

## 0.12.0

- Migration, patch: the primer's new section "What is written in the project's files" holds the
  record gate: a statement is written in a project's files for its developers, a design head, a
  `rejected` entry, a comment, a `CLAUDE.md` or other agent-facing text, only where a developer will
  need it in later work and, without it, could not tell it by reading the files that work loads or
  requires, or by one command over them; the reason of a choice only where, besides, a developer is
  likely to reverse that choice, on purpose or without knowing it, and, without the reason, could
  not tell from those files why a rival it is likely to be reversed to loses; a design not kept
  only where a developer is likely to bring it back and could not tell from those files why it
  lost. The commit message carries a reason the project's files cannot tell, and a reason that
  fails the gate is written there alone. What a developer could not tell includes a reading of an
  external specification, a tool's behaviour documented or measured, evidence that cost work to
  obtain, a fact the owner reported, and an argument whose premises the files do not hold together;
  a count or a search over the present tree is told by one command. A statement that
  no longer matches the project is gated again before it is updated, and deleted where it fails.
  The entry tests of a design head now only place a decision whose reason passes the gate: test 1,
  a reversal that would not keep a Component's function or the contract, and test 2, one reason at
  several sites or at none, which counts another design head or principle as a site only where its
  argument stands on the decision, as its `**Relies on:**` list marks, and an instruction that
  forbids an act as a site like any other; a decision that passes the gate and neither test is a
  comment at its code, or beside the one instruction that states it. A `rejected` entry passes the
  gate by one of its recording tests, the doubt test among them; one no head cites any longer is deleted, its reason no longer moved beside
  an instruction. The session removes an entry that carries only the owner's report of a failure
  seen in real use; the owner still rules the removal of one that carries a ranking attributed to
  the owner, or a report of the owner other than a failure seen in real use, and of a `rejected`
  entry where the only question is whether its doubt still holds. The primer's
  restatement rule binds only texts written for the project's developers, and only the information
  they state: a piece of information is not restated in a text that reaches a session in the same
  work as its home, and the primer reaches every session; an instruction, with its reason and the
  definitions of the terms it uses, may be delivered in each text loaded at the act it governs,
  whole only as the workflow's build copies it and by hand in one sentence with its pointer at most; a
  rule applied at one activity's moment has its home in that activity's skill. A text of the
  project's own, its root `CLAUDE.md`, a scoped `CLAUDE.md`, or a skill, an agent or a saved
  workflow of its own, restates no installed instruction, not even in one sentence with its
  pointer, and a scoped `CLAUDE.md` restates no information. The need test of agent-facing text
  counts a skill of the project and the installed skill it adds to as one text, as it counts the
  primer and the root `CLAUDE.md`. The rule on a text's size cost counts every statement a session
  loads, and is in the primer alone.
  The reviewers of agent-facing text, of routing, of decision records and of code shape, and the
  design-record auditor, apply the gate to the statements of their axis. The checker's finding on a
  `rejected` entry no head cites names its deletion as the third repair. Every recorded head, every
  `rejected` entry and every statement of agent-facing text must pass the gate: a project judges
  them in a pass of the project-audit skill's section "The design-record axis" and one of its
  section "The agentic-workflow axis", each run after the pin move as the setup skill's section
  "Moving the pin" says.
- Workflow, patch: a Component may state its operating conditions, the situations its code is
  designed for, in one head of its design home; a failure that only a situation outside them
  produces is no defect, and no repair is made for it. The design skill opens a thread on a work's
  operating conditions where its code reads or writes state another actor can change, such as
  files, git refs or processes; the development skill names a Component's operating conditions
  heads in each adversarial reviewer's brief and sorts each failure the reviewer reports by a
  table: excluded, added to the operating conditions, repaired, or an issue of kind `design` where
  the repair needs more than one site; the adversarial reviewer still attacks everywhere and lists
  the failures an operating conditions head excludes under a heading of its own. Stating operating
  conditions stays optional: with none stated, every situation is in scope, as before.
- Workflow, patch: the setup skill's continuous integration runs the gates with `--merge-ready` in
  place of `--require-rebased`, and its account of the recommended gates names the gate `clean`
  beside `rebased`, both behind that flag, with what `clean` requires of a project; its list of the
  asks names `clean` among the tools that rely on an ignored `target/`.
- Workflow, patch: the development skill says a project's own improvement of a shipped tool stays
  until the project moves its pin to a version that ships the improvement.
- Migration, patch: the primer's section "Design heads" is replaced by its section "Reading a
  design head", which holds what a head is, the backstop's first sentence, the weak form and what a
  head's ground means to a later session. The other rules on heads are in the skills and the agents
  whose acts apply them: what earns a head, the backstop and the routing of a new member in the
  section "What earns a head" of the decision-recording skill, and also in the development and
  planning skills; the standing argument, the table of what the owner brings, the weak form and the
  attribution rules in the decision-recording skill's section "What a head holds and how it is
  shaped", the attribution rules also in the issue-tracking, planning, plan-execution and
  goal-setting skills. A project whose own text cites the primer's section "Design heads", which
  the checker then reports as a reference that resolves to nothing, re-points each citation by what
  it cites: what a head is, the weak form or what a ground means, to the primer's section "Reading a
  design head"; an entry test, the backstop or the routing of a new member, to the
  decision-recording skill's section "What earns a head"; the standing argument, the table of what
  the owner brings or an attribution rule, to its section "What a head holds and how it is shaped";
  the rules on heads as a whole, to both of those sections of the decision-recording skill.
- Workflow, patch: bounded work is carried from a new installed skill of its own, which the
  design skill's bounded path loads at convergence. Before the first edit, the session writes a task
  list in its scratch space, the work's tasks grouped by activity, loads each activity's skill when
  its group starts, and before the review checks every act the work owes against the tree and the
  branch's commits: the record in the commit message, each premortem cause with its outcome, and
  the claims of each commit message. The new skill, not the design skill, admits the
  bounded path's acceptance criteria, and the decision-recording skill's section on a premortem's
  tripwires judges its causes. The decision-recording skill is loaded before a write into a design
  home, the principles home or a rejected home, and no longer when a decision is made.
- Migration, patch: knowledge-architect asks every target project that its machines run git 2.40
  or newer, as the setup skill's section "What knowledge-architect asks of a project" lists, since
  the primer folds a repair into an earlier commit by `history squash-scattered --fixups`, and the
  design skill moves a work's branch onto the main branch by `history move-commits --onto`, whose
  merge replay refuses an older git. A machine with an older git upgrades it. A project whose root
  `CLAUDE.md` folds a repair or rebases a branch by `git rebase` replaces that procedure with the
  two commands, keeping a hand rebase only for a conflict outside the generated files.
- Migration, patch: the shape of a change in the agent-configuration skill's section "What enters
  agent-facing text, and how a change to it is shaped" binds every change to agent-facing text, not
  only a repair, and gains three kinds of cause: a statement there only because another statement
  needs it, which falls with that statement; an instruction delivered in a text, a section or the
  skill of an activity whose act does not apply it; and instructions applied together but stated
  apart, or in another order than they are applied. Run the agentic-workflow axis of the audit, the
  project-audit skill's section "The agentic-workflow axis", whose two new lenses read a project's
  text for them.
- Workflow, patch: the session that merges a pin move whose Migration entries name an audit, an
  axis of the project audit or the review of the whole goal set asks the owner whether to run each
  owed audit next, naming the issue the setup skill opens for it, and offers no default to run it:
  the audit runs when the owner schedules it.
- Workflow, patch: the agent-facing-text reviewer reads whole each text a change touches, as a
  session loads it, judges each added or moved statement for its place there, and searches for the
  statements that rely on each one the change removes or moves. The agentic-workflow axis of the
  audit gains two lenses: L10, which follows each subject through every text, and L11, which reads
  each text whole in order. A move of text inside one text that changes no instruction, where no
  design decision places the text, is applied by the audit; a move between texts, or a new skill,
  goes to the owner.
- Workflow, patch: every plan document, a spec or a milestone document, is merged on a branch of
  its own before any of its work begins, and its review is the review before that merge, with no
  second review; a spec no longer lands with its work. On such a branch, for a plan document assembled
  from a transcript, the transcript reviewer runs twice, alone before the other axes and alone and
  last. Once merged, a plan document changes on
  its work's branch only by the design audit's answers, a change to the slices and the owner's
  ruling on a choice between shapes among them, the harvest and its leaving; a revision a
  converged design session writes, and a spec split into a milestone, go on a branch of their own.
- Workflow, patch: the agentic-workflow audit's saved workflow stops with an error before any step
  where `from` is set to a value other than `verify`, `cluster` and `repairs`, rather than running
  its cluster step over the confirmed findings an earlier run left in the scratch directory, as
  this run's.
- Workflow, patch: the agentic-workflow audit's preflight counts a listing of issues or tripwires
  that lists no row, which prints `(no entry)` and exits 1, as a command that succeeded, so a pass
  in a project with no issue or no tripwire goes on to its auditors rather than stopping with
  "preflight failed".
- Workflow, patch: a repair folded into an earlier commit is committed with
  `git commit --fixup=<commit>` and folded by `history squash-scattered --fixups`, its plan run then
  `--apply`, in the primer and in the project audit's application; a work's branch whose plan
  document merged on a branch of its own is moved onto the main branch by
  `history move-commits --onto`.
- Workflow, patch: a plan document's "Status and audience" cites the plan-execution skill's section
  "When a plan document leaves" for when it leaves, rather than restating the rule.
- Workflow, patch: a harvest judges each item of its row against when a decision is recorded, as
  well as the entry tests, and the decision-record reviewer reports a missing harvest row only where
  its work landed, so a row written ahead of its work is not recorded as built intent.
- Workflow, patch: a load-bearing gap found at a slice's design audit stops only the part of the
  slice that rests on what the gap defeats; the rest of the slice is built.
- Workflow, patch: a pin move whose Migration entries name an audit axis whose corpus is empty in
  the project, such as the tripwire axis with no tripwire, neither runs that axis nor opens an
  issue for it; the pin move's commit message names the axis with the empty listing.
- Workflow, patch: a premortem cause whose firing a script could compute, and whose check the work
  cannot write within its scope, is opened as a `todo` issue that names the check; the tripwire
  axis's outcome "converted" follows the same rule.
- Workflow, patch: every brief that asks a dispatched agent for a report file, not only a
  reviewer's, asks for it written with a shell redirect.
- Workflow, patch: the record of a review round may go in a repair commit of that round or in a
  later commit of the branch that names the round, so no record needs a history edit to be placed.
- Workflow, patch: the mapping of a thread to the entries it gave names each entry by its reference,
  or by its bare slug while the tree does not hold the entry yet.
- Workflow, patch: a plan document states an interface its work decides, such as a command line, its
  flags or an output format, as text in the decided design; only a snippet of code is labelled as an
  illustration of a shape.
- Workflow, patch: the code-split scout weighs the project's Rust code alone, each Rust source file,
  module and crate the planned work writes into, a crate being the package one `Cargo.toml`
  declares: it reports no signal over a document, a design home, a changelog, a skill or another
  file the work writes into, and reports a Component's split as its crate's.
- Workflow, patch: the planning skill writes no history into a plan document, no account of its
  review rounds, audits or reviews and no copy of an issue it closes, and no table of the rounds: an
  item cites a message of the owner by the committed transcript and the line number
  `klarch transcript show` prints for it, as "transcript 1, L7".
- Workflow, patch: the outcome of each verdict of a design discussion's record search is an argument
  in the plan document's `deliberation.md`, no longer a table in its "What is already decided"; the
  design-conformance reviewer reads it there. A ruled default leaves "Defaults awaiting the owner"
  for the item of its thread, with its label.
- Workflow, patch: a milestone's slice spec holds the rows of "What is already decided", the
  defaults and what exists today that concern that slice alone, and the commit that moves a slice's
  spec under `harvested/` deletes from the milestone document what the slice built, rewriting none
  of it.
- Migration, patch: the design-conformance reviewer reads the outcome of each verdict of a
  discussion's record search in the plan document's `deliberation.md`. In each plan document still
  live, move each row of the table of outcomes in "What is already decided" into `deliberation.md`,
  as an argument item that names the row's entry and states its outcome, unless an argument of that
  file already states it, then delete the table; and move each ruled default, with its label and
  its ruling, from "Defaults awaiting the owner" into the item of the thread it bears on.
- Migration, patch: knowledge-architect asks every target project that its main checkout, the
  first worktree `git worktree list` prints, hold the main branch with no uncommitted change and
  move by fast-forward alone, as the setup skill's section "What knowledge-architect asks of a
  project" lists. A project whose main checkout holds another branch, or uncommitted work, moves
  that work to a branch of its own and checks out the main branch there. A project whose root
  `CLAUDE.md` says where its sessions work, such as on a branch checked out in the main checkout,
  removes that instruction, or brings it into line with the primer's section "Where a session
  works".
- Workflow, patch: every session that changes the project carries its branch in a feature worktree:
  before its first edit, in the main checkout, it runs `git pull --ff-only` where the project has a
  remote, then `worktree feature <branch>`, and moves into the printed path with `cd`, sending no
  other command in the message that holds the `cd`. Once the branch is ready to land, it returns to
  the main checkout with `cd`, brings
  the main branch to the branch's commits by fast-forward in the main checkout, and removes the
  worktree and the branch with `git worktree remove` and `git branch -D`, as the primer's section
  "Where a session works" says. The setup skill asks that the clone's `.git` lie inside its main checkout and that
  sessions start at the main checkout's root, since the harness keeps a `cd` only inside the
  directory a session started in.
- Workflow, patch: the setup skill asks the documentation lints, `missing_docs`,
  `clippy::missing_errors_doc` and `clippy::missing_panics_doc`, turned into failures by the clippy
  gate, only of a crate in the project's consumer interface, or partly in it, as its heads record
  it, and of the crate that defines an item a crate of it re-exports, and recommends them on every
  other published crate: a project may drop the three lints from a published crate the ask does not
  cover, or keep them as the recommendation.
- Migration, patch: the maintenance crate's main that the setup skill shows and `init --rust` writes
  writes its messages to stderr with `writeln!` on `std::io::stderr()`, its error ignored, so
  `cargo x gates`, `cargo x klarch` and `cargo x mutate` exit 2, not 101, where they cannot run
  and stderr is a pipe whose reader has closed: a project changes each `eprintln!` of its
  maintenance crate's main to `let _ = writeln!(std::io::stderr(), ...)`, with
  `use std::io::Write as _;`.
- Migration, patch: knowledge-architect asks every target project for a head in its root's design
  home stating its consumer interface, what its goals name an intended consumer for, as the
  decision-recording skill's section "Where the consumer interface is recorded" says: the root head
  lists the Components, and in a Rust project the crates, in the consumer interface, each argued
  from the goals, and a Component only part of which is in it holds a head saying which part. A
  project writes that head, or those heads, from its goals, and marks its internal crates and
  modules by scope, one status line per crate citing the head, as the development skill's section
  "Internal code: its status line, and no shim" says. Where its goals name no intended consumer,
  that work goes to goal-setting, whose first step now asks whom the project serves.
- Migration, patch: entry test 1 of a design head admits a decision whose reversal would not keep
  a Component's function or would not keep the contract: a statement of a purpose head turns false
  or a new one is needed, or another Component or an intended consumer adapts, losing something it
  could do or having to decide something, or gains a new kind of thing to rely on. A mechanical migration, such as a rename, and a change of surface, which keeps
  every capability, earn no head by it. The words are one text, which the design skill's test of
  bounded work, the decision-recording, planning and development skills, the decision-record
  reviewer and the design-record auditor all include, and which also defines an intended consumer
  and the consumer interface. The recording tests of a `rejected` entry lose their test on an
  interface: a design refuted by an argument whose premises the project's files hold takes no
  entry, whatever it would change. Every recorded head and
  every `rejected` entry must meet the new tests: a project judges them in a pass of the
  design-record axis, the project-audit skill's section "The design-record axis", run after the pin
  move as the setup skill's section "Moving the pin" says.
- Workflow, patch: a head or a `rejected` entry that fails its tests is removed by any session that
  judges it, and listed in its "Decided" section, or in an audit's report by the test it fails,
  rather than going to the owner; the removals that stay the owner's are those the entry on the
  record gate names. The bounded path's premortem runs for a reversal that a
  contract would make a dependent adapt to, no longer for any interface other code or people
  consume.
- Workflow, patch: the code-claims reviewer asks whether the documentation of each public item states
  what a caller must respect only for the items of the project's consumer interface that the diff
  adds or changes, as its heads record it, no longer for every item of a changed public interface;
  the review skill sends the axis at the review before a merge where the diff changes the consumer
  interface.
- Workflow, patch: the development skill has each crate state its status in one line citing the
  consumer interface head, and has a change to an internal item update every caller in the same
  change, keeping no compatibility shim, deprecated alias or near-duplicate function; a re-export a
  split keeps is no shim.
- Workflow, patch: goal-setting's first step asks whom the project serves, what service it provides
  them, under which conditions it is expected to keep that promise and what it is explicitly not
  for, and which comes first where two of these compete, and explains that the answers to the first
  three are what the consumer interface is argued from.

- Workflow, patch: a thread's slug and an entry's slug are unrelated. An entry that records a
  decision of a design discussion takes its slug as every new entry does, and the thread's slug is
  no input to it; the mapping from a thread to its entries' slugs stays in the harvest row or the
  bounded path's commit message. Every new entry's slug, not only one from a thread, is checked
  with `id` before it is used, and a design or a `rejected` entry of its Component refuses it. The
  design skill no longer asks that a thread be named by what it would decide, nor that a thread's
  slug be checked for a collision when the thread is named.
- Workflow, patch: in goal-setting, a goal's wording answers a case the goal reaches by its layer
  alone, required, admitted or ruled out, in the goal's outcome words, and never states how the
  project handles the case: what the owner says of that handling goes as leads to the issue entry
  or the plan document of the work that will design it. Two
  purposes compete under a condition, and need a ranking, only where no state of the project meets
  both under it, so the goal reviewer asks no ranking for a condition under which some state meets
  both. The reviewer reports a draft that drops or relaxes the words of a default the owner
  approved as a question for the owner, no longer as a blocking contradiction.
- Workflow, patch: a split keeps each item's reach, the code that can name it, and the path of each
  item named outside the module. The development skill and the code-shape reviewer carry the rule
  after the module guidelines: parts made child modules of the module keep every reach, while
  parts made its sibling modules widen each item restricted to the module that they share; a move
  changes a visibility marker to keep an item's reach, and keeps a path by a re-export from the
  parent; a marker widened instead, such as a `pub(crate)` added so that the move builds, carries a
  comment at the item stating why the wider reach is safe, which the code-shape reviewer reads as
  an argued departure.
- Migration, patch: knowledge-architect asks every target project that its ignore files, or the
  clone's `.git/info/exclude`, ignore the target directory, `target/`: the review skill and the audit
  workflows take each agent's worktree as a slot of the pool of `worktree take`, which deletes a
  slot's untracked files that no such rule covers, a rule of the per-user ignore file not counting,
  and refuses to run, naming the rule to add, where none ignores `target/`. A project with no such
  rule adds `/target/` to its `.gitignore`, or to `.git/info/exclude` in each clone, as the setup
  skill's section "What knowledge-architect asks of a project" lists.
- Workflow, patch: every agent that works in a worktree works in a slot of the pool of
  `worktree`, in place of a worktree the dispatcher adds with `git worktree add` and removes with
  `git worktree remove`: the dispatcher of a review, of a development checkpoint's adversarial
  reviewers and of the design-record auditor of a plan document runs one
  `worktree take --at <commit>` per batch, copies each agent's slot, target directory, scratch directory and build job
  count into its brief, with the instruction to run every cargo command of the project in its
  slot, since the scratch directory a take makes holds a workspace of its own, where such a command
  refuses, and runs `worktree release <take id>` once every finding has its outcome;
  each agent exports `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS` as its brief names them; the
  dispatcher never enters a slot, by `cd` or by an edit; and `worktree prune` and
  `worktree release --force` are the owner's, never run on an instruction of the installed text. A
  test whose result depends on the Cargo configuration, such as a mutation of a configuration file,
  runs in no slot but in a worktree the dispatcher adds outside the main checkout, since Cargo merges
  the configuration of every parent directory and a slot lies inside the main checkout; an
  adversarial reviewer reports such a mutation as not run. The saved
  workflows of the design-record, tripwire and agentic-workflow axes of a project audit take their
  slots themselves, their preflight, setup or check-step agent running one `worktree take`, drop the
  argument `worktrees`, and name each take id in their report and their result, which the session
  releases once the pass's findings have their outcomes.
- Workflow, patch: a second reason to change is no longer a ground for a Component. The
  component-creation skill's section "What a Component is by default" replaces its second criterion
  with three grounds for cutting code out of the Component that would hold it, each for code that
  takes decisions of its own: those decisions are about a domain the holder's purpose does not
  cover; a Component other than the holder uses the code and needs nothing else of the holder,
  counting the users the goals predict and, in a project that publishes, the outside consumers its
  record names, while code one Component alone uses argues no Component by reuse; or the code must
  not depend on something the holder depends on, which only a crate boundary enforces. A second
  reason to change alone, as a new dependency, a new function or a call to an outside interface
  brings, is weighed by the module guidelines. The occasion stated by the design and development
  skills and the code-split scout, and the trigger of the component-creation skill, change with
  it. A project's heads that argue its Components' existence need no change: a session that weighs
  a split or a merge of a Component applies the criteria as they stand.
- Workflow, patch: when a thread of a design discussion closes `approved` or `argued`, the session
  gives each statement of its shape its nearest rival; the thread stays one thread, and the
  partition step groups its statements into decisions before the first head of them is written. Each decision is recorded in one line, its statements, its nearest rival and the fact
  that defeated it: in the thread's subsection of a plan document's decided design, in the commit
  message on the bounded path, and, for a decision with no head, in the message of the commit that
  implements it; a commit that writes a head records no line for its decision. The bounded path's one message to the owner names the nearest rival of each decision the
  proposal carries. The harvest row or the bounded path's commit message states the mapping from
  the thread to the slug of each entry it gave, `#<thread> → <slug-1>, <slug-2>`. A split of a
  head gives every statement of every head it leaves its nearest rival; the decision-record reviewer
  and the design-record auditor report every statement of a head that holds more than one decision
  with its nearest rival and its group, and the reviewer judges a commit line only for a decision
  with no head.
- Workflow, patch: a retrospective reports no finding in the project's file on an item that an
  issue entry of the project already records, or whose fix the session already made, as the
  retrospective skill's section "What it examines" says; a new occurrence of a recorded defect is
  still a finding, the answers to its standing questions are unchanged, and the workflow's file is
  unchanged.
- Migration, patch: the rules on a project's design record gain the principle standard of the
  decision-recording skill's section "A principle, and the standard it meets": a decision whose
  argument states why every future design decision on its subject must follow it is a principle, in
  the root's principles home, and binds as a presumption above a head and below a goal, a head that
  conflicts with a principle without arguing the departure being presumed the defect. A project
  judges its heads by the standard in a pass of the design-record axis, the project-audit skill's
  section "The design-record axis", run after the pin move as the setup skill's section "Moving
  the pin" says.
- Workflow, patch: a design discussion's grounding, a reading of the design before a change and
  the record check of an edit to agent-facing text read the root's principles home whole; the
  decision-record review and the design-record audit judge each principle as a head and against
  the principle standard, and each head against it; a decision the standard admits goes to the
  principles home, with its `**Constrains:**` list, rather than to a Component's design home; a
  `rejected` entry a principle cites goes to the root's `rejected` home, unless a head of a
  Component cites it as its own rival too, which keeps it in that Component's home; and the
  design-conformance reviewer reads the principles home and reports a contradiction of a principle
  the document does not argue.
- Workflow, patch: a design head or a principle may end with a `**Relies on:**` list of the design
  heads and principles it stands on, each also cited in its body, as the decision-recording skill's
  section "What a head holds and how it is shaped" says; adding such a list of references the body
  already cites does not touch the head, and a reversal argues again each head and principle whose
  list names the reversed decision.
- New features, patch: the workspace's Cargo.toml that the setup skill shows and `init --rust`
  writes builds the dependencies at opt-level 1 in the dev profile, `opt-level = 1` under
  `[profile.dev.package."*"]`, the workspace's own crates staying at 0 and debug assertions on: an
  edit rebuilds no dependency, so the build after an edit stays as fast, and the cost is a longer
  clean build. A project may add the table to its root Cargo.toml. The setup skill's section "In a
  Rust project" adds a step for a project whose test suite spends its time in its own Rust code:
  `opt-level = 1` under `[profile.dev]` as well, kept where one development iteration, an edit
  inside a function body, the build of the tests and one run of the suite, is shorter with it.
- Workflow, patch: at every pin move of a Rust project, the session re-takes that development
  iteration with the workspace's own crates at opt-level 0 and at 1, and keeps under
  `[profile.dev]` the level whose iteration is shorter, as the setup skill's section "Moving the
  pin" says.
- New features, patch: the CI workflow the setup skill shows runs on every push to an open pull
  request, a draft included, with no condition on the draft flag, and passes `--ci` to the gates,
  so a test that needs a tool fails where the tool is missing rather than skips; the command needs
  the gates library at 0.12.0 or later. A project may bring its own workflow to it.
- Workflow, patch: the record search, at a design grounding, a design audit and a retrospective
  intake, reads a selection of the record rather than the whole of it, by steps the design,
  plan-execution and retrospective-intake skills state alike: the session writes the title listing
  with `worklist --titles` and dispatches one new agent, the seed reviewer, which reads the title of
  every entry but a goal and, of each entry the search does not read, an issue's trigger and the
  re-entry point it states under a `### Re-entry` or `### Re-entry point` subsection or in a
  paragraph that names it, and a tripwire's firing clause, against the work, opening no entry, and returns the seeds it doubts and the entries the search misses; the
  session makes each such entry a pull-in, read alone, or a seed where the work changes it, writes
  the work list with `worklist --out`, runs the saved workflow `knowledge-architect-record-search`,
  whose one step dispatches the searchers, its `args` being `search`, the directory `--out` wrote,
  `agents`, the agent directories to dispatch, and `findings`, the check's lines for each agent sent
  back, writes each report the searchers return, and runs `worklist --verify` itself, sending a
  failing report back at most twice. The session edits nothing in the tree from the title listing
  until that check passes, and keeps the directories it wrote until the review before the merge. A
  thread opened after the search gets a search whose whole selection is graded against the thread.
- Migration, patch: the saved workflow `knowledge-architect-record-search` takes the `args`
  `search`, `agents` and `findings`, and returns `search`, `reports` and `silent`. A project whose
  own text runs it with the `args` it took before, `scratch`, `work`, `subjects`, `seeds`, `since`,
  `seedsFrom`, `bound` or `maxRounds`, follows in its place the steps of the record search that the
  design, plan-execution and retrospective-intake skills state.
- Workflow, patch: the design-conformance reviewer runs `worklist --left-out` on the search's
  directory its brief names, reads the entries the search left out, and labels a finding on one of
  them "left out by the search"; at the review before a merge, its axis is owed whenever the commit
  message carries the generated lines of a grounding's record search, whatever their verdicts.
- Workflow, patch: the heads a plan document lists as touched, which the design-record auditor
  judges before the work, are those its steps or its harvest change without reversing their
  decision, not those of its harvest alone; a head a step writes into is brought to the rules
  before that step's commit, by a conforming step or in the step itself.
- Workflow, patch: the design skill's two short courses, bounded work and the in-change path, are
  one bounded path, chosen after the grounding and its record search by a test on the scope of the
  change rather than by the number of decisions or by when the work began: every statement of the
  purpose head of each Component the work writes into stays true, no other Component or consumer
  must adapt or gains a new kind of thing to rely on, a mechanical migration keeping the work
  bounded, and the work fits one branch. Each observable change is admitted by a quoted sentence of
  the purpose head, the README or the design home, and each break is stated as a migration
  instruction, in the message that states the class and in the commit message, which the
  design-conformance reviewer contests. The bounded path builds a requested change with no plan
  document, writes and reverses heads at its landing, and records its deliberation in the commit
  message, with no committed transcript; work found unbounded mid-way moves to the full path with a
  record search and a plan document of its own. "In-change path" leaves every installed text. In a
  change no plan document plans, a touched head owes only what the change writes, moves or makes
  false, and each older defect of it is opened as a `deferred` issue whose trigger is the next pass
  of the design-record axis. A Migration entry that names an audit, an axis of the project audit or
  the review of the whole goal set keeps a pin move on the bounded path: the pin move answers it by
  the issue the setup skill opens, unless a gate fails or an installed instruction cannot be
  followed on the existing record until the audit runs.
- Workflow, patch: a project audit acts on a finding an issue entry records, and its repair closes
  the issue, unless the entry holds a reason to wait: the owner's deferral, a trigger or a re-entry
  point naming another occasion not yet occurred, or an issue a pass of the audit opened for a
  finding it did not repair. The verifier marks known only such a draft, and the workflow auditor's
  drafter records the issue in a field `recorded-by`.
- Workflow, patch: the expectations the installed workflow is designed under ship as one shared
  text, hosted by the retrospective and intake skills, the agent-configuration skill and the
  agent-text reviewer, and gain one for every installed text: the owner does not end a session in
  the middle of its work, and recovers a session that ended anyway. The agent-configuration skill
  is loaded when a design discussion decides what an agent-facing text will instruct.
- Workflow, patch: the machine-local instruction file, `CLAUDE.local.md` at the project's root, is
  agent-facing text with a place: the primer's knowledge table routes to it a fact of the machine a
  session runs on that the project's sessions there need and no commit of the project can make
  false, and the agent-configuration skill's section "Where a piece of agent-facing text goes" says
  what enters, when a measurement enters, that the file at the main worktree's root, the first entry
  `git worktree list` prints, is the one read and edited from any worktree, a copy that
  `.worktreeinclude` made being a copy, that a session copies the file into its scratch directory
  before editing it, and that a defect in it is repaired in place, never opened as an issue entry,
  which the turn lists as fixed in the local file. The primer's list of skills and the skill's
  description name the file among what the agent-configuration skill is loaded before editing. The
  agent-facing-text axis of a review judges an edit of it from that copy, and the agentic-workflow
  axis of a project audit reads it, gives a finding on it an outcome of the axis's table, "applied
  in the branch" read as applied in the file and no finding an issue entry, and gives neither the
  committed report nor the pass's commit message more than the count of those repairs.
- Workflow, patch: the primer's two definitions of the escape say that a path of the project that
  its ignore rules cover takes its anchored form, which resolves whether or not the path exists, a
  directory spelled with its trailing slash, while a file of another project keeps
  `path@elsewhere@<project>/<path>`, and the routing reviewer reads an escape on such a path of the
  project as a span the checks cannot see.
- Workflow, patch: the review skill has a commit message carrying a mistake repaired by amending
  only while it is the newest commit and the tree holds no uncommitted work, and otherwise by
  `history reword`, which keeps every tree and leaves uncommitted work untouched, in place of a
  history edit of the branch with a clean tree; the record of a review round that leaves no repair
  commit rewords the branch's last commit the same way.
- Workflow, patch: the default shape of code, which the development skill and the code-shape
  reviewer state, and the shared test Component of the component-creation skill have an integrated
  test drive the crate it tests through its public API as a dependent would, whether that crate is
  in the consumer interface or internal, where it read "as a consumer would", under which an agent
  could owe an internal crate no integrated test, since no consumer uses it.
- Migration, patch: the test of one decision per head changes. Each choice of a decision, a
  sentence that states what is built or excluded, is given its nearest rival; a rule's exception,
  parameter and delivery belong to its head, and any other choice belongs to it when the argument
  that defeats its rival uses only premises the head's argument states. The test is stricter in one
  case: two choices that share a nearest rival, where one needs a premise of its own, are now two
  decisions. A project brings its recorded heads to the new test in a pass of the design-record
  axis, the project-audit skill's section "The design-record axis", run after the pin move as the
  setup skill's section "Moving the pin" says.
- Workflow, patch: the decision-recording skill's new section "How a head is written" holds the
  procedure, in order: the partition step, the slug check, a thread's slugs, the head written to the
  rules, a split's re-run, the scope of a touched head, the record of the decisions and a final
  check that runs every binding rule on each head as committed, then the claim check of the commit
  message. The planning skill runs the same partition step when it assembles a plan document, and the
  decision-recording skill when it writes the record of the bounded path, into the draft of the
  commit message: either way before the first head of the decisions is written.
- Workflow, patch: a decision-record reviewer's finding, and a design-record auditor's draft, on a
  head that holds more than one decision give each group its entry verdict; a group whose reason
  passes the record gate and no placement test is proposed as a comment at its code, and one whose
  reason fails the gate as a deletion, each applied in the branch, never put to the owner.
- Workflow, patch: a head that a plan document's list of touched heads missed owes, in the change
  that touches it, only the statements the change writes, moves or makes false, as a head an
  unplanned change touches does; each older defect of it is opened as an older-debt issue.
- Workflow, patch: before giving an item of a review's report its outcome, the session loads the
  skill that governs it, the decision-recording skill for an item on a design home.
- Workflow, patch: the primer's section "Dispatching work" has a session carry its own work. It
  dispatches an agent where a step of a skill or an agent fixes a dispatch, such as a review, as
  that text says, and where it needs a piece's result and not the reading behind it, such as a survey or
  an investigation, alone or beside independent pieces of the same kind run in parallel; it no
  longer divides the work between itself and its agents so that its context stays for the design.
  A brief gives the task and names the skills that govern it, and decides no shape those skills
  govern. Every dispatch an installed text fixes at a step stays.
- Workflow, patch: a retrospective no longer asks its two standing questions on the division of
  work with agents: work the session carried that an agent could have carried, and an agent that
  came back unfinished or with a report the session could not act on.
- Migration, patch: the planning skill's sections "Working a slice" and "When a plan document
  leaves", and the part of its section "Acceptance criteria" on a criterion at its work's landing,
  move to the new plan-execution skill, under the same slugs, and the design skill's section "What
  earns a head" leaves it for the decision-recording skill's section of the same slug. A project
  whose own files cite either of the two planning sections that moved cites the plan-execution
  skill's section of the same slug in its place; one that cites the planning skill's section
  "Acceptance criteria" cites, beside it, the plan-execution skill's section of the same slug; and
  one that cites the design skill's section "What earns a
  head" cites the decision-recording skill's.
- Workflow, patch: a new skill, plan-execution, carries a plan document out: the grounding and the
  design audit of a slice or of a spec, the work's claims and reviews, the report on each acceptance
  criterion, the harvest, the move of a landed slice's spec under `harvested/` and the deletion of
  the document. The planning skill writes and reviews the plan document alone, and the primer's
  list of installed skills loads the new skill when a slice or a spec's work starts or lands.
- Workflow, patch: the session loads the decision-recording skill before it writes the record of the
  bounded path or any design entry, and before a harvest writes into a design home; that skill's
  section "Three homes" states what the bounded path's commit message holds. The design skill no
  longer proposes to the owner where a decision lands: the decision-recording skill decides it.
- Workflow, patch: the retrospective intake writes each `Outcome` line of an analysis whole on one
  line, never wrapped, since the search for pending outcomes before the merge reads one line at a
  time.

## 0.11.0

- Migration, patch: a plan document under way when the pin moves, whose work is not yet
  harvested, adds to the section "What is already decided" of each live slice's spec, or of the
  spec, the heads its harvest will touch without reversing or rewriting them, each as a reference,
  before its next design audit, which dispatches the design-record auditor over them.
- Migration, patch: the design head that argues a Component's existence, in the root's design
  home, reasons over each default criterion of the component-creation skill and over the signals
  against a split, for a criterion followed why it pays, for one departed from the argument or the
  cost accepted, a rule of the decision-recording skill's section "What a head holds and how it is shaped". A project
  brings its existing Component heads to the rule by a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", whose rules hold that section, run
  after the pin move as the setup skill's section "Moving the pin" says.
- Migration, patch: a design head, a `rejected` entry and a tripwire name no one as the source
  of an argument or of an approval, and record a fork's choice with whose ranking it was, rules of
  the decision-recording skill's section "What a head holds and how it is shaped". A project converts the older
  attributions of its heads and `rejected` entries by a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", and of its tripwires by a pass of
  the tripwire axis, the project-audit skill's section "The tripwire axis", run after the pin move
  as the setup skill's section "Moving the pin" says; a head a change touches is converted in
  that change.
- Migration, patch: a head's title and its slug must not mislead, a rule of
  the decision-recording skill's section "What a head holds and how it is shaped": a title misleads when a session acting
  on it alone would do what the body excludes, adding a member the body does not admit or taking a
  scope its argument does not argue, and a title that leaves something out misleads only where what
  it leaves out narrows what it admits; a slug names the decision and need not carry its
  exceptions, and misleads only where it names the rival, or a decision the head does not take.
  That rule replaces the tests that a title states no more
  than its argument argues and that the slug and the title stay aligned with the full scope of the
  decision, and a title false of the nearest rival it beat is advice that binds no one, no longer a
  finding. A project judges its titles by the rule in a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", run after the pin move as
  the setup skill's section "Moving the pin" says, where a title grown to cover a body may be
  shortened.
- Migration, patch: a tripwire's clause on how sessions follow an instruction no longer fires
  on the same slip recurring in separate pieces of work: a slip, a failure the review of the work
  itself or a check run on that work reports, never fires, however often it recurs, and the clause
  fires only on a failure that passed the procedures of its own work and that a later procedure
  reports, such as an audit, the review of a later branch that reads the text without having
  written it, or a retrospective file the intake receives, a rule of
  the decision-recording skill's section "Recording a premortem's tripwires". A project strikes a clause that
  counts recurring slips by a pass of the tripwire axis,
  the project-audit skill's section "The tripwire axis", run after the pin move as
  the setup skill's section "Moving the pin" says.
- Migration, patch: the alias `x` that the setup skill shows and `init --rust` writes runs the
  maintenance crate in the release profile, `x = "run -q --release -p xtask --"`, since a gate that
  builds in the dev profile can replace the binary that runs the gates, which Windows refuses. A gate
  that runs the maintenance crate leaves that binary in place where its cargo reads the inputs of the
  cargo that built it; under an exported `RUSTC_BOOTSTRAP`, which no gate's child inherits, it does not. A
  project changes that line of the cargo configuration file it keeps under .cargo; its own commands under the alias then run
  with no debug assertions.
- Migration, patch: knowledge-architect asks every target project to run the hand mutation as
  `cargo x mutate`, a command of its maintenance crate: the development skill and the adversarial
  reviewer run each mutation with `cargo x mutate run`. A project whose maintenance crate has no
  `mutate` command adds it, with its dependency on the mutation library pinned at the checker's
  version, as the setup skill's section "In a Rust project" shows, and checks that
  `cargo x mutate --help` runs.
- Migration, patch: knowledge-architect asks every target project to have one gates command whose
  exit code says whether every gate the project owes passes, which the development skill runs
  before each commit, and whose gates run clippy with warnings denied, which turns the
  documentation lints of a published crate into failures. A project with no such command adds one,
  in the shape the setup skill's section "The gates" recommends, and a project whose gate list
  dropped `clippy` restores it.
- Workflow, patch: a plan document is a directory: its `README.md` is what the record
  searches read and holds every condition of a decided thread, its `deliberation.md` the Threads
  and Arguments, its `search/` the generated lines of each design discussion's search and of each
  design audit, committed as `discussion-<n>.txt`, numbered as the discussion is, and
  `design-audit-<n>.txt`, numbered per audit, and its `transcripts/` the trimmed transcript of each
  design discussion that reaches a convergence checkpoint on the full path, as `<n>.txt`, a slice's
  only where such a discussion rewrites that slice alone. A transcript runs from the message where the
  discussion begins to the owner's word on its last checkpoint table, extracted with one
  `transcript show` with `--redact` per session, the last one ending at the owner's word with `--to`
  or `--to-line`, and is committed in the commit that adds or rewrites the plan document, after a
  read of the file that removes every credential and token, the pasted material the owner marks and
  any private data `--redact` left; it is pushed with its branch, with no word of the owner for it. A plan item attributes the
  owner's words, citing the round, and "What is already decided" keeps only the verdicts whose
  outcome changed something, linking the discussion's `search/discussion-<n>.txt` for the rest.
- Workflow, patch: a landed slice is moved under its milestone's `harvested/` in a commit of
  its own after its review, where it was deleted, and leaves with its milestone's directory. No
  commit modifies a file there, or adds one other than by that move, and the standing-state
  reviewer reports a commit of the branch that does. A
  slice audit's search takes as its work the milestone's `README.md` and the slice's, seeds from the
  slice's `README.md`, and takes as `--since` the commit that last changed it.
- Workflow, patch: an issue entry holds the owner's words verbatim where the owner asks it to
  keep them, marked as quoted on the owner's request, as input to a later discussion and never as
  the ground of a ruling; the rest of the entry attributes, as before.
- Workflow, patch: a new agent, the code-split scout, reads a draft
  of a plan document, or the `README.md` of the slice or the spec a design audit reads, and the code
  its work touches, and reports per module and per Component each signal for a split and each signal
  against one, and each part of the work that belongs to no existing Component; it decides nothing, writes its report in its scratch directory with a shell
  redirect, and its report is never committed. The design skill dispatches it at the
  grounding of a discussion that expects its full path, once the draft exists and before the record
  search, each signal in a unit the work writes into opening a thread and each one outside the
  work's area routed as met outside the task; the planning skill dispatches it again at each design
  audit, of a slice or of a spec, where each split the planned steps do not take is a gap.
- Workflow, patch: module guidelines, in the development skill, the code-shape reviewer and
  the scout: a module holds what one review reads against one reference, with signals for and
  against a split, and size a signal only as a file a session cannot read whole. Moving code a change
  does not write, between modules or out of one, is a split, never done inside the change: a step of
  the plan document, or commits of its own before the work. The code-shape reviewer reports a signal
  over code the branch does not write under a heading of its own, for the session to route; a split
  met outside the work is no fix in a commit of its own, since it is a design decision.
- Workflow, patch: a split the work needs is planned as a step before the work or the harvest
  that needs it, or a slice of its own in a milestone, never left to the implementer. A split signal
  over code the work does not write, a doc comment added to it not counting as writing it, that the
  design discussion or the planning weighs and finds the work does not need, and that the signals
  against a split do not outweigh, becomes an issue of kind `design`, whose re-entry point is the
  design or the planning of the next work that changes that code; so does one met where the work is
  implemented or reviewed, where its routing as met outside the task opens an issue, and the
  code-shape reviewer names that kind and re-entry point beside each split signal it reports. An
  outweighed signal owes no issue. The move of a split lands
  in commits that hold the move alone, each building and passing the project's checks. At planning,
  the session runs `worklist --out` with the `README.md` files the design audits will take as the
  work, and plans a split of each design subject the harvest writes into that a notice names; a
  subject split met outside planned work stays a fix in a commit of its own.
- Workflow, patch: the fragment on when to split holds the occasion of a Component's creation
  or split alone, and a new fragment on how to split, in the design and development skills, holds
  the load of the component-creation skill and the signals of a wrong cut. The component-creation
  skill's description and the primer's list name a scout's signal for a Component's split as a
  moment of the skill.
- Workflow, patch: the retrospective's standing question on rules about splitting asks about
  the split of a Component's code into modules and of a design home into subjects, beside the split
  into Components.
- Workflow, patch: the heads a harvest will touch are listed in the plan document's "What is
  already decided", a milestone's in each slice's spec, drawn from a search, not from memory: of
  the heads `show` lists as citing each decision the work changes, and those a grep of the changed
  rule's wording returns in every Component's design home, the list keeps each whose text the
  harvest will change, and a list that keeps none names the search it ran; once the list exists, one design-record auditor agent judges them, as a drafter scoped to the list,
  never the axis's saved workflow, a list of more than 60 heads cut into groups that share a
  calibrated sample; each head it finds non-conformant gets a step that conforms it before the
  harvest, or a slice of its own, an edit that writes no new argument and changes no word of the
  owner being the step's work, a move to the Component the record settles included, one that must
  write what the head's argument does not hold going to the design skill, and one that would relax
  the owner's words going to the owner. Each design audit runs the auditor again over its harvest's
  heads, and a harvest that touches a head its list missed conforms it there and names it in its
  commit.
- Workflow, patch: the decision-record reviewer and the design-record auditor, which host the
  shape rules on a head, report a head that argues a Component's existence and does not reason over
  a default criterion or the signals against a split, or names one with no reason.
- Workflow, patch: the record search runs as the saved workflow
  `knowledge-architect-record-search`, which the install writes under .claude/workflows/, where the
  session dispatched every searcher and checked every report by hand: one agent runs
  `worklist --out` from the workflow's `args`, one record searcher agent per
  directory `agent-<n>` runs in parallel, as many at once as the harness admits and each of the rest
  as an earlier one returns, an agent writes each report returned as text into its `report.md`, and
  one agent runs `worklist --verify`, each failing report sent back to its searcher for at most
  `maxRounds` runs of the check, 3 by default. The searcher's description names the workflow and
  its `args`, and the design skill's grounding, the planning skill's design audit and the intake's
  grounding run it. The session edits nothing in the tree until it returns. A session that cannot
  run it, inside an agent, where the run is refused, or with no opt-in for the Workflow tool, which a
  standing authorization in the user's or the project's instructions gives, dispatches its steps by
  hand from the script.
- Workflow, patch: the session reads each act verdict of a verdict file with its entry, and
  each light verdict as its line, running `show` on one that looks like a downgrade, and carries
  every searcher's closing sections from `closing-sections.md`; the design-conformance reviewer
  reads the verdict files the same way.
- Workflow, patch: after an install that changes the installed files, the session tells each
  installed agent it dispatches for the rest of the session, whose definition the install changed,
  to read its definition from disk and to follow the disk where its copy differs.
- Workflow, patch: a reversal repairs every text that points at or describes the old
  behaviour, the `README.md` of each Component that exposes it included; a plan document's "What is
  already decided" lists, for each decision its work reverses or rewrites, every text that reversal
  will repair, those `show` lists as referencing it and those a grep of its wording returns.
- Workflow, patch: a review records each round, the axes dispatched together and the repairs
  of their findings, in the message of that round's last repair commit, or, where the round leaves
  no repair commit, of the branch's last commit, reworded. A record stays in the commit that holds
  it, and a later round's record names by subject each commit that holds an earlier one, where the
  record of the whole review moved to the last repair commit at each round.
- Workflow, patch: the goal reviewer agent grades a term with two meanings
  in the project `blocks` only where its report names the act an agent taking the other meaning
  would take, and `minor` where the report names no such act, which the stop of a goal review's
  rounds, counting `blocks` findings alone, no longer counts.
- Workflow, patch: a default awaiting the owner is recorded at the harvest like any other
  decision, without waiting for the owner's ruling, since an approval is no ground: a ruling that
  picks another shape is a repair after the harvest. A design head, a `rejected` entry, a tripwire
  and an issue entry name no one as the source of an argument or of an approval, and attribute only
  what a session could not derive from inside the project, a fact, a judgement of what is plausible
  or of expected use, the ranking of a cost no goal ranks, a choice among the readings a source
  permits and an act a goal reserves to the owner, each by where it first came from; a fork's
  choice is written "X over Y: the owner ranked <cost> above <cost>, which no goal ranks", or "the
  session ranked". A plan document's items and a commit message still attribute the owner's
  rulings and arguments.
- Workflow, patch: at a retrospective intake, agents may establish any of the items a to h of a
  finding, its kind, its scope, a better fix, its route and the proposal included, the work divided as
  the primer says of any dispatched work, where only a to c could be dispatched and the session
  re-checked every verdict a proposal rests on. Each agent loads the intake skill whole, with each
  skill of the project that adds to it. An agent's verdict gets the independent verification the
  primer asks of a returned conclusion, by the session or by another agent. The session still decides
  each outcome, and reads itself the goal each finding serves or threatens.
- Workflow, patch: a thread's item in a plan document's `deliberation.md` no longer names the
  durable home that will harvest it; the Harvest section of the `README.md` alone holds each
  thread's home.
- Workflow, patch: for a Rust project, the setup skill's proposal of a crate's CRATES-IO.md
  proposes with it a glob matching each page under `all` in `[walk.citation-free]`, so the check
  reports any reference a page holds.
- Workflow, patch: the setup skill's pin move, step 2, runs
  `<command> changelog knowledge-architect --from <old pin>` after `cargo fetch` and reads what it
  prints, where it read the binary crate's CHANGELOG.md in the registry. The pin move no longer
  gives a case for a project with no Rust, in step 1 or in step 2.
- Workflow, patch: the setup skill no longer gives a project with no Rust a way to run the
  checker: its section "Pin the checker, and decide how it runs" no longer installs the binary into
  a directory of the project's own with `cargo install --locked --root`.
- Workflow, patch: the setup skill's pin move lists, at step 2, each Migration entry that names by
  its title an axis's section of the project-audit skill, such as "The tripwire axis", or the
  goal-setting skill's section "Reviewing the whole goal set", and runs each at step 5, where it
  listed each entry that cited such a section as a reference: the changelogs of the checker's
  crates hold no reference.
- Workflow, patch: a retrospective no longer asks whether the session or a subagent acted as if a
  rule of the primer were absent. It asks instead which instructions, installed or the project's
  own, a review, a check or the session itself caught the session not following before the merge,
  one line each: an installed one in the workflow's file, one of the project's own in the project's
  file. A slip caught before the merge is no finding of a retrospective, and is named in that
  answer alone. A project's intake gives those lines of its project file one section with no
  analysis per line, tallies them by instruction in one issue entry of the project, which it opens
  with the first row, and opens an issue on the delivery of an instruction whose rows come from two
  project files or more.
- Workflow, patch: the setup skill lists what knowledge-architect asks of a project, in its section
  "What knowledge-architect asks of a project", and the setup verifies by reading each ask the
  check does not judge, before it finishes, showing the owner a change for each ask the project
  does not follow yet.

## 0.10.0

- Migration, patch: a goal is a purpose of the project as a whole, a scope that bounds whom or
  what the purposes serve and names the design it excludes, or a ranking between two purposes that
  holds across decisions. Any other statement is design, a Component's purpose included: it is the
  statement of the design head that argues the Component's existence, in the root's design home.
  Every goal sits in the root's goals home, one file or a directory of files behind a `README.md`,
  and no other Component and no location states one. The goal standard, which goal-setting and the
  goal reviewer apply, asks a goal to keep its meaning in the project emptied of its design and its
  code, so it names no part that exists by a design choice, a Component included; to state one
  direction, a question of when, how much or by what means being left to a design head; to rule out
  nothing the owner has not ruled out knowingly, only ruling out what another goal requires being a
  contradiction; to state no measure, what would show it met and how the project pursues it being
  design; and to refine no other goal, a statement grounded on another goal being a design head that
  cites it. A goal's body holds no list of cases, and an example only where the statement alone
  would be read in the wrong direction. The goals home cites only goals and the root's homes of
  registers. The head of the root's goals home states what the project is
  for as a whole and the few definitions its goals share, and restates no rule of goal-setting. A
  project brings its goals to the standard by
  the goal-setting skill's section "Reviewing the whole goal set": each goal of a Component moved to the
  root's goals home or recorded as a design head, the two goals the setup skill proposed for a
  maintenance tool among them; each measure, "It is met while", and each line stating that a goal
  refines another, removed; each Component's goals home deleted, as the `checks` entry on goals homes above says; each Component's
  purpose recorded as the statement of the head that argues its existence; and each reference to a
  goal that moved or left re-pointed.
- Migration, patch: a design head that derives a constraint from a goal states that constraint
  in one sentence beside its reference to the goal, and an intent of the owner cited as a head's
  ground is a goal to draft only where it states a purpose of the project, a scope that bounds one
  or a ranking between two, and is otherwise an argument or a choice at a fork. Run the
  design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", after the review of the whole goal set, which changes the goals the heads cite: it brings each
  head that cites a goal or the owner's intent to these rules in the branch.
- Migration, patch: knowledge-architect asks every Rust target project to carry the maintenance
  crate, whose commands run as `cargo x <command>`, and the setup skill no longer offers a Rust
  project a local install of the checker. A Rust project that runs the checker from a local install
  adds the crate, as the setup skill's section "In a Rust project" shows, and drops the install. A
  maintenance crate adds the dependency `knowledge-architect-mutate`, pinned exactly at the
  checker's version like its other two, and the `mutate` command of that section's main.
- Migration, patch: the setup skill asks a crate the project publishes to warn on
  `missing_docs`, `clippy::missing_errors_doc` and `clippy::missing_panics_doc`, which the clippy gate
  turns into failures: a project adds the `[lints]` tables the setup skill's section "In a Rust project"
  shows to each published crate, and writes the documentation they report.
- Migration, patch: the development skill now covers developing a project's
  Rust code; a project with a development skill of its own cuts it to what is particular to it, an
  overlay that only adds to the installed one.
- Migration, patch: a decision about how Components depend on each other belongs in the root's
  design home only where it constrains more than one of them, and a rule that one Component does not
  depend on another belongs in that Component's. A head of the root's design home that only rules
  out a dependency of one Component is a head in the wrong Component, which
  the project-audit skill's section "The design-record axis" finds.
- Migration, patch: the setup asks every crate to forbid `unsafe` code, `unsafe_code = "forbid"`
  in its `[lints.rust]` table, which the clippy gate turns into a refusal; a crate that needs
  `unsafe` denies the lint instead, allows it at each site with a `// SAFETY:` comment, and warns on
  `clippy::undocumented_unsafe_blocks`, as the setup skill's section "In a Rust project" shows. A
  project adds the table to each crate, its maintenance crate included, which `init --rust` now
  writes with it.
- Workflow, patch: each question a goal-setting batch's record or a review of the whole goal
  set puts to the owner is labelled `G<n>`, numbered within that record.
- Workflow, patch: the goal reviewer grades each finding `blocks`, `asks` or `minor` beside its
  route, and puts a goal's reach to the owner instead of proposing a narrower wording; it reports as
  `blocks` a goal that is no purpose, scope or ranking, a goal outside the root's goals home and a
  measure, and as `asks` a statement that a goal refines another and a clause that closes a question
  of when, how much or by what means; goal-setting's
  reviews in rounds, a draft batch and the whole goal set alike, stop when a round leaves no `blocks`
  finding on wording the previous round read, or put the stop to the owner when that count does not
  fall, or from the second round where every such finding is a contradiction; a goal the owner
  rewords is read in the next round of the same review, whose count goes on; the whole-set review no
  longer stops at a fifth of its first round's count.
- Workflow, patch: a development skill, installed as the development skill: claims with
  tests shown to discriminate by `cargo x mutate`, a default shape of code, in which an integrated
  test drives the project through its public API, the gate, the commit's claim check, the review
  axes for code, the conditional performance step on a declared path, and an optional diff
  mutation sweep with cargo-mutants.
- Workflow, patch: three review agents, the adversarial reviewer and
  the spec-first reviewer, dispatched at development checkpoints, and
  the code-shape reviewer, in the review before a merge, which also sends
  the code-claims reviewer on a diff's statements about code and on the
  documentation of a changed public interface.
- Workflow, patch: a skill for creating or splitting a Component,
  the component-creation skill: the default criteria of a Component, the
  intermediate Component, which holds the design that the Components nested under it share and no
  Rust code of its own, the signals against a split, the mapping of every Component that holds Rust
  code to one crate, the shapes, among them a top-level binary crate and a shared test Component of
  integrated tests, the naming, and the procedure of a creation or a split, which records the new
  Component's purpose as the statement of the design head that argues its existence, in the root's
  design home, and writes no goal for it. The design and
  development skills send a session to it where work belongs to no Component or a Component gains a
  second reason to change, and the setup skill points to it for
  the criteria and the naming. A project with a skill of its own for this activity reads it against
  the installed one.
- Workflow, patch: the decision-recording skill sends a principle on how the code of several
  Components is written to the lowest intermediate Component enclosing them all, or to the root where
  none does, and a principle stated for a kind of Component, or a decision on their shape, packaging
  or layout, to the root; and a reversal's successor to the Component its rule on the owning
  Component gives it, the incumbent leaving its own home in the same change, where the successor
  stayed in the incumbent's Component.
  The primer states that a Component is bound by the design of the root and of every intermediate
  Component enclosing it, so a reading of its design home includes theirs.
- Workflow, patch: the design skill's search of the record runs once a discussion's shapes
  settle, with the draft of the document that will carry the deliberation as its work, each thread a
  subject, and before any thread closes: until then a word of the owner that would close a thread
  leaves it presumed settled, and once the search has run the thread closes on that word, an entry
  the search returns being routed as the primer routes a premise. On the full path the planning
  skill starts there and writes the draft, the spec's sections that carry the design, in the
  session's scratch space; on the in-change path and for bounded work the draft is the commit
  message's. The round after the search states the outcome of each verdict other than `unrelated`.
- Workflow, patch: the record searcher gives each entry a verdict of its register, an action,
  the subjects it is against, a quotation of the entry's text that `worklist --verify` checks, a
  reason, and a question for the owner where only the owner can answer, and closes its report with
  its decisions and what it met outside the task. The session acts on each verdict by its action,
  reads the verdict files or hands them to agents it dispatches, reads an entry whole only where it
  reasons over it, and puts each question to the owner; it no longer reads whole the entries graded
  `bears`, nor lists those graded `may-bear` it left unread. The commit message of an in-change
  deliberation or of bounded work carries the lines of `generated-lines.md`.
- Workflow, patch: the design audit of a slice or a spec runs the search with `--seeds-from`
  its spec, a slice's own and not the milestone document, `--since` the commit that last changed it,
  and the subject `slice-audit` or `spec-audit`; it reads `gaps.md`, where a gap on an entry marked
  `changed-since` is one the spec's design could not have read in its current text, and carries
  `fit-lines.md` in its commit message.
- Workflow, patch: the retrospective intake clusters its findings before its search, and each
  cluster or lone finding is a subject of the search; it acts on each verdict by the act the intake
  states for its action, and the analysis holding a cluster carries the generated line of each entry
  given a verdict against it.
- Workflow, patch: the design-conformance reviewer reads the verdict files of the search beside
  the record and reports a verdict left unanswered; its axis is owed at the merge of a branch whose
  commit message carries a generated line with a verdict other than `constrains` and `unrelated`.
- Workflow, patch: the agent-facing-text standard counts as a structure the work did not need
  only one imposed on what an agent decides by its judgement, that the work can be carried out as
  intended without and that another instruction needs to vary, so a structure a command or the
  checker carries out, which no agent decides, is no such cause for a reviewer, an auditor or an
  intake.
- Workflow, patch: the retrospective asks whether a rule about code or tests, or about
  splitting the project into Components, proved too hard or too strict, or was followed against the
  work's interest.
- Workflow, patch: the standing-state reviewer and the tripwire auditor run no `git fetch`:
  where a horizon names release tags that the repository does not hold, they list the remote's with
  `git ls-remote --tags <remote>`, `<remote>` the remote the main branch is fetched from, and report
  the horizon as not counted, naming `git fetch --tags` for the dispatcher to run in its own
  checkout, as they already did for a shallow clone with `git fetch --unshallow`.
- Workflow, patch: the primer's table of what the owner brings drafts an intent as a goal only
  where it states a purpose of the project, a scope that bounds one or a ranking between two, as
  the goal-setting skill's section "A goal, and what is not one" tests them, and no goal or recorded decision
  already serves it against every rival it is cited to defeat; any other intent of the owner is an
  argument or a choice at a fork. A pick of the owner at a fork is first asked whether it shows a
  ranking between two purposes that holds across decisions, which is then a goal to draft, where it
  was asked whether a missing goal ranks the shapes. A session therefore keeps the owner's reason
  for a shape as an argument in the head, and the project audit puts an intent cited as a head's
  ground on the owner list as a goal to draft only where it is of those three kinds.
- Workflow, patch: a design head that derives a constraint from a goal states that constraint
  in one sentence beside its reference to the goal, as the primer, the decision-recording and design
  skills, the decision-record reviewer and the design-record auditor now say.
- Workflow, patch: a line of a turn's "Decided" section for a decision that turns on a reading
  of a goal, an implementation choice included, names the goal, the reading taken and the rival
  that reading defeats. A decision turns on a reading where the rival would stand under another
  reading the goal's words admit; where no argument ranks two readings that move the work in
  different directions, nothing is decided and the question goes to the owner, per
  the primer's section "Decisions reported at the end of a turn".
- Workflow, patch: goal-setting drafts the goals of the project, in the root's goals home,
  and no longer a Component's: its occasion "a Component has no goal" is gone, and the setup skill
  asks for the project's goals, no longer for one goal per Component, and has each Component's
  purpose recorded as step 3 of the component-creation skill's section "Creating or splitting"
  says. Goal-setting's first step asks the owner what the project is for and for whom, what it is
  not for, and which comes first where two purposes compete, where it asked what would show that it
  fails. A
  goal also leaves its home when the owner rules that it is no purpose, scope or ranking. The design
  skill's grounding reads the root's goals home alone.
- Workflow, patch: the setup skill proposes to the owner two shapes for a maintenance tool,
  the one command whose verdict decides whether a branch may merge, and a command of the tool for
  each repeated local mechanical task, which a project that adopts one records as a design head,
  where it proposed them as two goals of the tool.
- Workflow, patch: before a design head is written, or judged to hold one decision, each of
  its statements is given its nearest rival, so a writer or a reviewer finds every decision a head
  bundles in one reading.
- Workflow, patch: the session that merges a pin move puts each audit or review the move owes
  to the owner in the message that reports the merge, its default to run it next; the `todo` issue
  holds it where the owner defers.
- Workflow, patch: an audit pass's verifiers read the report file of every earlier pass of
  their axis, of any audit, which the axis's saved workflow finds by its path; `history` names only
  the commits of this audit's passes.
- Workflow, patch: where the harness refuses an audit's report step the write of its report
  file, the step returns the report as text instead, and the run's result carries it as `reportText`, with
  `report` null; the session writes it to a file of the run's scratch directory before verifying it. The run's result names the count of groups
  whose verifier returned `groupsVerified`, and in the agentic-workflow axis `auditorsVerified`,
  where it said `verified`.
- Workflow, patch: goal-setting commits the drafts of a batch of more than three goals with
  the batch's record in docs/goal-reviews/ at each round, instead of leaving them uncommitted until
  the owner rules, so each round's goal reviewers read them at a commit; the commit that writes the
  owner's last answers into the record records the ruling.
- Workflow, patch: goal-setting commits the record in docs/goal-reviews/ with the owner's last
  answers before the goals the owner ruled last are written; the commit that writes them, or a later
  one, deletes it.
- Workflow, patch: the primer asks that a number measured in another project name that
  project, beside the machine it was taken on.
- Workflow, patch: the record searcher runs `worklist --check` on its own report, and repairs
  each finding, before it returns.
- Workflow, patch: every installed agent holds `Write`, and states that it edits nothing in
  the project's tree and writes only in the scratch directory its brief names.
- Workflow, patch: a reviewer writes its report to the path its brief names, through the
  shell, and returns it whole as text; the dispatcher builds the record of the review from the
  files and no longer saves each report by hand. The report steps of the saved audit workflows write
  their report through the shell too.
- Workflow, patch: where a branch's work begins at a line the owner did not type, the brief of
  the transcript reviewer names the owner's last message before it and that line's number, and the
  reviewer extracts the session from that line with `transcript show --from-line`.
- Workflow, patch: a primer section, "Dispatching work", has a session judge how the
  work is divided between itself and the agents it dispatches, by the relations between the pieces,
  with no threshold of size or kind; a dispatched agent carries the whole piece its brief gives it;
  and a conclusion that comes back gets an independent verification, by a session other than its
  author, before the session acts on it, and one is enough. Point 3 of
  the planning skill's section "Working a slice, and the work of a spec" points to the section where implementation
  starts; the admission standard admits a dispatch an instruction fixes only on a property of the
  step that holds whatever the task's size; and the retrospective asks three more standing
  questions, on work the session carried that an agent could have carried, on an agent that came
  back unfinished or with a report the session could not act on, and on a returned conclusion that
  proved wrong after its independent verification or was verified again where no skill asked.
- Workflow, patch: the retrospective asks three more standing questions: whether the session
  set up or changed a tool or a procedure that makes the project's development more efficient or the
  project better, with the part the session finds generic and whether the version used ships it;
  whether a review, the owner or a later step found a register entry bearing on the work that the
  record search had not returned, and why the search missed it; and, for each branch merged in the
  session, the review rounds, the commits that repaired a review's findings and the owner's
  corrections of drift.
- Workflow, patch: the retrospective and its intake know a fourth kind of defect, **needless**:
  an instruction whose cost neither the session's result nor its stated reason needed. The shape of
  a repair weighs a cost one session met against every other occasion the instruction serves before
  removing or narrowing it, and moves an instruction needed only at some moments to the text loaded
  at those moments.

## 0.9.0

- Migration, patch: a project that serves the `claude` harness adds
  `"env": {"SHELLOPTS": "pipefail"}` to its checked-in `settings.json` of the `.claude` directory, merged
  with what the file holds, as the setup skill's new section on the harness's shell writes it. Every shell the
  harness starts then fails a pipeline when any of its commands fails, so a command chained after a
  piped check does not run over a failing verdict. `head` cutting a producer short then exits 141,
  and a `grep` that matches nothing fails its pipeline.
- Migration, patch: every tripwire of a project meets the new standard on what earns a
  tripwire, and carries a fourth line, `**Watches until:**`, naming the occasions after which it
  leaves unfired. Run the tripwire axis of the project audit,
  the project-audit skill's section "The tripwire axis", which gives each entry its horizon, a
  rewording or its deletion, applied in the branch and listed in its report; only a removal on the
  doubt's weight goes to the owner.
- Migration, patch: the rules on what else a design head holds and how it is shaped leave the
  primer's section on design heads for the decision-recording skill's new section "What a head holds and how it is shaped". A project's text that cites
  the primer's section "Design heads" for one of them, such as the alignment of a slug, present tense or one
  decision per head, cites the decision-recording skill's section "What a head holds and how it is shaped" instead;
  the primer's section "Design heads" keeps what earns a head, whether a reason belongs in a head or in a comment,
  and what a head stands on.
- Migration, patch: a head that cites the owner's words as its ground is read by the new rule
  on what a head stands on: an approval is no ground, a pick at a fork is recorded in a weak form,
  and an intent is drafted as a goal. Run the design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", which re-grounds each such head in
  the branch, and puts each intent on the owner list as a goal to draft.
- Migration, patch: a plan document under way whose acceptance criteria await the owner's
  ruling drops the ruling and their `AC` labels; a criterion whose failure a test, a gate or a review
  would report becomes a claim of the step that builds it.
- Migration, patch: a project whose own text cites `knowledge-architect-standing-entry-searcher`
  or `knowledge-architect-design-entry-searcher` by its reference rewrites the citation to
  the record searcher agent, which replaces both.
- Migration, patch: every goal of a project meets the goal standard of eight rules the
  goal-setting skill now states: one outcome the owner intends, one reading, nothing ruled out that
  the owner has not ruled out knowingly, one intent, no contradiction with another goal, a measure in what the project builds, a refinement that neither widens nor contradicts its parent, and an
  exclusion only where it names the design it excludes. Run the review of the whole goal set,
  the goal-setting skill's section "Reviewing the whole goal set": it runs in rounds, each with one goal
  reviewer per set of goals and one on the whole set, the owner answering between rounds, its record
  committed in docs/goal-reviews/, until the owner stops it or the count falls to a fifth of the first
  round's; then it puts every goal to the owner with its boundary block, the goals in the tree and
  the blocks in the record, ruled on the batch. The pin
  move runs it in a branch of its own, as it runs an audit axis.
- New features, minor: `cli::init`, `cli::InitArgs`, `cli::NewComponentArgs`, `cli::Vcs` and the
  command enum's variants `Init` and `NewComponent`; and the agent-skills crate's `SNIPPETS`, the
  files the setup skill's Rust section shows.
- New features, patch: the project audit gains its tripwire axis, with the tripwire auditor agent and the saved workflow `knowledge-architect-tripwire-audit`.
- New features, patch: the primer's last section, "Terms the workflow coins", defines in one sentence,
  with a pointer to its home, each coined term the primer uses, and separates the senses of a word
  the workflow uses in more than one; a project's own text can cite it.
- New features, patch: the goal reviewer agent judges goals against
  the goal standard, in a draft, a whole-set and a merge mode.
- Workflow, patch: a session loads the design skill before starting a change the owner asks
  for or proposes, unless a plan document, an outcome the owner ruled in an audit, an intake or a
  review, a design head or a failing test already states what the owner asks for or proposes, or the change decides nothing: a request
  or a proposal of the owner no longer counts as a settled design.
- Workflow, patch: the primer's list of installed skills opens with an instruction: load the
  skill of a moment the list names, with each skill of the project that says it adds to it, and
  follow them whole, a section found by a search not being the skill; a skill from outside the
  installed set and the project never takes their place. The list's closing line on the project's
  own skills is folded into it.
- Workflow, patch: an item met outside the task whose fix lies in the installed text or in
  the checker, and not in what the project adds to them, goes to the retrospective's workflow file,
  never to a fix of the project nor to an issue entry of it but the one beside a pointer no checked
  form expresses, as the primer's section on it now says.
- Workflow, patch: the two goals the setup skill proposes for a maintenance tool meet the goal
  standard. The goal on one command names the gates of the project's list, the rebase check run only
  when asked; the goal on repeated tasks takes the mechanical tasks of several steps that the
  project's own instructions ask at a recurring moment, or whose procedure they fix, while a task the
  installed text asks of every project, with no procedure of the project's own, is the checker's.
- Workflow, patch: the transcript reviewer, and the subagent that assembles a plan document,
  extract a session with `klarch transcript show` instead of writing a script, and find each session
  with `klarch transcript list`, never by a session identifier; a reviewer lists under "Met outside
  the task" each line the command's header reports as not recognised.
- Workflow, patch: the standards a session applied by reading a pointed section whole are
  copied into each text that applies them: the rules on design heads, the admission standard,
  the retrospective's file format and kinds of defect, the decision-recording skill's rules on the
  Component, rejected designs, the deliberation and a reversal, the audit's outcomes, the rule that
  a skill is self-sufficient, and the trigger test. The rereads of the primer's section on design
  heads are gone; the reviewers and auditors that judge by these standards hold them.
- Workflow, patch: a size cost of agent-facing text is weighed in the context of the
  sessions that load it, never by the text's length, a rule the primer states, and every text that
  holds the admission standard's shape of a repair.
- Workflow, patch: the setup skill names `klarch init` as how a project is created, and
  `new-component` as how a Component is added; its Rust section shows the virtual workspace a
  project gains, and says `init --rust` writes its blocks but the continuous integration workflow.
- Workflow, patch: a plan document is deleted in a commit of its own, after the review before
  the merge has read the tip that holds it, where it was deleted in the commit that completed its
  harvest; that commit counts among the review's repairs, as does a commit landing after the review
  on the owner's answer to one of its items or to meet a gate.
- Workflow, patch: every review brief asks the reviewer to end its report with a line asking
  the dispatcher to save it whole, and a general-purpose reviewer returns its report as text; the
  record of the last transcript review's items is the message of its own repair commit, and the
  review ends with the repairs of the decision-record review of those repairs.
- Workflow, patch: the primer asks for `commits <main>..HEAD` after each commit, and explains
  the two repairs `check --fix` names when it refuses.
- Workflow, patch: a pin move whose Migration entries cite an audit axis opens one `todo`
  issue per owed axis, in the root Component, which the audit's commit closes.
- Workflow, patch: a premortem's causes are no longer put to the owner. At the end of the work
  that implements the decision, the session judges each cause by the tripwire standard, records
  those that pass, and lists every cause with its outcome in its turn's "Decided" section and in the
  harvest's or the in-change commit message; the owner reads it and contests an outcome with a goal,
  a fact or an argument. The `T` label is gone.
  A recorded tripwire's wording, scope and removal are the session's under the standard, listed in
  "Decided"; a removal on the doubt's weight alone is the owner's. The owner's word admits and keeps
  no tripwire the standard refuses.
- Workflow, patch: a cause becomes a tripwire only where its failure is silent, its evidence
  lands in the tree, the history, an audit report or a received retrospective file, it is what the
  decision forbids, and a number in it has a basis; one slip a review repaired fires none.
- Workflow, patch: the standing-state reviewer asks of each tripwire whether its horizon has
  passed, and the decision-record reviewer judges each tripwire a branch adds by the standard and
  looks for every premortem cause's outcome in the branch's messages. A relocation, a commit whose
  added lines are exactly the lines it removes, is no occasion of a horizon. In a shallow clone, the
  standing-state reviewer and the tripwire auditor report each horizon they could not count, and
  that `git fetch --unshallow` in the dispatcher's checkout makes it countable.
- Workflow, patch: an acceptance criterion is admitted only where its failure is silent, its
  firing would show the decision it guards wrong, and a number in it has a basis; a check whose
  firing would show the work unfinished is a claim of the step that builds it. No criterion is put
  to the owner, and the `AC` label is gone; a value a criterion's basis leaves open is listed among
  the defaults awaiting the owner. A criterion that fires opens a design discussion with the owner
  on the decision it guards, where the measurement, the argument and the owner's forks each answer
  their part.
- Workflow, patch: the owner changes a decision through a goal, a fact or an argument; no word
  decides against an argument without one. The design skill's owner decides a fork and contests any
  closure, "Stop" ends a discussion and decides nothing, a reopening decides nothing until a goal, a
  fact or an argument backs a new pick, and a bounded default is stopped, or redirected with a
  reason. The expectation set says the same, and adds that the owner states the project's long-term
  intent as goals.
- Workflow, patch: a design head stands on its argument, and what the owner brings lands by
  its kind: a fact as a premise, an intent as a goal, an argument on its merits, an approval as no
  ground. A choice at a fork is recorded in a weak form, the session's when the owner approved its
  default and the owner's when the owner picked, and reopens without the owner on an argument or a
  fact that ranks the shapes and that the fork's record does not hold. Entry test 4 is gone: the
  owner's intent is drafted as a goal, and its `Q` questions with it.
- Workflow, patch: the transcript reviewer reports a ruling of the owner only where the record
  reverses it, relaxes it, turns its direction or attributes to the owner what the owner did not
  decide; a refinement in its direction is no finding. The rules on heads, the record reviewers and
  auditors, the plan reviews and the retrospective read an approval the same way.
- Workflow, patch: the retrospective's version line names the main commit the session's tree
  held when its work began; a retrospective intake reads whole the entries its proposals rest on,
  every issue and tripwire its search grades `bears` or `may-bear` and every `bears` entry, and lists
  the rest of what its search grades as bearing as not read; a finding already repaired or recorded takes a short section.
- Workflow, patch: one installed agent, the record searcher, replaces
  the two searchers. The design skill's grounding, once the session has read the record, grepped it
  and drafted and challenged the shapes, with the problem and those shapes as the work, the design
  audit of a slice or a spec and the retrospective intake each run `worklist`, dispatch one searcher per agent directory, and check
  the reports with `worklist --verify`, again for a later thread or a proposed fix on a subject the
  first work did not cover; the design audit now reads the design entries and the `rejected` entries
  too.
- Workflow, patch: the decision-recording skill, the decision-record reviewer and the
  design-record auditor state when a subject of a design home is split: when `worklist` names its
  cluster above the bound, or when its heads answer questions about parts that change apart. The
  project audit's design-record axis and the decision-record review report a subject to split.
- Workflow, patch: a design session reads whole the entries its search grades `bears`, and an
  entry graded `may-bear` only where a proposal touches it, from the files `worklist --verify`
  writes; it lists the others with the searcher's reason as not read, in the plan document, or in
  the commit message of an in-change deliberation or of bounded work. A searcher grades `may-bear` only on a named
  doubt, an element of the change and a sentence of the entry; an entry that only shares the work's
  subject is `unrelated`.
- Workflow, patch: the design skill's grounding and the design audit seed the record search
  with decisions only, never a goal, the grounding with those the problem and the drafted shapes rest
  on or may change; a goal a discussion sets is no part of its search's work.
- Workflow, patch: the design-conformance reviewer reads whole every entry a plan document
  lists as not read, issues and tripwires included, and runs at the review before the merge of a
  branch whose commit message lists such entries.
- Workflow, patch: the design skill checks a thread's candidate slugs with one call of
  `klarch id`.
- Workflow, patch: the retrospective asks one more standing question: whether the session or
  a subagent wrote a script, or carried by hand over several steps, a mechanical task the installed
  workflow asks of it.
- Workflow, patch: before proposing a fix or any other change to code, a session reads the
  record of that code: the entries its comments cite, the entries that cite its file, listed by
  `klarch show path@<anchor>@<file>`, the heads on its subject in its Component's design home, and
  the entries on it in its `rejected` home, per the primer's new subsection in
  the primer's section "Verify before relying". A fix that would contradict a head, or bring back a rejected
  design, goes to the design skill.
- Workflow, patch: goal-setting dispatches the goal reviewer before every ruling of the owner,
  on the whole batch of new and reworded goals with every relevant statement of the owner, again on
  every rewording and on every repaired draft; the owner sees each goal with its boundary block, the
  cases it rules out and admits and the sibling goals it touches, and each contradiction between the
  owner's statements and a goal at the top of the draft.
- Workflow, patch: a goal-setting batch of more than three goals is drafted in the goals homes
  of the working tree, its boundary blocks and the reviewer's findings in a record under
  docs/goal-reviews/, and the owner rules on the batch as the tree holds it, naming each goal dropped
  or reworded; three goals or fewer are shown in the message and ruled by slug.
- Workflow, patch: a goal's body has no bound of two to four sentences any more: it holds what
  the goal standard asks of it, in short sentences, and a list where it names the members of a set.
- Workflow, patch: a goal's wording proposed in another activity, a plan's default, a review's
  repair, an audit's item or a design discussion's goal, is ruled as its own item under
  goal-setting, never by a word given on a batch of other items.
- Workflow, patch: the review before a merge owes the goals axis, the goal reviewer in its
  merge mode, when the diff adds, rewords or removes a goal.
- Workflow, patch: a goal's wording that rules out what the owner has not ruled out knowingly
  is a finding of the transcript reviewer, of a plan review and of the retrospective, though a
  stricter refinement of any other ruling stays none.
- Workflow, patch: the retrospective intake decides each finding's outcome that the goals,
  the record, the code or the sources settle, and puts to the owner only a goal, a fact only the
  owner holds, a fork, a contradiction or a publication. Its analysis keeps one section per finding,
  each `Outcome` line saying who holds it, and is committed as soon as it is written; the work
  proceeds on defaults, and the branch merges once every owner item is ruled. A handled file is
  marked and moved where the owner's instructions name a place, never deleted.
- Workflow, patch: the admission standard's fragments no longer send to the owner a growth
  of instructions, a provable gap's fill or an instruction no agent performs. A set of
  repairs that adds instructions is reported to the owner with its net count, and only a project
  audit's pass waits for the owner's word on that growth; a provable gap is filled from the fact it
  names; an instruction no agent performs is deleted where the record settles that its act is no
  longer wanted, and otherwise goes to the owner.
- Workflow, patch: the design audit of a slice no longer stops the slice at a choice between
  shapes that the plan documents leave open and that defeats no decided design: the choice is put
  to the owner with a default, built, and the branch merges once the owner rules.
- Workflow, patch: the review before a merge sends the decision-recording axis when a decision
  about how the project is built was made, reversed or harvested, whether or not it earned an
  entry, or a tripwire was added, and not for a change that only relocates or rewords recorded
  decisions.
- Workflow, patch: a `rejected` entry whose reason another design defeats in part stays
  `live`, its reason narrowed to what still holds, and the head of that other design cites it.

## 0.8.0

- Migration, patch: the section `outcomes` of the project-audit skill, "Outcomes", and the section
  `keep-or-change` of the design skill, "Keep-or-change (evaluating an incumbent design)", each take
  a new slug, the one its heading carries in the skill as this version installs it; neither title
  changes. Rewrite each reference to either.
- Migration, patch: the primer states the checker's model, the verification rules, the
  rules of working prose and the checker's CLI facts, the staged check before each commit among them,
  in the primer's sections "The project's documents and how they are checked", "Verify before relying" and "Working prose". A project's
  root CLAUDE.md that restates any of these deletes its copy: the primer and the root CLAUDE.md are
  one text, and a duplicate inside one text fails the need test of
  the agent-configuration skill's section "What enters agent-facing text, and how a change to it is shaped". The setup skill no longer
  recommends that the root CLAUDE.md state the staged check. A hand-written list of the project's
  anchors in the root CLAUDE.md can be deleted too: `anchors` prints it from the manifest. Then run
  the agentic-workflow axis of the audit, the project-audit skill's section "The agentic-workflow axis".
- New features, patch: `knowledge-architect-design-entry-searcher` reads the goals, the design
  entries and the `rejected` entries of one Component whole and grades each against a piece of work:
  `bears`, with the relation `constrains`, `may change` or `may bring back`, or `may-bear`, listing
  every entry it read.
- New features, patch: the retrospective-intake skill analyses a project's own
  retrospective files, several at once, finding by finding, and the owner rules one outcome per
  finding: handle now, open an issue, sent upstream, or no change with the reason. Its grounding
  sends the standing-entry searcher and the design-entry searcher. Once every outcome is carried
  out, the intake marks the project file it analysed as analysed.
- Workflow, patch: the setup skill shows how a project declares a register of each shape,
  heading, file and directory, attaches it to a Component or to a location, and uses `dir = "."`,
  so an adoption can propose one for records the built-in registers do not hold.
- Workflow, patch: a design discussion's grounding sends the design-entry searcher beside the
  standing-entry searcher, one per Component the question touches, and again for a thread whose
  subject the first search was not given; its first round names the entries graded `bears`, and a
  plan document lists them under "What is already decided". A design head cites the `rejected`
  entries its argument covers, and a `rejected` entry names no winner as such.
- Workflow, patch: a plan document's status section names each transcript it was assembled
  from by the message where the discussion begins in it, and no longer by the transcript file's
  path, which holds the session identifier and the machine's home directory.
- Workflow, patch: before each commit, a session lists the factual claims of the commit's
  message and checks each against the tree; a design discussion's grounding opens by reading
  the primer's section "Verify before relying" again.
- Workflow, patch: a retrospective's project file no longer becomes issue entries directly.
  It waits where the files went until the owner hands it to an intake, which writes an analysis
  into docs/retrospective-reports/, commits it with the owner's rulings, and deletes it once its
  last outcome is carried out. A finding whose fix lies in the installed text or in
  the checker is added to the retrospective's workflow file, or to the issue that carries it
  upstream.
- Workflow, patch: a retrospective's project file names the project's main commit, the
  branch and whether the tree held uncommitted changes, so that an intake reads the blamed text as
  the session read it; the workflow file names them only where the project builds the checker from
  source.
- Workflow, patch: each step of a spec's implementation sequence states its Claims, as a
  slice's entry does, so the commits that land the step name claims the spec holds.
- Workflow, patch: a plan document is read again by its reviewers after its decided design
  changes by a ruling of the owner, as after a design session that converges.
- Workflow, patch: the dispatcher of a review saves each reviewer's report in a file outside
  the project as it arrives, and builds the record of the review from those files.
- Workflow, patch: a head is touched, and brought to the rules on heads, when a change adds or
  removes a reference in it; only re-pointing a reference to a renamed entry or a migrated form
  leaves it untouched.
- Workflow, patch: a record of a deliberation names a skill or an agent that its work removes
  or is still to create by its bare name in backticks, as it names such an entry by its bare slug.
- Workflow, patch: a plan document numbers its argument items `arg-1`, `arg-2`, and so on.

## 0.7.0

- Migration, patch: a design head, a commit message, a tripwire and an issue entry attribute a
  decision to the owner instead of quoting the owner's words verbatim, which stay in plan documents
  and in committed files that leave; entry test 4 and a head whose ground is the owner's attribute
  that ground. A head already holding a quotation is converted when a change touches it; the
  design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", brings a project's heads to the rule.
- Migration, patch: the sections `repair-standard` of the project-audit skill and
  `content-and-style` of the agent-configuration skill are replaced by one section of the agent-configuration skill, "What enters agent-facing text, and how a change to it is shaped"; a project's own text that
  cites either section cites it instead.
- Migration, patch: every statement of a project's own agent-facing text, its `CLAUDE.md`
  files, skills and agents included, meets the need test of
  the agent-configuration skill's section "What enters agent-facing text, and how a change to it is shaped". The primer and the root
  `CLAUDE.md` that imports it are one text, so a root sentence that the primer states too fails as
  a duplicate, and the primer's copy stays. The agentic-workflow axis of the project audit,
  the project-audit skill's section "The agentic-workflow axis", brings a project's text to it.
- Workflow, patch: before finishing a change that edits a design head, whatever the edit,
  the decision-recording skill runs `show` on the head, reads every text that cites it, and
  re-reads the head's whole body against the change.
- Workflow, patch: a session answers from its source a question that a specification's text,
  a measurement or the argument from the goals and the record answers, cites the source and tells
  the owner, instead of asking; the owner is asked about a goal, a fact only the owner holds, a
  contradiction no argument resolves, an action that cannot be undone, and a choice between shapes that all survive the
  argument. An answer of the owner on a reading that a source contradicts gives way to the source at
  once, with the owner told, instead of being put back to the owner. A ruling of the owner whose
  premise proves false, or a contradiction met outside the task, holds the part of the work that
  rests on it until the owner answers, instead of proceeding on a default. A divergence between a
  design head and the code holds nothing where the head stands: the code is fixed or an issue
  opened, and the work builds on the head; it holds its part only where the head's argument is
  found defeated, while the head's reversal is decided, by the owner where it is a fork or the head
  rests on the owner's words. A turn that decided
  something the owner could have decided ends with a "Decided" section. A project whose own
  instructions override the primer's section "The owner's word and its premise" to apply a source over an answer of the owner
  can remove that override.
- Workflow, patch: the transcript reviewer checks the scope of a ruling of the owner only for a
  question the owner answers, and reports an answer on a reading or a fact that a record calls the
  owner's ruling. A design head that stands on its argument is reversed with the owner's approval
  only where the reversal is a fork.
- Workflow, patch: in a design discussion, a thread whose rivals all lost to a named fact or
  binding constraint closes on its argument, in the new state `argued`, shown for the owner to
  contest; a fork, two shapes that both survive the argument, or another question the primer
  reserves to the owner, waits for the owner's word.
  Bounded work builds its default after its one message instead of waiting for the owner's word, and
  a factual question goes to the owner only for a fact the owner alone holds.
- Workflow, patch: a default or a finding of a plan review, of a review or of an audit that the
  record, a measurement or a source settles is decided by the session and reported, not listed as
  awaiting the owner; an audit puts a rule read two ways on its owner list only where no record
  states the reading; the setup of an existing project places a document a row of the knowledge
  table fits, and asks the owner only about the others.
- Workflow, patch: a session that writes or judges agent-facing text, a review, an audit, a
  retrospective's proposal or a skill moving text included, applies one standard: it names, for
  each statement, the act an agent would do differently without it, and a statement for which none exists leaves as the standard's outcome table gives: deleted
  when it carries no instruction, such as a narration of where an instruction came from, and put to
  the owner when it is an instruction. It shapes each repair as that standard's repair section
  says: at the cause, with the instructions it adds and removes counted and its nearest rival
  named; where the repairs applied together add more instructions than they remove, the owner is
  told the net figure and rules on it before any is applied.
- Workflow, patch: the retrospective opens the workflow's issue on the repository's new
  address, <https://github.com/teoboutin/knowledge-architect>.
- Workflow, patch: an instruction about how an agent behaves is added to a project's own
  agent-facing text only on evidence from real use, as for the installed text; a predicted gap
  becomes an issue entry instead.
- Workflow, patch: a review whose diff adds to or changes agent-facing text dispatches a new installed agent, the agent-text reviewer, which judges each statement
  against that standard.
- Workflow, patch: the agentic-workflow axis of the project audit gains a lens, L9, which
  reports statements that fail the need test; its findings are deleted, moved to a comment of the
  source, or put to the owner, as the standard's table gives.
- Workflow, patch: a record of a deliberation, a plan document, an audit's report file or a
  commit message, names an entry its tree does not hold, nor, for a commit message, its first
  parent's, removed or renamed by the work or still to be created by it, by its bare slug in
  backticks, instead of a description in words, and a renamed entry's old slug carries the reference
  to the entry under its new slug beside it; the audit's report file does so for the entries its
  pass removes, renames or creates.
- Workflow, patch: a branch that builds a default put to the owner merges once the owner has
  ruled on it, an acceptance criterion awaiting the owner included; the session puts every default
  still open to the owner by the merge at the latest, and the work goes on with the default
  meanwhile.
- Workflow, patch: the design-record axis of the project audit judges the session's
  application of a pass in a second run of its saved workflow, `from` set to `application` and
  `applied` to the application's commit: every head and rejected alternative the application
  changed, with the tripwires and issues that cite it; and the run's check judges a proposed retitle
  as it judges a created head.
- Workflow, patch: before finishing a change that writes into a design home, the
  decision-recording skill applies every test of the primer's section on design heads again to each
  head the change writes or extends, and reads the owner's words beside each attribution of the owner
  it writes, checking that their scope and every hedge are kept.
- Workflow, patch: the commits of a slice or a spec name each claim of its spec with its test
  and its outcome, and a claim over every site of a corpus is tested by reading the corpus, not by a
  phrase search alone; the slice's design audit reads the tripwires of the milestone document's
  premortem against the planned code.
- Workflow, patch: a commit message that states a plan a later commit of the branch changes is
  not reworded when the later commit's message names the change.

## 0.6.0

- Migration, patch: the installed skills and agents no longer number their sections, and cite
  each other's sections by reference, as `skill@<name>@<slug>`. A project's own text that cites a
  section of an installed skill or agent by its number cites it by its reference instead.
- Migration, patch: the decision-recording skill's section "Does it earn a document entry at
  all?" leaves it; its content
  is in the primer's new section on design heads. A project's text that cites that section of the
  skill cites the primer's section "Design heads" instead.
- Migration, patch: the design homes and the rejected alternatives a project holds are brought
  to the rules of the primer's section "Design heads" and to its new entry test 2, by running the design-record
  axis, the project-audit skill's section "The design-record axis", after the pin moves.
- Migration, patch: the decision-recording skill's section on a premortem's tripwires becomes
  a section of a new slug, the one its heading carries in the skill as this version installs it,
  titled today "Recording a premortem's tripwires", the one home of when and where any
  tripwire the owner ruled on is written, a parked thread's included. A project's text that cites
  the old section cites the new one.
- New features, patch: the project-audit skill audits a whole project on one
  axis, as opposed to a review of a diff, and its first axis, the design-record axis, re-applies
  the rules on design heads, on the Component a head belongs to and on rejected alternatives to
  every entry; the design-record auditor agent drafts its verdicts, one
  per entry, in groups calibrated on a shared sample, and verifies another auditor's drafts. A pass
  of that axis is one run of the saved workflow `knowledge-architect-design-record-audit`: it lists
  the entries, cuts the groups, drafts, compares the sample's verdicts, verifies the drafts, checks
  each head a proposed edit creates, maps the findings that touch one paragraph or one slug and
  the tripwires and issues an edit would leave false, and writes a report the session verifies.
  Its second
  axis, the agentic-workflow axis, reads every instruction the harness delivers, the root CLAUDE.md,
  the installed skills, agents and primer, and the project's own skills and agents, as one whole,
  for instructions a session cannot follow; the workflow auditor agent
  drafts its findings through eight lenses, each agent reading the whole corpus, one of them
  comparing what the reviews and the audits count as a finding, and the findings on the installed
  text go into a file for the workflow's maintainers. The confirmed findings are
  grouped by cause and repaired by cause, a pass whose repairs add more instructions than they
  remove goes to the owner with its net figure. A pass is one run of a saved workflow for Claude
  Code's Workflow tool, `knowledge-architect-agentic-workflow-audit`: it drafts, verifies the drafts
  adversarially, clusters the findings by cause, proposes the repairs and writes a report the
  session verifies before the owner list; a session without the tool runs its steps by hand.
- New features, patch: the shipped set holds saved workflows of Claude Code's Workflow tool,
  installed as `.claude/workflows/knowledge-architect-<name>.js`; each declares its installed name
  as the name the harness calls it by.
- Workflow, patch: every level-two heading of the installed skills, agents and primer carries
  a slug, and the setup skill and the agent-configuration skill state that the root CLAUDE.md and a
  project's own skills and agents carry one too, and that a subagent's file name equals its
  frontmatter `name`.
- Workflow, patch: the setup skill recommends `check --staged` after staging and before each
  commit, and the issue-tracking and planning skills name `index --staged` and `check --staged` for
  a commit of part of the working tree.
- Workflow, patch: the rules on what a design head records and how move into one section of the primer, "Design heads", which every session holds; the decision-recording skill keeps
  the procedures of recording and opens by asking for that section to be read again, and the other
  installed skills and agents point to it.
- Workflow, patch: a head's title states the rule that decided, and its body names the members
  built; a head holds one decision, split where two parts lose to different nearest rivals; a head
  stands on its argument and cites the owner only for what came from the owner; a member the
  argument covers is recorded directly, and one the owner's words name goes to the owner as one
  proposal; a head a change touches is brought to these rules.
- Workflow, patch: before a head is written from an approval with no argument behind it, the
  decision-recording skill searches for its arguments, costs and rivals, and an even result goes to
  the owner as a tie.
- Workflow, patch: a directive is restated only where the restatement is no longer than a
  pointer to it, one sentence; a longer one is a pointer to its home, read whole. The routing
  reviewer reports a longer restatement, and the design skill's in-change path reads the section on
  design heads again before its grounding.
- Workflow, patch: entry test 2 counts each text that states an instruction as one site of a
  decision about agent-facing text, a design head that restates it included, other than the
  decision's own, so a decision one text states has one site, and its reason
  lives beside the instruction rather than in a head.
- Workflow, patch: moving the pin runs the audit axis a Migration entry of a version crossed
  cites, in a branch of its own started from the main branch once the pin move has merged; the
  work that moves an adopting project's existing documents ends by running the design-record axis.
- Workflow, patch: an entry of the rejected alternatives leaves its file when it is reopened
  and chosen, when the owner rules that it fails every recording test, or when the decision it lost
  to leaves the design home and the text that keeps that decision's reason names the alternative.
- Workflow, patch: a milestone document points to the procedure of working a slice and adds
  what its work needs, rather than restating the procedure.
- Workflow, patch: in a design discussion the agent reopens a closed thread by presenting a
  material finding, and the thread closes again on the owner's word; a parked thread's tripwire
  enters a tripwires home only on the owner's word.
- Workflow, patch: something met outside the task that bears on the work is presented to the
  owner with a default, and the work proceeds on the default; a subagent that edits nothing
  reports such items to the session that dispatched it.
- Workflow, patch: a setup run without the owner writes no goal.
- Workflow, patch: a review dispatches every axis of the review skill's table whose condition
  holds, and those the skill of each activity whose work it reviews adds; every finding is repaired, opened as an issue, or
  judged to need nothing.
- Workflow, patch: a divergence between a design home and the code no longer stops the task:
  it holds only the part of the task that rests on the diverging point until the owner's word, and
  the rest of the task goes on.
- Workflow, patch: before diagnosing a problem, a session lists the issues and the tripwires
  of every anchor.
- Workflow, patch: the review before a merge is the last review of a branch, whichever
  activity's skill dispatched it, and there the transcript reviewer runs only alone and last; an
  activity's skill may defer the transcript axis of an earlier review to it; every subagent that
  judges a commit, a reviewer or an audit agent, gets a worktree detached at that commit, outside
  the project or under an ignored path; a change made in answer to a plan document's
  review, a default included, is a repair, reviewed again only where it changes a design head.
- Workflow, patch: planning's point 4 is a review of the work, and the harvest's review the review
  before the merge; the root's restatements of committing on a branch become pointers to
  the primer's section "Every commit of a branch is judged by the checker at its tip"; the agents' descriptions no longer say "Dispatch it; do not read it.";
  the primer no longer gives the owner every decision on delivering a directive at a point; approved
  bounded work whose work does not land in the change under way takes the full path to a spec; a
  default awaiting the owner is built as written until the owner rules, at no fixed moment; a slice's
  spec carries only the sections its slice fills; the installed files are defined by their
  property; a restatement carries its pointer; the primer says a
  macro inside a `let` is bound.
- Workflow, patch: what waits for an owner who has not ruled during the work of a plan
  document is stated once, at the opening of the planning skill's procedure for a slice: a listed
  default is built as written, a scope change waits for its ruling, and a load-bearing gap of the
  design audit stops the slice.
- Workflow, patch: a new section of the primer, "Items put to the owner under a label", numbers each label
  put to the owner within the record that keeps its ruling: a plan document, a milestone's
  documents, a file, or the commit messages of one branch; the skills that ask for rulings point to
  it.
- Workflow, patch: a new section of the primer, "Every commit of a branch is judged by the checker at its tip", states that every
  commit of a branch is judged by the checker at its tip, so a change that sets what that checker
  requires goes in the branch's first commit, and a repair that would leave an earlier commit
  failing is folded into it; planning, review and setup point to it, and a landing's report on its
  acceptance criteria may span the landing's commits.
- Workflow, patch: the agent-configuration and setup skills no longer keep a routing table in
  the root CLAUDE.md; a project skill reaches a session through its description, and a review's
  added axes through the dispatching activity's skill. After an install that changes the installed
  files, each project skill and agent is read against the installed text that changed. A project
  may delete its routing table.
- Workflow, patch: a retrospective whose moment falls during a task is offered when the task
  ends.
- Workflow, patch: the move of an adopting project's existing documents starts under the
  design skill, which hands it to planning.
- Workflow, patch: an issue entry is deleted with `git rm`, and the files an install removed
  are staged, before the check runs.
- Workflow, patch: a subagent that edits nothing lists what it met outside its task under a
  heading "Met outside the task" at the end of its report.
- Workflow, patch: the assembly of a plan document and the transcript reviewer count as the
  owner's a message the owner typed while the session worked; in a slice's work, the transcript
  reviewer runs once, at the harvest's review.
- Workflow, patch: on the in-change path an acceptance criterion is put to the owner and its ruling travels with the
  deliberation, and a record no commit carries is the report to the owner; a label carried into a
  second record keeps its number; the primer defines a heading as markdown's ATX heading; a subagent
  is told to read from disk any file that changed after the session started, an install included;
  several restatements in the installed skills and agents become pointers to their homes.
- Workflow, patch: the primer's table gains a row: the evidence of one pass of a project
  audit, and the owner's ruling on each of its items, go to one report file per pass in
  docs/audit-reports/ at the project's root, deleted once its outcomes are carried out.
- Workflow, patch: a requested change that is not bounded and whose work has not started
  takes the full path and a plan document, even when one pull request builds it; the in-change path
  is for a decision met in a change begun before its discussion, or for a decision no work
  implements. What the planning skill says an acceptance criterion names applies to a plan
  document's criteria only. A load-bearing gap of a design audit that defeats a premise of a ruling
  stops the slice; the session does not proceed on the default the primer names.
- Workflow, patch: a slice's design audit writes one line in its commit message for each
  standing entry the search returned, with its outcome, one judged to bear on nothing included,
  and a plan document assembled from a discussion lists the entries that discussion's search
  returned, each with its outcome; where the slice's first change sets what the per-commit gate
  requires, the audit's documents land in that change's commit.
- Workflow, patch: after the reviewers return, the dispatcher compares `git status --short` of
  the live tree with its own changes, and puts anything else to the reviewer before touching it.
- Workflow, patch: a parked thread's tripwire is put to the owner under a `T<n>` label; a gap
  of a plan review whose one answer widens or narrows a ruling goes to the owner as a scope change;
  a plan document's later consequences move to the issue or plan document of the work they name,
  or to a `todo` issue, before it leaves; a criterion found firing after a landing reported it is
  reported as fired at the next landing.
- Workflow, patch: a default awaiting the owner enters a design head only once ruled, and a
  plan document leaves only once every such default is ruled; a recurring criterion is folded
  into an existing tripwire that guards its decision; a fired tripwire whose reversal waits on a
  plan document's harvest is narrowed to except that document's work; a milestone's own documents
  re-point a leaving slice's citation with no question issue; a plan document cites its own items
  by their checked form; a step whose trees cannot pass alone lands with the step that makes them
  pass; a title brought to what its head argues is not reviewed again.

## 0.5.0

- Workflow, patch: a milestone's part, one branch and one PR with its own spec, is called a
  slice, and "step" names any item of an implementation sequence. The planning skill says how a
  spec's work takes the procedure once, and how many commits a step takes is the session's to judge.
- Workflow, patch: a spec's design audit runs only when the work does not start in the session
  where the discussion converged, or when commits other than the spec's own have landed on the main
  branch since the spec was written.
- Workflow, patch: a plan document lands before its work only when the work changes what the
  per-commit gate checks; a change only the working-tree check sees, such as installed text, does
  not count.
- Workflow, patch: the primer says the installed text leaves room to judge where it is
  silent, and the retrospective counts an instruction as missing only where the workflow needed it.
- Workflow, patch: the rule on writing a pointer without backticks covers only a reference or
  a path in the checker's syntax; the retrospective's standing question asks about those alone.
- Workflow, patch: the design skill grounds a requested change whose design is not settled,
  and for bounded work, which reverses nothing, earns no design head and has no second defensible
  shape, sends one proposal with its default and waits for the owner's word, where it left the next
  step to the owner.
- Workflow, patch: a decision earns a design head only when one of the rewritten entry tests
  passes: an interface others consume, a reason several sites or no site must respect, the
  behaviour of something outside the project, or the owner's own intent, which the agent asks the
  owner to confirm in a numbered question rather than judging it; the decision-record reviewer
  checks that such a head carries the owner's answer. The primer says a reason recorded at the code binds
  as intent below the design home and is read before code is removed, and the decision-record
  reviewer reports a diff that defeats one.
- Workflow, patch: the transcript reviewer rates a misstated ruling critical only when it is
  reversed or changes what is built or a load-bearing decision, and the retrospective counts a minor one caught before the
  merge as no finding.
- Workflow, patch: the retrospective names its files
  `<date>-<project>-<subject>.md` and `<date>-<project>-<subject>-klarch-workflow.md`, never
  overwrites one, and cites a finding by its id and its file's stem, as "W3 of
  <date>-<project>-<subject>-klarch-workflow".
- Workflow, patch: a review item whose outcome turns on a ruling the owner has not given is
  put to the owner before its outcome is recorded; a defect a reviewer finds predating the change
  is routed by the primer's table of what is met outside the task, a fix checkable from the diff
  landing in a commit of its own that the review's record names; and the last transcript review
  waits until the owner has answered every ruling the repairs asked for.
- Workflow, patch: the review of a slice or of a spec's work gives each finding one of the
  review skill's three outcomes, where the planning skill made every unrepaired finding an issue
  entry.
- Workflow, patch: a dispatcher names a scratch directory of its own to each subagent sent
  together with others, and the standing-entry searcher writes its working files there.
- Workflow, patch: moving the pin runs the project's gates command, or the check and the
  tests, before committing; a project writing an extension's tests reads the checker crate's
  section on testing an extension first.
- Workflow, patch: on the design skill's in-change path, where a decision lands is proposed
  only after decision-recording decides its Component, for a reversal, and whether it earns a head.
- Workflow, patch: the retrospective gives the owner the full path of each file it writes,
  and no longer prints either file into the conversation, nor the workflow's file when `gh` fails.
- Workflow, patch: a session loads the decision-recording skill before any write into a design
  home, with no condition to judge first, as the skill's description and the primer say; a session
  editing a skill, an agent or a `CLAUDE.md` also loads it before editing a text whose behaviour a
  head describes, as the agent-configuration skill says.
- Workflow, patch: a review repair that adds, removes or reverses a design head is reviewed
  by the decision-record axis whichever axis asked for it, and no other repair is, where any
  transcript-review repair that made a decision was; decision-recording's finishing step applies
  the entry tests again once the change is written.
- Workflow, patch: a new reviewer, the design-conformance reviewer,
  reads a plan document against the goals, the design heads and the rejected alternatives of every
  Component it touches, as the fourth reviewer the planning skill sends when a plan document is
  written or a decided shape in one is revised; the review skill's axis row of the standing-state
  reviewer is named "standing state".
- Workflow, patch: the owner rules on each acceptance criterion, as on each tripwire, at the
  premortem; a criterion first proposed later waits as a default awaiting the owner and is not
  judged before the ruling.
- Workflow, patch: the items the owner rules on one by one carry labels: `T<n>` for
  tripwires, `AC<n>` for acceptance criteria and `D<n>` for a plan document's defaults, and `Q<n>`
  where the label stays in the conversation, as for review items, the setup's proposed
  destinations, and an audit's gaps put to the owner in one question.
- Workflow, patch: the design skill builds no discriminating evidence that the project's
  goals or design heads rule out, and sends the fork to the owner as a tie.
- Workflow, patch: the primer says a word of the owner holds only as far as its premise; when
  the premise proves false, the session puts the corrected premise to the owner with a default, and
  proceeds on the default unless the owner answers otherwise, holding any part that cannot be undone.
- Workflow, patch: the retrospective's standing question on the primer asks whether the
  session or one of its subagents acted as if a rule of the primer were absent, where it asked
  whether the primer reached the subagents.

## 0.4.0

- Workflow, patch: the setup skill tells a test that copies a mock project out of its
  library's directory to write the library's `CHECKER_VERSION` into the copy's manifest.
- Workflow, patch: the agent-configuration skill treats an edit that changes what an agent
  is told to do as a decision. Before writing it, the session searches the design homes and the
  goals for the behaviour the edited text describes. An edit that narrows or contradicts a head
  follows the decision-recording skill, and one that strains a goal goes to the owner.
- Workflow, patch: the transcript reviewer's repairs land as additional commits, as many as
  their kinds need, and the review skill sends the decision-record axis at each of them that makes
  or reverses a decision.
- Workflow, patch: a session that dispatches a transcript reviewer finds each transcript
  file by the message where the work begins, never by a session identifier, and the reviewer
  reports at once a named file that does not hold that message.
- Workflow, patch: a finding is never repaired by writing its pointer in plain text. A pointer
  that no checked form expresses is written beside a reference to an issue entry of the project that
  records the missing form, and a gap of the checker gets such an entry in the project's own
  register.
- Workflow, patch: the retrospective asks one more standing question: whether the session
  needed a pointer that no checked form expresses, and how it wrote it.
- Workflow, patch: the planning skill cites a path a plan's work will create in the planned
  form, and the commit that creates the file converts it.
- Workflow, patch: the review skill gives every item of a reviewer's report an outcome, a
  note outside its axis or an observation included, and the commit that records the review lists
  each one.
- Workflow, patch: the decision-recording skill reads a head against the decision the owner
  approved before writing it, and puts to the owner a title or a body that widens, narrows or drops
  part of it.
- Workflow, patch: the review skill gives each claim of a reviewer's finding its own outcome:
  repaired, opened as an issue, or judged to need nothing, with the reason.
- Workflow, patch: a decision met during another task, such as an issue fix, goes through
  the design skill when it creates a design head, contradicts a statement of one, or takes one
  beyond what its title states. Its description names that symptom, and the decision-recording
  skill sends such a decision back to it before its text is written. An addition within what a
  head's title states, and a relocation or rewording that adds or removes no decision, are recorded
  directly.
- Workflow, patch: the decision-recording skill keeps a head's title, as well as its slug,
  aligned with the full scope of its decision, and a title states a decision only while it is
  false of the nearest rival it beat.
- Workflow, patch: the design skill's one-round path for a cheap decision becomes the
  in-change path. It is open when the decision's work, or its record, lands in the change under
  way, whatever the cost of reversal, and it sets no bound on threads or rounds. It writes no plan
  document: the commit message carries every thread with its final state, the owner's words
  verbatim and the rivals that lost. A cheap decision whose work comes later takes the full path,
  with a plan document.
- Workflow, patch: a design thread is named by the decision it would record, not by the change
  it proposes. When a thread's slug misdescribes the approved decision, its design entry takes a
  slug that names the decision, and the plan document's harvest row, or the commit message on the
  in-change path, states the pair.
- Workflow, patch: the design skill rewords a tripwire the owner ruled to record, when it is
  written or on a review finding, on the agent's judgement, and lists each change to the owner at
  the end of the turn.
- Workflow, patch: on the design skill's in-change path, where the premortem runs, nothing of
  a decision is implemented or committed before it has run and the owner has ruled on its
  tripwires.
- Workflow, patch: a new installed agent, `knowledge-architect-standing-entry-searcher`,
  searches the issues and tripwires a piece of work bears on. The design skill dispatches it at the
  grounding of a discussion, and the planning skill at the design audit of a milestone step, one
  agent per group of at most 60 entries, in parallel. The session reads whole each entry it
  returns, where it read every issue and tripwire itself.
- Workflow, patch: the design audit of a milestone step reads issues of every kind the
  step's code bears on, not only the deferred ones, and a step's grounding no longer reads the
  Component's issues and tripwires.
- Workflow, patch: the standing-state reviewer reads every deferred issue's trigger against
  the change before every merge, as it reads every tripwire, and reports a trigger the change
  meets as a finding.
- Workflow, patch: the review skill repairs a commit message carrying a mistake by amending it,
  or by a history edit of the branch, never by a correction written into a later commit's message.
- Workflow, patch: the issue-tracking and decision-recording skills rewrite a sentence about
  the past whose reference dangles to state the present, or remove it, and never retarget it to the
  new name.

## 0.3.0

- Workflow, patch: the setup skill writes `[project] checker-version` into the smallest
  manifest, moves it with the pin, and its maintenance crate's `main` calls the version refusal.
- Workflow, patch: a plan document may be merged to the main branch in a pull request of its
  own, whatever the time of its work; one whose work changes what the gates check is merged before
  that work, a spec as well as a milestone document.
- Workflow, patch: when a project moves its pin, the setup skill fetches the new version and
  reads the changelog of each version crossed in the crate source cargo downloaded.
- Workflow, patch: the setup skill's section for a Rust project ties every build to its
  checkout: a cargo `[env]` variable valued at the checkout's root, read by every library root and
  every target of a package with no library, and named by every build script. A target directory
  shared by two checkouts then rebuilds instead of running the other checkout's build.
- Workflow, patch: the review skill has the dispatcher name each reviewer's worktree path in
  its brief, distinct for each reviewer.
- Workflow, patch: the primer says that a design home prevails over diverging code until the
  issue closes, by the code meeting the head or by the head's reversal, never by following the code.
- Workflow, patch: the planning skill keeps a check proposed before a plan document exists as
  a lead in its issue entry, which the design session judges.
- Workflow, patch: after installing a new version, each open milestone document's procedure
  for working a step is restated from the new planning skill.
- Workflow, patch: the record of a review names each reviewed commit by its subject, not by
  its SHA.
- Workflow, patch: after editing a register, the issue-tracking, planning and setup skills
  run `check --fix`, which writes the stale generated files and checks, in place of `index` then
  `check`.
- Workflow, patch: the setup skill asks the owner whether a Rust project with no workspace
  gains one, which it recommends, or runs a local install, and how to treat each finding the check
  reports in a file the project already has.

## 0.2.0

- Migration, major: the primer names the plans directory, docs/plans/, and the roadmap. Remove
  the row naming the plans directory from the project's own rows of the knowledge table, in its root
  `CLAUDE.md`.
- Migration, major: the agent `knowledge-architect-transcript-conformity-reviewer` is renamed the transcript reviewer. Rename it wherever the project's own skills,
  agents or `CLAUDE.md` files name it.
- Workflow, patch: a plan document names every text that references a decision its work
  reverses or rewrites, restatements in a `CLAUDE.md` or a skill included, with the step or the
  harvest that judges or updates each.
- Workflow, patch: a plan document is committed before its reviews, and each repair lands
  after them.
- Workflow, patch: a milestone document whose first step changes what the gates check lands in
  a merge of its own, before that step.
- Workflow, patch: a design discussion's first round states which grounding commands ran, and
  a measured fact carries the command that re-takes it.
- Workflow, patch: a retrospective names each finding by a letter and a number (W, C, P), and
  states the version of knowledge-architect the session used.
- Workflow, patch: a design audit lists an answer that widens or narrows a ruling of the owner
  as a default awaiting the owner, ruled at the audit before its point is implemented.
- Workflow, patch: a step's harvest is reviewed before the merge, on the decision-record,
  routing and standing-state axes, and by the transcript reviewer where the transcript is
  available.
- Workflow, patch: a review repair that would leave an earlier commit of the branch failing
  the project's checks is folded into that commit by a history edit, and the review's record says
  so.
- Workflow, patch: the planning skill writes a plan document's threads, arguments, criteria
  and acceptance criteria as items, ``### <statement> `##<id>` ``, under the section titles the
  checker matches, with Arguments right after Threads. It assembles the document from the discussion's
  transcript through a subagent, and the transcript reviewer reads every assembled document.
- Workflow, patch: an optional roadmap, docs/roadmap.md, orders known work on the owner's
  word. The commit that adds a plan document rewrites the row of the issue it closes, and the commit
  that deletes a plan document removes its row.
- Workflow, patch: a milestone's design is written into one spec per step from the start,
  the milestone document keeping what crosses steps. A step's design audit edits those documents in
  place, listing its findings in the commit message, and a new step found at an audit gets a spec
  of its own, listed as a scope change the owner rules on before it is implemented.
- Workflow, patch: the transcript reviewer checks that everything a work's sessions
  established has a durable outcome, a reviewer's finding acted on included, and that no ruling of
  the owner is misstated. It no longer reports detail added inside a ruling. It runs once more,
  alone and last, before every merge to the main branch.
- Workflow, patch: a step's design audit lists the tripwires and the `deferred` issues the
  step's planned code would fire, with `tripwires` and `issues --kind deferred`, so the owner rules
  on them before the code is written.
- Workflow, patch: a load-bearing gap at an audit that is a choice among shapes stated in
  full, where the design skill's conditions for its one-round path hold, is ruled in one round with
  a default, several gaps in one question, and written into the step's documents; a gap that defeats
  what an approved thread rests on still opens a full design session. A harvest names in its commit
  each item of its row that the recording tests exclude.
- Workflow, patch: the setup skill creates docs/plans/, with its `README.md`, specs/ and
  milestones/, when a project adopts the workflow, and no longer asks the owner for the plans
  directory's path.
- Workflow, patch: the setup skill proposes, for a crate the project publishes, a short
  `CRATES-IO.md` as its crates.io page, named by `readme`, while its `README.md` stays
  repository-facing.
- Workflow, patch: the commit that deletes a plan document cites it by its kind. A citation of
  it left in another plan is removed, and a `question` issue is opened on the citing plan.

## 0.1.0

- the first installed skills, decision-recording and issue-tracking. The
  package ships its build script and its content/ directory, from which the list of shipped files
  is generated.
- the planning skill, and the transcript-conformity reviewer agent.
- review, and the reviewer agents standing-state, decision-record,
  routing, code-claims and cold-implementer.
- setup, agent-configuration, and the primer, which the project's root
  CLAUDE.md imports.
- goal-setting and the retrospective.
- goal-setting places a goal in the Component responsible for it; setup
  proposes two goals for a project's maintenance tool.
- setup gains a section for a Rust project: one maintenance crate pins the
  checker and runs the gates library, with its aliases and a continuous integration workflow.
- the design skill, forked from designing-together 0.6.0; the retrospective carries
  its expectation set.
- every installed skill is named by its activity as a noun: design,
  decision-recording, issue-tracking, review, setup, goal-setting, agent-configuration, planning,
  retrospective.
- the transcript-conformity reviewer tells a scope change from an agent's addition,
  and the planning and review skills keep an addition until the owner rules.
