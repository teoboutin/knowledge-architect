# Shaping the methods

A method is read whole, often before every change. Its reader needs to find a subject in one place, and every passage takes some of their attention. The first subject tells how we gathered
the methods and what went wrong. The second is about which passages belong in a method and which in a reference.

## Gather each subject of a method in one place `subject:methods-gathered-by-subject`

AGENTS.md gave each subject one section, per `design@methodology@root-introduction`. In December 2026 the owner asked for the same with the methods, one at a time, each with its own review. We began with Review and then took Record, Design and Investigate. The others needed less, as told below.
Review is of middle length and its subjects were scattered, so it was a safer page to learn on. The other three are read before every change, so they gain the most.
The owner thinks the methods in general would probably gain. When a transcript review is mandatory stood in three places, and what deserves a closer look in
three sections. In Record, two tables and the text around them told where knowledge goes, and one table does now. A table of what the owner may have told an agent stays apart, because it helps to notice such a remark. The responsibilities now form a list with links to the sections, and each subject has one section.
In Investigate, how far to go still stands in three, for a survey, for a discovery and at the end. Each meets its reader when that question comes up.

A method differs from AGENTS.md in what can go. AGENTS.md could drop examples because the methods hold the details, and a reference holds only some of what a method says. So such
a rewrite removes only what is said twice, and is not meant to make the page shorter. The owner wants the removals in it kept minimal. What else looks removable goes into
`issue@methodology@passages-that-say-the-same-thing-twice` and is discussed on its own, per `design@methodology@what-a-method-keeps`. A removal hidden in a rewrite is hard to notice.

The other six got a survey first, on 27 December 2026. An investigator read them whole and followed two or three tasks through each. No fresh reader tried them, so what a reader misses there is a judgement.

| Method | What the survey found | What we do |
| --- | --- | --- |
| Plan | Someone who opens “Hand work over” would miss the advice to settle the open policy and the authority to integrate before the owner leaves. It stood in an earlier section, without a link. How to hand over, and how to keep the plan true, each stand in five places or more. The survey recommended a bounded rewrite. | Repairs only. Move that part, and join two places that say to keep the plan true. |
| Implement | One subject for each section already. The investigator expects that readers come back for the part that fits their change, and was unsure whether they would use a table. | A table of occasions with links, one table moved and one heading renamed. |
| Contribute | The page begins with what is done near the end. Where the owner should look first stood under the history of the branch, away from the pull request. | One sentence with the usual order, and a section of its own for the owner. |
| Author | Changing or removing an instruction stood in six places, from “What would the reader lose without this passage?” to “What survives an edit?”. The rest is in order. | Gather that subject, together with the text on how to do such a cleanup. |
| Assessment and Setup | Short, with one subject for each section. Few have used them. | Leave them until they have been used. |

Each of the four rewrites broke something that had to be repaired. For Plan we therefore repaired what a reader would miss with a consequence and left the rest scattered. The survey thought that this is enough if agents who hand
over read the page whole, and could not tell whether they do.

Four fresh agents then prepared the same made-up plan for an absence of the owner, two with each edition. All asked the owner about the open policy and about who may merge. Both with the old edition read the page whole, so it did not
mislead them. One with the new edition read two parts that it chose from the headings, and the moved section was in one of them. Four agents on one easy plan do not show how often such a passage is missed, and the passage has been rewritten since. If someone misses one in Plan, take up the rewrite.

Plan and Implement still have no list of responsibilities, per `design@methodology@configured-workflow`.

To see what the rewrite of Review lost, we listed each sentence of the old page that was no longer in the new one word for word, and found for each the place that says it now.
That was not enough. A sentence can stay word for word and lose its effect because it stands elsewhere. Two did. The advice to have a long report saved in parts had moved to the page that a
caller opens once an agent has stopped. "Look back at all the tables" stood below another table, far from the ones it meant. A reviewer who compared the editions passage by passage found
both, and one who tried the page on real cases found that the list forbade what a later section allows. So ask one fresh reader for each.

Record taught us three more things to look at.

