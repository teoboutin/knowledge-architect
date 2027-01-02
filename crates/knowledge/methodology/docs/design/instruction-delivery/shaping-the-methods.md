# Shaping the methods

A method is read whole, often before every change. Its reader needs to find a subject in one place, and every passage takes some of their attention. The first subject is about how a page
is arranged. The second is about which passages belong in a method and which in a reference, and why some stay that look removable.

## Gather each subject of a method in one place `subject:methods-gathered-by-subject`

A reader who comes back to a method during the work looks for one subject. If it stands in three sections they find one, and act on a part of it. Each return to a subject also has to introduce it again, which makes the page longer and
its sentences heavier. So a method gives each subject one section, as AGENTS.md does per `design@methodology@root-introduction`. Its responsibilities form a list near the top, with links to the sections. The owner asked for this, and thinks that the handbook methods in general would probably gain.

### Where a subject stands in several places on purpose

| Subject | Why it is not gathered |
| --- | --- |
| How far to go, in Investigate | It stands under surveys, under discoveries and at the end. Each meets its reader when that question comes up. |
| What the owner may have told an agent, in Record | The table stands apart from the one on where knowledge goes, because it helps to notice such a remark. |
| What a reader would lose without a passage, in Author | It serves whoever removes an instruction and whoever judges a new one. The section is in the part on changes, and a link stands where a new passage is judged. |
| How to hand over a plan and how to keep it true, in Plan | Each stands in several sections. This is enough if agents who hand over read the page whole. In a trial on 27 December 2026 four fresh agents prepared the same made-up plan for an absence of the owner, and all asked about the open policy and about who may merge. Two read an edition with that part gathered, and one of them read only two parts of the page. So few agents on one easy plan do not show how often a scattered passage is missed. If someone misses one, gather the page. |

Assessment and Setup are not gathered until more people have used them. Each of their subjects has a section already. A survey of the six methods that were not gathered whole judged them by reading, and no fresh reader tried them.

Plan and Implement have no list of responsibilities, per `design@methodology@readers-are-told-what-binds`. Implement opens with a table of occasions, since we expect readers to come back for the part that fits their change.

### Gathering removes only what is said twice

Its aim is order. AGENTS.md can drop an example because a method holds the detail, but a reference holds only some of what a method says. The owner wants the removals kept minimal. A removal hidden in a rewrite is also hard to notice, so what else looks removable is
judged on its own, by `design@methodology@what-a-method-keeps`.

### A gathered page can lose something although every sentence survives

All four pages that we gathered whole, Review, Record, Design and Investigate, needed repairs afterwards. So a page where only a few passages can be missed gets a small repair and no rewrite. `path@methodology@src/handbook/bundle/gather-by-subject.md` tells other projects what to look for. These cases are behind its table.

| What went wrong | How it happened here |
| --- | --- |
| A sentence keeps its words and loses its effect. | The advice to have a long report saved in parts ended up on a page that a caller opens only once an agent has stopped. |
| A list forbids what a section allows. | A reviewer found it by trying the page on real cases. Comparing the two editions did not show it. |
| A merged table turns a suggestion into a rule. | "Possible response" became "Where it goes", and "These are examples" was gone. Every record that conflicts with reality then went to an issue, even when it is plain which side is wrong. |
| A passage moves without its caution. | AGENTS.md pointed to the part that finds an exchange, and what the command leaves out stood in the next part. |
| A `%%` citation stands above the wrong passage, or no longer covers what it did. | Someone had once inserted a section below it. One under a heading covers the sections below that heading, and they lose it when the heading goes. |
| "Above", "below" or "all the tables" points to something else. | "Look back at all the tables" stood below another table, far from the ones it meant. |
| An example comes before its introduction. | "In the export example" stood above the example. |
| Advice comes too late. | "Recover the purpose of an earlier choice" stood near the end, on whether a solution is still right. There it reads as something for the day when somebody doubts the solution. |
| A new heading leaves out a case. | Comparing with a system you replace went to the page on sources outside the project. Someone who refactors a part of the project needs it too, would not look there and would not notice the loss. |
| Pages around it still speak of the old place. | Links, records that name the page without a citation, an older migration note, and the opening of the reference that received a part. |

A list of the sentences that are not in the new page word for word finds removals and none of the above. So one fresh reader compares the editions, and another tries the page on cases.

### The process is written down for other projects

The owner thinks that such cleanups are probably worth doing routinely, on the methods of other projects and perhaps on references and roles too. It is a reference because few pieces of work need it. Someone who edits a page a little at a time does not notice that its subjects scatter, so they would not open it.
Author therefore names an occasion that they do notice, a large addition or change to a page. That does not reach a page that only ever grew by small edits. For it we count on an owner who asks.

- **Who prompts it.** The owner expects "project owners to mostly be the ones prompting such a task", and said that "we can also describe the signs in the reference". Author asks to check against them at a substantial change, since whoever makes one works on the whole page anyway, or should. An agent that sees them tells the owner.
- **No fixed schedule.** It could have agents rewrite pages that are fine, and each rewrite risks a loss.
- **Leaving the page is a result.** A survey of six of our methods led to leaving two and to small repairs in three. So the reference asks first for the smallest change that helps.
- **A role differs from a method.** An agent may receive only its role, so what it needs cannot move to a page that it cannot open.

When a later rewrite teaches something, add it to the table of the reference. What was done to a page belongs in the commit message, per `design@knowledge@explain-the-present-state`.
We have used the process on our own methods only.

## Keep in a method what its reader would not know to look for `subject:what-a-method-keeps`

A method is read in full by many agents, for work of all kinds. A reference is read by whoever notices that they need it. So the question for a passage is whether its reader would notice.

As `design@methodology@a-method-guides-an-activity` asks for what only some work needs, what helps only when something goes wrong can stand in a reference, with a pointer at the step where it goes wrong. Things go well in most cases, and the owner does not want
the routine case to pay for the rare one. The pointer has to stand where the reader notices the trouble. If they would notice nothing, say what to look for in the method
itself. A reviewer with an outdated role is such a case.

That an agent knows something is no reason to remove it, per `design@methodology@teach-what-an-agent-would-not-think-of`. A list goes when the text beside it already asks the same.

### The aim is a clearer page and not a shorter one

The owner said that "the goal was never a much shorter page" and wants "a clearer document with more focus on the truly important stuff". In their
words, "Shorter is not a good property if agents deliver a lower quality work after the shortening." They also asked to take into account that a bit of repetition sometimes does not hurt an important instruction. So a count of words
is no argument for a move, and that something is said twice is not enough to remove it.

### What a reference can hold

| In a reference | Why its reader notices the need | What the method keeps |
| --- | --- | --- |
| How to save an exchange | It is needed once, at the end of a discussion. | Discuss names the archive at the close, while the exchange can still be saved. Contribute asks for it before the merge. |
| Whether some knowledge deserves a register of its own, how to open a design map and how to turn an area file into a directory | Few pieces of work do any of these. Whoever opens a map or divides an area knows it, and `check` refuses a malformed map. An agent may not think of a register for some knowledge, so the method keeps a prompt. | The row "Perhaps a collection of its own", and how to start an area, see below |
| A complete first design subject | A project without subjects knows that it has none. In an established one, as the owner says, "agents are reading well formed and reviewed subjects all the time". | That a new capability needs no failure to justify it, so that nobody invents one |
| How to open an issue | Opening one is a deliberate act, and Record orders the page before it. Existing issues show the form, and `check` reports a missing or wrong kind. | What to do when an issue is revised or closed. That is as frequent as work on designs, and the order does not speak of it. Of the 48 commits that touched the record from 27 December 2026 to 1 January 2027, 11 opened an issue, 37 edited one and 38 edited a design. |
| The questions to ask of a finding | Someone who writes a finding knows it. | In a few sentences what every finding needs, such as its source and conditions. Someone who writes a short observation inside an argument needs these too, and has no reason to open the page. |
| Ways to open an explanation | A project's own entries show some, and a writer who finds no opening knows it. | That several openings are possible, and which |
| The premortem | It is for designs with high stakes. | Its occasion and its question, which an agent can try without the page. So the link is a citation. `design@methodology@design-premortem` says why there is no order. |
| How to learn from sources outside the project | Only some work needs it. | A warning of the two mistakes that go unnoticed: copying an approach whose conditions do not hold, and losing a distinction of what one replaces. Also the rule that a survey which would extend the work much is discussed with the owner. |
| How to mutate what configures the build | Agents are told to read the page on test oracles before their first one. | A warning, since the misleading verdict looks like a result |
| Worked cases of how methods work together | They are examples. The owner's condition is that what the advice says "must continue to hold at least", so the questions stay. | The questions, see below |