- **A merged table can turn a suggestion into a rule.** The heading "Possible response" became "Where it goes", and "These are examples" was gone. The page then sent every record that conflicts with reality to an issue, even when it is
  plain which side is wrong.
- **What moves takes its cautions along.** AGENTS.md pointed to the part that finds an exchange, and the caution about what the command leaves out stood in the next part. Follow each link that you moved to its end.
- **A `%%` citation can already stand above the wrong passage**, because someone once inserted a section below it. Look at the commit that wrote it.

Design added three.

- **A passage that moves up can use an example that now comes later.** "In the export example" ended up before the example. Search the page for each example that several sections share.
- **A `%%` citation under a heading covers the sections below it.** They lose it when that heading goes or when they move away.
- **Advice can come too late.** "Recover the purpose of an earlier choice" had moved from the section on what to discuss to one near the end, on whether a solution is still right. It reads there as something for
  the day when somebody doubts the solution.

Investigate added one.

- **What moves can serve a case that its new heading does not name.** Comparing with a system you replace went to the page on sources outside the project. It also helps someone who refactors a part of the project, and
  that person would neither look there nor notice what they lost. So the method keeps that occasion under a heading of its own.

Look at the pages around the method too. Each of these happened at least once.

- Another page still links to the method for what has moved. Search for the name of the page.
- A record speaks of the method by name and does not cite it, so no tool connects them.
- An older migration note sends readers to a heading that is gone.
- The opening and the description of the reference that receives a part no longer cover what it holds.

### How to gather a page is written down for other projects

On 26 December 2026 the owner said that such cleanups are probably worth doing routinely, on the methods of other projects and perhaps on references and roles too, and suggested to document the
process, maybe in a reference. `path@methodology@src/handbook/bundle/gather-by-subject.md` does this. Its table of what goes wrong holds the lessons above without their events, since another project meets the same mistakes in other pages. Add there what a
later rewrite teaches. What was done to a page belongs in the commit message, per `design@knowledge@explain-the-present-state`.

It is a reference because few pieces of work need it. Someone who edits a page a little at a time does not notice that its subjects scatter, so they would not open it. Author therefore names an occasion that they do notice, a large addition or change to a page. That does not reach a page that only ever grew by small edits. For it we count on an owner who asks.

- **Who prompts it.** The owner expects "project owners to mostly be the ones prompting such a task". They added that "we can also describe the signs in the reference", and have Author ask for a check against them at substantial changes. Whoever makes such a change works on the whole page anyway, or should. An agent that sees them tells the owner.
- **No fixed schedule.** It could have agents rewrite pages that are fine, and each rewrite risks a loss.
- **Leaving the page is a result.** Of the six methods surveyed, two were left and three got small repairs. So the reference asks first for the smallest change that helps.
- **A role differs from a method.** An agent may receive only its role, so what it needs cannot move to a page that it cannot open.

We have used the process on our own methods only. No other project has tried the page.

In Author, one part now holds what to look at when an instruction changes or goes. It stood in six places, under headings about need, occasion and firm rules. The question what a reader would lose also helps to judge a new passage, so a link to it remains where that is judged.

## Keep in a method what its reader would not know to look for `subject:what-a-method-keeps`

A method is read in full by many agents, for work of all kinds. A reference is read by whoever notices that they need it. So the question for a passage is whether its reader would notice.

As `design@methodology@guidance-selection` asks for what only some work needs, what helps only when something goes wrong can move to a reference, with a pointer at the step where it goes wrong. Things go well in most cases, and the owner does not want
the routine case to pay for the rare one. The pointer has to stand where the reader notices the trouble. If they would notice nothing, say what to look for in the method
itself. A reviewer with an outdated role is such a case.

Two parts left Record in this way while it was gathered. The commands that save an exchange are now in `path@methodology@src/handbook/bundle/recovery.md`, since they are needed once at the end of a discussion. The duty to save it stays in the method, where
someone reads it while the exchange can still be saved. Whether some knowledge deserves a register of its own is a question that few pieces of work raise. It is now in `path@methodology@src/handbook/bundle/authoring.md`, which already
said how to set one up. Where one subject should end and the next begin stays in the method. Every new entry raises the question, and agents often get it wrong without noticing, so they would not know to open a reference.

From Design, the premortem became a reference, since the method itself says to use it only when the stakes warrant it. The method keeps the occasion for it and the question it asks, because someone
in the middle of a discussion reads the method and not the list of references. Some agents will not follow the link. We accept that for an exercise that few designs need.

The advice on architecture stays in Design although the architecture reference teaches it at greater length. On 17 December 2026 the owner explained why design has to
reach that far. Design work "should leave as little as possible open to the implementer", and the instructions should ask to consider the architecture of the implementation and "probably give our methodological concepts intended at helping on this
subject to the session as guidance". Agents who are only asked to consider a module split never
make one, as the owner reports in `design@methodology@module-split-guidelines`. A pointer would probably be passed over in the same way, and here it would matter in most work on code.

From Investigate, how to learn from sources outside the project became a reference, since only some work needs it. Two mistakes here go unnoticed, copying an approach whose conditions do not hold and losing a distinction of what one replaces. So the method warns of both, beside the occasion and the rule that a survey which would extend the work much is discussed with the
owner. How to delegate an investigation stays in the method, although it speaks to the main session. An agent that writes a poor assignment does not notice it, so it would not know to open a reference. The owner sees another gain. An
investigator that reads this part gets a chance to notice that its own assignment is poor, "even if we do not word it asking for this self verification", which they find "quite positive".

### The aim is a clearer page and not a shorter one

On 27 December 2026 we began to judge, one passage at a time, what else could leave the methods. The owner said that "the goal was never a much shorter page" and wants "a clearer document with more focus on the truly important stuff". In their
words, "Shorter is not a good property if agents deliver a lower quality work after the shortening." They also asked to take into account that a bit of repetition sometimes does not hurt an important instruction. So a count of words
is no argument for a move, and that something is said twice is not enough to remove it.

### What left Record afterwards, and what stayed

| Passage | What we did | Why |
| --- | --- | --- |
| How to open a design map, and how to turn an area file into a directory | Moved to the reference on organisation | Few pieces of work do either, and whoever does knows it. `check` refuses a malformed map. |
| The complete example of a design subject | Moved to the reference with worked designs | It helps a project that has no subject yet. In an established one, as the owner says, "agents are reading well formed and reviewed subjects all the time". It was the only complete example in the method. Its form had worked in a trial, and `design@methodology@explaining-design` wants examples that start from a new use, so that nobody invents a defect to justify one. So Record still says that a new capability needs no failure. |
| The questions to ask of a finding | Moved to the reference on grounding, and one sentence stays | They serve someone who writes a finding, which is a moment that one notices. |
| A search report with a blank field, as an example of a lesson that outlives a form | Removed | It could not be followed without knowing the report. `grounding@methodology@record-search-coverage` has the case. |
| The hedges and conditions of the owner, before the table of contributions | Stayed | The table shows most of what they say. It does not ask for the hedges, and whoever drops one does not notice. |
| Trying a sentence that sends someone to the subject, and correcting a premise | Stayed | The reference on organisation makes both trials, with examples. But every new entry raises the question, and the reference reaches only those who follow the link. |
| The purposes of a citation | Stayed | The two examples below them show why a citation helps. They name reasons that a writer might not think of. |
| The rest of the advice on organising subjects, which a reader proposed to move with the maps | Stayed | It holds the marks and headings that every entry needs, and the question where a subject ends. |

### What left Design, and what stayed