### Passages that look removable, and what they hold back

Before you remove one of these, see whether its reason still holds.

| Method | Passage | Why it stays |
| --- | --- | --- |
| Record | The owner's hedges and conditions | The table of contributions shows most of it and does not ask for the hedges. Whoever drops one does not notice. |
| Record | Trying a sentence that sends someone to the subject, correcting a premise, and where a subject ends | Every new entry raises these questions, and agents often get them wrong without noticing. The reference on organisation reaches only those who follow the link. |
| Record | The table of what belongs in an area file | It holds the marks and headings that every entry needs. |
| Record | What to do when an implementation gap changes | A removed mark looks the same whether the work landed or the project changed its mind, per `design@knowledge@design-ahead-of-implementation`, and few writers would open a reference first. |
| Record | The purposes of a citation | They name reasons that a writer might not think of. |
| Design | The advice on architecture, although a reference teaches it at greater length | Design work "should leave as little as possible open to the implementer", as the owner put it. Agents who are only asked to consider a module split never make one, as the owner reports in `design@methodology@module-split-guidelines`. A pointer would probably be passed over in the same way, and most work on code needs it. |
| Design | When Plan and Author join | Nothing else says it at that moment. |
| Design | `report --attempt 42`, and the command that became a handbook | Each shows a mistake that looks right from inside. |
| Design | The interrupted simulation, and uncertainty across three steps | The first shows how to look for a failure in the middle of an operation, the second an area of knowledge that no single component reveals. |
| Discuss | The proposal on malformed rows | It shows the form of a proposal, which a list of what to show leaves abstract. A dialogue shows how a talk went, and the owner found that "the example discussion is not the right delivery". |
| Investigate | The table of purposes, such as diagnosis and exploration | An agent knows these kinds of question. In the owner's words, agents "are bad at coming up with something original if nothing in their context points to the idea", and the table is small. |
| Investigate | A second reader for conclusions from an absence other than "nobody else uses it", as a choice | It pays when nobody would notice the mistake. For users that is the ordinary case, so there it is an order, here and in Plan. |
| Investigate | The command that lists implementation gaps | Nobody would guess it. |
| Investigate | How to delegate, although it speaks to the main session | An agent that writes a poor assignment does not notice it. An investigator that reads this part also gets a chance to notice that its own assignment is poor, which the owner finds "quite positive". |
| Investigate | The commands that search transcripts, the questions about a citation, the ignored files, the dropped column and the data kept in memory | Each answers an effort that was wasted before, or a mistake that looks right. |
| Setup | The rule that every choice needs a reason | It shows trouble that nobody in a project traced to an instruction. |
| Review | The new choice that a repair brings | It is easy to miss from inside, per `design@methodology@investigate-again-when-the-work-changes`. |
| Review | The overstated report, and the sizes of a change | Both show a mistake that looks right to whoever makes it. |
| Review | Building in the slots one after the other | Exhausted memory affects everything on the machine. |
| Review | "Launch readers together", said twice | The second reaches someone who follows the steps alone. |
| Review | The release of a slot misses a program in another directory | The warning of the command does not say so, and `design@methodology@a-report-does-not-prove-the-worker-stopped` asks for it. |
| Plan | How to organise the contributions, and who relies on an intermediate state | A mismatched reader and writer is noticed only when users are stranded. |
| Plan | What has to come first, and where to divide the work | The rows are prompts, per `design@methodology@teach-what-an-agent-would-not-think-of`. |
| Plan | Planning the split of a large file beforehand | As for the architecture |
| Plan | The owner has seen the commitments, and the query that finds less than another plan expected | Both are mistakes that look right from inside. |
| Plan | The game in the trial with the owner | It shows a trial that settles one thing while another fails. |
| Implement | Two equal thresholds, a format that changed twice, the byte order, and the library check that a command hides | Each shows a mistake that looks right from inside. |
| Implement | The saved game that play could never reach | It shows when to question a promise instead of adding a check. `design@methodology@adverse-conditions` has the case behind it. |
| Implement | How to examine a repair | Review sends every session there before it repairs code. |
| Implement | Five ways to respond to a failure | An agent may not think of accepting a limitation or of removing the capability. |
| Author | How to write a `%%` comment, in one sentence | Agents do not always open the reference before they edit a source, per `grounding@methodology@links-to-references`. |
| Author | The design subject left untouched, the wordings of a review rule, "make the new results match", what agents do with a firm rule, and a condition that reaches too far | Each shows a mistake that an author would not notice. |