| Passage | What we did | Why |
| --- | --- | --- |
| The advice to read Investigate and Record beside it | Removed | AGENTS.md asks for all three before any change. When Plan and Author join stays, since nothing else says it at that moment. |
| A table of six things that the next contributor gains, such as recognition and reuse | Removed | The questions above it ask what someone could miss, misunderstand or investigate again. The table named the same things in the abstract and said not to use them as labels. |
| Why a reader compares the discussion with the result | Removed | It explained the work of a reviewer to the designer. Review has it, and the responsibility to send that reader stays. |
| A small negative variance rounded up to zero | One general sentence | It needed knowledge of numerical analysis, and the table above it already names departures from the theory. |
| A partial dataset after a failed import | Halved | The three possible reasons carry the point. |
| Three short examples, on uncertain readings, the outcome of an attempt and guidance generated beforehand | Removed | The advice stands without them. The last named an event of ours in half a sentence, which nobody else can follow. |
| The table of what helps the owner to judge a design | Stayed | Verification and limits are easy to leave out unnoticed. |
| `report --attempt 42`, the interrupted simulation, uncertainty across three steps, and the command that became a handbook | Stayed | The first and the last show a mistake that looks right from inside. The simulation shows how to look for a failure in the middle of an operation, and uncertainty shows an area of knowledge that no single component reveals. |
| The two dialogues | Left for later | The owner finds that the method does not deliver their involvement well, and thinks that "the example discussion is not the right delivery", per `issue@methodology@does-the-design-exchange-work`. The first, on rounding an export, shows how a question can change the problem. "In the export example" in the method and `design@methodology@structure-the-flow` rely on it. The second, on malformed rows, shows how to present a proposal with its costs. |

### What left Investigate, and what stayed

| Passage | What we did | Why |
| --- | --- | --- |
| The table of purposes, such as diagnosis and exploration | Stayed | We had proposed to remove it, since an agent knows these kinds of question. The owner answered that agents "are bad at coming up with something original if nothing in their context points to the idea", and that the table is small. |
| When to list the implementation gaps | A table became a sentence | The command stays, since nobody would guess it. |
| How to read the principles and assumptions | One paragraph, now an obligation | See `design@methodology@guidance-selection`. |
| A measurement in three kinds of account, and a remark on areas without subjects | Removed | They did nothing for a reviewer who tried the page on fifteen cases. |
| Four of ten occasions for a discovery, disagreement, distinction, compromise and generalisable reasoning | Removed | They belong to design. An investigator who reads neither Design nor Record loses them. |
| Four examples, on an empty field, a failed import, a report after cleanup and two investigators | Shortened | One sentence or one case carries each point. The empty field had three cases that contrasted what each question needs, per `design@methodology@testing-an-answer`. The contrast is gone, and the limit of the answer stays. |
| The example of a surprise, a failure after registering a worktree | Replaced | It did not say what was surprising. |
| The commands that search transcripts, the questions about a citation, the ignored files, the dropped column and the data kept in memory | Stayed | Each answers an effort that was wasted before, or a mistake that looks right. |

### What left Review, and what stayed

We also asked of each piece of advice whether it is an order, a choice or neither, per `design@methodology@instruction-admission`. The steps and responsibilities were plain orders already.

| Passage | What we did | Why |
| --- | --- | --- |
| "Consider" an instructions reviewer when instructions change | An order | The table of questions requires that reader, so the page contradicted itself. |
| Where a reader should dig | An order to name where a mistake would cost most, without one's own suspicion | A reviewer may not know what is planned to rest on the work. A suspicion narrows what it looks for. |
| An answer derived independently | A choice, with what decides it. If it is made, an order to save the result before opening ours | One reviewer reported that order of work and its transcript did not show it, per `design@methodology@review-axes`. |
| How to follow a repair through other callers | An order to read that part of Implement first | Someone who answers a finding may not think of the work as implementing. |
| A last look of the transcript reader at consequential findings and repairs | From "prefer" to an order | The page already sends that reader last. A later repair is judged like any other, so that readings do not go on without end. |
| Expertise that none of the roles teaches | From "can need" to an order, when the work needs it | It is a prompt that an agent might not think of, and it was hidden at the end of another point. |
| What a handover says about earlier reviews | An order, also in Plan | The successor cannot tell what was examined. |
| How a reader gets a draft that is not committed | Added | Nothing said it. |
| An early look, several readers for one question, the reading of a repair | Choices, with what decides each | `design@methodology@early-scrutiny`, `design@methodology@review-axes` and `design@methodology@review-repair-appended-or-folded` leave them to the contributor. |
| The recommendation to have a plan reviewed | Left for later | See `issue@methodology@does-the-design-exchange-work`. |
| Looking inward and outward, and who judges whether a reference was missed | Removed | The shared brief of the reviewers tells them to look both ways and to look through the references. The advice to have established techniques investigated went. The reference on outside sources offers a survey of prior art. That a transcript can show whether a promise to consult a source was kept is in `design@methodology@independent-judgement`. |
| The table on remaining uncertainty | Three sentences | Most rows gave advice that holds for any question. The prompt stays, since `design@methodology@review-repair-appended-or-folded` asks to choose the next action by the question. What to do when readers disagree on the standard is now under "Judge findings". |
| The table on independent derivation | Two rows of four | The one on a missed dependency is in Investigate, and the one on an investigation report served this project alone. |
| Several importers on one format, a broken link, and a fix that closes an issue | One line each, and the last removed | The condition that decides now stands in the advice. |
| Where to look when the release of a slot cannot see everything | Removed | The command says that it cannot, and an agent can work out where else to look. That it misses a program in another directory stays, since the warning does not say so and `design@methodology@worker-lifetime-delivery` asks for it. |
| The new choice that a repair brings | Stayed | It is easy to miss from inside, per `design@methodology@record-searched-before-the-work`. |
| The overstated report, and the sizes of a change | Stayed | Both show a mistake that looks right to whoever makes it. |
| Building in the slots one after the other | Stayed | Exhausted memory affects everything on the machine. |
| "Launch readers together", said twice | Stayed | The second reaches someone who follows the steps alone. |

### What left Plan, and what stayed

What the discussion in `issue@methodology@does-the-design-exchange-work` may change was left alone. That is when to write a plan, the table of its purposes and whether to have it reviewed.

| Passage | What we did | Why |
| --- | --- | --- |
| "The techniques on this page are guidance" | The page now says that it adds no essential responsibilities | The sentence weakened each order on the page. AGENTS.md still calls whatever is not required guidance, per `issue@methodology@advice-that-was-meant-as-an-instruction`. |
| Following a question through the plan | An order, with its occasions | "Occasionally" lets a reader pass over it, and a stale summary is noticed only later. |
| A challenge to the list of users that a plan relies on | An order, where nothing else would show a missed one | Nobody notices a missed user until it breaks. Investigate still says to consider such a challenge, since it speaks of any selection. See `design@methodology@early-scrutiny`. |
| Getting the findings of a review back | An order, if there is a review | Nobody can settle the choice once the owner has left. They need not wait for the whole review, per `design@methodology@plan-handoff`. |
| A trial with the owner | The advice is stated as an order, and the example of the game is half as long | Only the example said it. It stays because it shows a trial that settles one thing while another fails. |
| The owner who is away, a story of 190 words | Three orders before the owner leaves, and what to do if a premise fails | The duties to settle the policy and to check the authority to integrate were buried in it, per `design@methodology@plan-handoff`. |
| Automatic conversion replaced by manual migration | Removed | It told the same migration a third time. |
| What has to come first, and where to divide the work | One table of nine rows from two of six | Several reasons stood in both. The rows stay as prompts, per `principle@would-it-think-of-it`. |
| Extracting a parser, and the port of an older tool | Shortened | The advice stands without the detail. What to check for callers when code moves is in Implement. |
| Two sample notes, on the scope of an update and on a transition | Removed | The advice beside each says the same. |
| How to organise the contributions, and who relies on an intermediate state | Stayed | A mismatched reader and writer is noticed only when users are stranded. |
| Planning the split of a large file beforehand | Stayed | Agents who are only asked to consider a split never make one, per `design@methodology@module-split-guidelines`. |
| Checking that the owner has seen the commitments, and the query that finds less than another plan expected | Stayed | Both are mistakes that look right from inside. |

### What left Implement, and what stayed