### What an example costs its reader

An example stays where a capable reader of the general sentence could make the mistake without noticing, or knows what the sentence asks for and could not see how to reach it, per `design@methodology@teaching-a-method`. An example that only shows how to write an entry can stand
in a reference for new projects. We judged that these kinds do little for their reader.

- One that needs knowledge of a field, such as a small negative variance rounded up to zero.
- One that names an event of ours in half a sentence, which nobody else can follow.
- One that serves another reader, such as why a reviewer compares the discussion with the result, told to the designer.
- One that tells the same case again, such as a migration by hand in three places of Plan.

A list of names in the abstract does little either. Someone who tried Author on cases found that a list of eight things a passage can contribute never helped.

Each is judged together with what else could leave its method. `issue@methodology@how-many-examples-do-the-methods-need` has what a survey found.

Two losses are accepted. An investigator who reads neither Design nor Record is not prompted to notice a disagreement, a distinction, a compromise or reasoning that would guide other choices, since these belong to design. The example of an empty field in Investigate gives one question and the limit of its answer.
Three questions side by side would show how each needs other evidence, per `design@methodology@testing-an-answer`.

### Where a plain instruction replaces advice

`design@knowledge@how-much-authority-to-give-an-instruction` tells when a plain instruction is due and when guidance is. These are examples of places where a softer wording looks harmless, and a step then goes missing without a sign.