| Passage | What we did | Why |
| --- | --- | --- |
| "The techniques on this page are guidance" | Replaced as in Plan | |
| "Consider" a new module for code that belongs in no existing one | An order, after the question whether someone who looks for the code would open the file | Agents add to the file at hand, per `habit@agents@extends-the-file-at-hand`. That habit also warns against a file for every thought, and the question guards against it. |
| "Strongly prefer" to preserve reach during a move | An order to widen no more than the move needs | Nobody notices a caller that gained access. Some moves in Rust have to widen it, per `design@methodology@module-split-guidelines`. |
| "Consider" a tool for a sequence that the next contributor would have to work out again | A choice, with the table that decides it | |
| How to examine a repair | Rewritten without the checker and the installer | Review sends every session here before it repairs code. The story had six outcomes of a policy that no reader knew. The outcomes stay, stated in general. |
| Three stages of a game engine | Three sentences | `design@methodology@unfinished-behaviour` has the case. |
| The saved game that play could never reach | About half | It shows when to question a promise instead of adding a check. `design@methodology@adverse-conditions` has the case behind it. |
| How to mutate what configures the build | Moved to the reference on test oracles | Agents are told to read that page before their first mutation. A warning stays, since the misleading verdict looks like a result. |
| In which files a citation is checked | A link to Record | Record says it, and everyone reads it before a change. |
| A file that holds both one's own edits and a trial | Added | A reviewer found that the page did not cover it. |
| Two equal thresholds, a format that changed twice, the byte order, and the library check that a command hides | Stayed | Each shows a mistake that looks right from inside. |
| Five ways to respond to a failure | Stayed | An agent may not think of accepting a limitation or of removing the capability. |

### What left Author, and what stayed

Author speaks to someone who changes a few sentences and to someone who writes a whole method or role. We first proposed to move all advice for the second to the reference on the handbook, since they would know that they are writing something new. The owner thought that the advice may be useful "whenever substantial changes are being made to the handbook", and that its statements "must continue to hold at least". They were "not sure someone doing substantial changes always knows about it beforehand", and
thought it "maybe easier to notice afterward or in review". If they are mostly examples, they said, "they probably belong to a reference", as for the entries of a record. So the questions stay in Author and are asked twice, before one writes a new method or role and once a large change is drafted. The role that reviews instructions has a row for them too. Only the worked examples moved.

| Passage | What we did | Why |
| --- | --- | --- |
| How a new method works alongside others, about 70 lines | Three questions stay, and the two worked cases are in the reference on the handbook, shorter | See above |
| What a new reviewer could establish | Shortened, and "requiring a remedy can discourage reporting" is an order to let a reader report without one | It holds for a new duty of an existing role too. The reference points to it now. |
| Two tables on what to teach and what it costs | One | Both asked who needs a passage and when. |
| A table that contrasts a responsibility, guidance and a capability | Removed. The table on order, choice and offer below it has the last two, with a capability as an example of an offer | Both chose the force of a sentence. What makes a responsibility essential stays above it. |
| Eight contributions of a passage | A sentence, and two rows in the table of what an edit can lose | Someone who tried the page on cases found that the list never helped. |
| An order needs a case where it would be wrong | Added | Three pages in a row got such an order. One would have told a cold reader what it has to find, one tested only the first step of a plan, and one forbade ordinary moves of code in Rust. |
| What still relies on an example that goes | Added | Reviewers kept finding it. A design described a table that had gone, or a later sentence used its words. |
| When to use an example | An order, in place of a softer and wider text | See "Which examples stay in a method" below. An example that is not needed is to be removed, where the page said to consider it. |
| The syntax of `%%` comments | One sentence stays, and the reference has a shorter example | Agents do not always open the reference before they edit a source, per `grounding@methodology@links-to-references`. |
| Four kinds of work and the upstream issue | Shortened | The advice stands without the detail. |
| The map of standards, and the owner's ruling | Removed | The same |
| The design subject left untouched, the wordings of a review rule, "make the new results match", what agents do with a firm rule, and a condition that reaches too far | Stayed | Each shows a mistake that an author would not notice. |

### Would the reader think of it?

That an agent knows something is no reason to remove it, per `principle@would-it-think-of-it`. A list goes when the text beside it already asks the same.

### Creating an area stays in Record

Moving the map must not make agents "less prone to creating a new area", which was the owner's condition. See `habit@agents@extends-the-file-at-hand`. The old text gave the line for the map only in the long example and
in the advice for a register that starts, and both moved. So Record now has the two steps and the line itself, beside the choice of an area, and tells what to compare before adding to a file. Someone who extends the
file at hand sees nothing wrong, so a pointer would not reach them.