| Method | The order | Why, and its limit |
| --- | --- | --- |
| Review | Pass on no questions of your own, and do not say where to look | The author is likely to be wrong where they do not think to ask, per `design@methodology@levels-in-a-reviewer-role`. A question of the owner or of another reader, and a task that a method gives, are passed on. |
| Review | Save an answer derived independently before you open ours | A reviewer reported that order of work and its transcript did not show it, per `design@methodology@derive-the-answer-before-seeing-ours`. Whether to derive one is a choice. |
| Review | Send the instructions reviewer when instructions change | The table of questions requires that reader, so "consider" would contradict it. |
| Review and Contribute | Read how Implement examines a repair before you repair code | Someone who answers a finding may not think of the work as implementing. |
| Review | Send the reader of the exchange last, and let it look at consequential findings and their repairs | No other reader has seen these repairs. One made after it is judged like any other, so that readings do not go on without end. |
| Review | Bring in expertise that no role teaches, when the work needs it | An agent might not think of it. |
| Review and Plan | Tell a successor what was examined | They cannot find out. |
| Plan | Before a handoff or a change of direction, follow a question from the entry page of the plan | A stale summary is noticed only later. |
| Plan | Before the owner leaves, take one real case through the whole plan on a copy | Its first step alone tests too little. |
| Plan | Try a design with the owner where only use can show whether it serves | The advice is easy to miss if only an example says it. |
| Plan | Have the list of users challenged, where nothing else would show a missed one | Nobody notices a missed user until it breaks. See `design@methodology@early-scrutiny`. |
| Plan | Get the findings of a review back before the owner leaves, and settle the policy and the authority to integrate | Nobody can settle them later, per `design@methodology@plan-handoff`. The owner need not wait for the whole review. |
| Implement | A new module for code that belongs in no existing one | Agents add to the file at hand, per `habit@agents@extends-the-file-at-hand`. That habit also warns against a file for every thought, so the question comes first whether someone who looks for the code would open the file. |
| Implement | Let no more code reach what you move than the move needs | Nobody notices a caller that gained access. Some moves in Rust have to widen it, per `design@methodology@module-split-guidelines`. |
| Author | Let a reader report a problem without a remedy | They could otherwise keep back a conflict that they cannot resolve. |
| Investigate | Read an entry as if the change had shipped before you set it aside | Readers opened the right entry and set it aside, per `design@methodology@try-the-change-on-an-entry-before-setting-it-aside`. An order for entries that "could concern" the change would rest on the judgement that failed. No verdict is written, since these misses happened under procedures that asked for one. The section stands early because it helps at the first reading too. |
| Investigate | Look for what would prove an answer wrong | A convincing first explanation can fit the example, per `design@methodology@testing-an-answer`. One serious attempt is usually enough. |
| Investigate | Search the record twice before treating a problem as new | An entry can use other words. That two are enough is our judgement, and nobody measured it. |
| Investigate | Compare the conditions of an earlier investigation with yours | It gives no sign when it does not apply, per `design@methodology@reuse-investigations`. |
| Investigate | Have someone else look for users where a choice depends on there being none | Nobody notices a missed user until it breaks. The order ends where a check reaches every place that could hold one. Once is enough, or each reader who finds none would call for another. |
| Design | Have someone look for other users where a proposal rests on there being none | Investigate orders the same. A reader of Design meets the question while alternatives are open, and only then is the answer cheap. |
| Recover knowledge, a reference | Ask the owner about a lost reason if they may remember and it could change a decision | A later reader cannot see that nobody asked. In a migration one message covers many entries. |
| Writing technical prose, a reference | After shortening, put both versions side by side | The new text cannot show what it lost, per `habit@agents@loses-conditions-in-a-rewrite`. |
| Contribute | Find out why a check failed, also if it passes the second time | A test here failed once, and its output was gone after a second run. Three days later one in the same crate failed at a release and stopped it, per `issue@testing@a-worktree-pool-test-failed-once-at-random`. A failure that clearly has nothing to do with the work does not hold it up. |
| Assessment | Settle the direction with the owner before the start, and let them decide when to stop | The owner prefers this, per `design@methodology@assessing-existing-work`. They can leave the end to the agent. |
| Assessment | Look for another way to serve the purpose where nothing is wrong | The owner suspects that agents seldom raise an idea that nothing in their context suggests, per `habit@agents@raises-only-what-the-context-suggests`. |
| Assessment | Look for a common cause of findings that look alike before repairing any | Repairs made where each problem was noticed can become the next findings, per `design@methodology@an-audit-can-find-problems-its-repairs-made`. One that cannot wait goes first, and they may share none. |
| Assessment | Read the reference on the record or on methods before you examine that concern | Few follow a link that only offers. Advice that serves only those who assess the record stands in that reference. |
| Assessment | List the cases before you say that something holds for all or none | Nobody sees which cases were never looked at. Where they cannot be listed, the claim is limited to those seen. |

An early look, several readers for one question and the reading of a repair stay choices, each with what decides it, as `design@methodology@early-scrutiny`, `design@methodology@each-review-question-gets-its-own-reader` and `design@methodology@when-a-repair-needs-another-review` ask. So do three choices in Investigate. Whether to hand a search to another agent depends on whether one needs the conclusion or the details. How far to go back in history depends on what a missing reason could change. An investigation has gone far enough when more checks would hardly change the decision, and the agent does not ask the owner as it would in an assessment, since investigations happen many times in each piece of work. So does a tool for a sequence that the next contributor would have to work out again.

Plan and Implement say that they add no essential responsibilities. "The techniques on this page are guidance" would weaken each order on the page.

**An order is easily wrong for some case.** The drafts of four pages in a row had one. One would have told a cold reader what it has to find, one tested only the first step of a plan, one forbade ordinary moves of code in Rust, and one made whole activities wait for each other. Reviewers also kept finding
a design or a later sentence that relied on an example that had gone. So Author asks for both, a case where the order is wrong and what still relies on an example.

### Ask how a method works with others at two moments

The questions on how a method works alongside others stand in Author, although only someone who writes a new method or changes a page much needs them. The owner thinks that the advice may be useful "whenever substantial changes are being made to the handbook". They are "not sure someone doing substantial changes always knows about it beforehand", and
find it "maybe easier to notice afterward or in review". So an author asks them before writing a new method or role and once a large change is drafted, and the role that reviews instructions asks them too.