### A reference needs an instruction to read it

The owner believes that agents tend not to open a linked file "if the need for it is not clear in the text", and suggested that an instruction to read it does a better job than a link. We looked in our transcripts, per
`grounding@methodology@links-to-references`. The old link in Record named its occasion, "When writing a grounding subject, see", and hardly anyone who wrote one opened the page first. An instruction to read a page first was mostly followed when it stood in an
assignment or a role, though much less by agents who could think that the page did not concern their part.

The owner then said that "it might be the instructions about reading the reference that are insufficient", and that the existence of a reference that no agent opens is debatable. The instructions were indeed weak. AGENTS.md said that a reference goes deeper into one question,
and never to read one. Of about 63 links to references in the methods, 3 said "read", 25 "see" and the rest neither. So we repair the instructions first.

- AGENTS.md says that a reference which a method says to read before a step is part of the method for that step. Every other pointer stays an offer. A first wording made each line of the list an order too. A reviewer who tried it found that several lines name something that nearly
  all work does, such as writing a test, so a small repair would have owed several pages. An order that is often useless teaches agents to ignore it.
- The pointers left behind in Record say to read the page before a given step, and what it gives.
- Record keeps in a few sentences what every finding needs, such as its source, its conditions and the difference between what was observed and what was concluded. Someone who writes a short observation inside an argument needs these too, and has no reason to open the page.

Then we went through the links in all methods, and the five offers in roles, and asked what goes wrong without the page.

| The reader without the page | What the link says | Examples |
| --- | --- | --- |
| Makes a mistake and probably does not notice | Read it before that step | Moving code to another module, replacing something, a search for a lost reason, saving a discussion, a first mutation, wording or removing an instruction |
| Notices the difficulty | Offers it, and names the difficulty | “If you cannot, the report example shows how to choose the level”, about a function that is hard to follow |
| Misses nothing | No link | Architecture and test oracles as words in a table of Assessment |

A link now points to the one section that it means, where there is one. An agent that is told to read has fewer lines to read then, and a page of 2,000 words for one example looks optional.

The lines of the list in AGENTS.md name a difficulty or a step. Some named an activity that nearly all work has, such as communicating evidence, and so did not tell a reader when the page would help. Nearly all work assigns a reviewer, so the line for `habits` names that for the first time only, and Review now has the main advice itself, to leave one's own conclusion out.

A reviewer traced the wording through eleven real tasks on paper, and three things to watch came out of the reviews.

- **An offer to someone in doubt can reach nobody.** A first wording offered the page on test oracles to a reader who cannot say what a test would catch. An agent can nearly always name one fault, per `habit@agents@trusts-a-test-by-one-fault`. So Implement names what they can see, an expected value that comes from the code under test.
- **The condition has to be an event.** "Code that mixes decisions with effects" fits nearly every function or reaches only those who already see the mixture. "A function that reads or runs something and also decides what the result means" can be checked, and the order holds only where a test or a second caller needs that decision.
- **An order needs its limit.** Some edits of a grounding subject only repair a citation. So Record asks to read the page before one changes what the subject claims.

Whether this works is open, per `issue@methodology@do-agents-read-the-references-now`.

- `relies-on` `grounding@methodology@links-to-references`
  If agents followed an offer when the occasion arises, the wording would matter less.

### Existing entries as examples

The owner suggested to rely more on the entries that a project already has, since agents read well formed and reviewed ones all the time. An investigator who looked at the examples of the methods proposed how. Record tells a writer to open two before the first of a kind, to take their
form and to judge their reasoning by the method. We expect that a record can hand on a bad habit too, as neighbouring tests did in `design@methodology@instruction-admission`. Whether two is enough, or whether agents pick good ones, has not been tried.

### Which examples stay in a method

One stays where a capable reader of the general sentence could make the mistake without noticing, or knows what the sentence asks for and could not see how to reach it, per `design@methodology@teaching-a-method`. The others go, or shrink to the condition that decides. An example that only shows how to write an entry can go
to a reference for new projects. We judge each together with what else could leave its method. `issue@methodology@how-many-examples-do-the-methods-need` has what a survey found.