### Creating an area stays in Record

Someone who extends the file at hand sees nothing wrong, so a pointer to the reference on maps would not reach them. The owner does not want agents to become "less prone to creating a new area". So Record has the two steps and the line for the map beside the choice of an area, and tells what to compare before adding to a file. See `habit@agents@extends-the-file-at-hand`.

### A reference needs an instruction to read it

The owner believes that agents tend not to open a linked file "if the need for it is not clear in the text". In our transcripts hardly anyone who wrote a finding first opened the page that the method named with "see", per `grounding@methodology@links-to-references`. An instruction to read a page first was mostly followed when it stood in an
assignment or a role, though much less by agents who could think that the page did not concern their part. The owner also finds the existence of a reference that no agent opens debatable, and suspected the instructions first.

They were weak. Of about 63 links to references in the methods, 3 said "read", 25 "see" and the rest neither. So AGENTS.md says that a reference which a method tells its reader to read is part of the method there. That only supports an order given at the step, since an agent at work would have to recall it from a page far away. A general order to open every link that an instruction contains would depend on that recall, and would make agents
open pages that they do not need. Making each line of the list in AGENTS.md an order goes too far, as a reviewer found who tried that wording. Several lines name something that nearly
all work does, such as writing a test, so a small repair would owe several pages, and an order that is often useless teaches agents to ignore it.

So ask first whether the step goes worse without the page. If it does, the link names an event and orders the reading. Naming the occasion is not enough. "When writing a grounding subject, see" did that, and none of the 10 writers who had received it opened the page first.

| The reader without the page | The event that the link names | Examples |
| --- | --- | --- |
| Makes a mistake and probably does not notice | The step, before it is taken | Moving code to another module, replacing something, a search for a lost reason, saving a discussion, a first mutation, wording or removing an instruction, opening an issue |
| Notices the difficulty | The difficulty | “If you cannot, read the report example”, about a function that is hard to follow |
| Misses nothing | None. A link here is a citation | The sources of the handbook, or “propose a principle” in Design, since Record orders the page before one is written |

A citation tells where something is kept, or where more is said about a sentence that is complete without it. It stays as it is. An event made up for such a link, for instance to read
about surveys before asking who else had a problem, is an order that mostly comes for nothing, and teaches agents to ignore the others.

A link points to the one section that it means, where there is one. An agent that is told to read has fewer lines to read then, and a page of 2,000 words for one example looks optional.

A line of the list in AGENTS.md names a difficulty or a step. One that names an activity of nearly all work, such as communicating evidence, does not tell a reader when the page would help. Nearly all work assigns a reviewer, so the line for `habits` names that for the first time only, and Review has the main advice itself, to leave one's own conclusion out.

Three things to watch in such a wording came out of the reviews, one of which traced eleven real tasks on paper.

- **An event that is only a doubt can reach nobody.** The page on test oracles, for a reader who cannot say what a test would catch, is not opened, since an agent can nearly always name one fault, per `habit@agents@trusts-a-test-by-one-fault`. So Implement names what they can see, an expected value that comes from the code under test.
- **The condition has to be an event.** "Code that mixes decisions with effects" fits nearly every function or reaches only those who already see the mixture. "A function that reads or runs something and also decides what the result means" can be checked, and the order holds only where a test or a second caller needs that decision.
- **An order needs its limit.** Some edits of a grounding subject only repair a citation. So Record asks to read the page before one changes what the subject claims.

Whether this works is open, per `issue@methodology@do-agents-read-the-references-now`.

- `relies-on` `grounding@methodology@links-to-references`
  If agents followed a link that only names its occasion, the wording would matter less.

### Existing entries as examples

The owner suggested to rely more on the entries that a project already has, since agents read well formed and reviewed ones all the time. Record tells a writer to open two before the first of a kind, to take their
form and to judge their reasoning by the method. We expect that a record can hand on a bad habit too, as neighbouring tests did in `design@methodology@old-examples-keep-teaching-a-retired-rule`. Whether two is enough, or whether agents pick good ones, has not been tried.
