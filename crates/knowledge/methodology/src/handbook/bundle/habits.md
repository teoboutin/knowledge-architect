%% See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`. The evidence is in `register@agents@habit`, which adopting projects do not receive.
# What agents tend to do

Read this when you write instructions for agents, assign a reviewer or ask
why a mistake keeps coming back. We saw most of these habits while several projects were
developed with agents, some of them many times and some only twice. That an idea is not raised unless something suggests it is an impression, which nobody has counted. The one about outdated
instructions comes from a published study. Often the agent does not
notice. Sometimes it does, and carries on. Either way the result looks fine. So an
instruction has to say exactly what to compare, or someone else has to look.

%% See `habit-area@agents@owner`, `habit-area@agents@claims`, `habit-area@agents@knowledge`, `habit-area@agents@instructions` and `habit-area@agents@code`.
| Habit | How it shows | What helps |
| --- | --- | --- |
| Inventing a fact to justify a choice | "Users will expect this" or "someone may call it from a script", when nobody said so and the project holds nothing about it. | Ask where the fact comes from. Let "this is a guess" be a good answer, and ask the owner. A possible use is a good reason to look for one, and no ground for a design. |
| Giving too much weight to what the owner says | "Looks right" becomes "the owner decided", and nobody questions the choice again. | Take the owner out of the sentence. Is a reason left? |
| Settling alone what was the owner's to decide | A ruling is overridden on the agent's own reading, or a question about a choice they had reserved or already made gets no answer and the work goes on. | Look up what the owner instructed, refused or reserved here. Have someone compare the exchange with the result. |
| Losing the owner's doubt | "I think" and "likely" are gone from the record. | Compare with their own words. |
| Stating false things with confidence | A count, "nothing else uses this" or "the tests pass", written from memory in the same tone as checked facts. | Run it again, open the source or have a fresh reader go through the statements. |
| Treating a small error as a serious one | A count was slightly off. The agent apologises at length, reopens what was settled or proposes a rule, though the conclusion stands. | Ask first whether a conclusion changes. State a number only as surely as you know it. |
| Taking a tool's verdict for more than it shows | "The citations were verified", when a check found that each one names something, and nobody read whether it supports the sentence. | Let the output of the tool name what it judged. |
| Building on a wrong premise | The reasoning is sound and its first statement is not. It may come from the owner, a document, another agent or the agent itself. | Go back to the first statement. Give a reader the sources without your conclusion. |
| Following an instruction that is out of date | The agent notices that the file and the code disagree, and follows the file. | Keep instructions few and current. Say what to do when they disagree with the code, since either can be wrong. |
| Settling a goal by one reading | "The goal requires this", when its words allow something else. | Say which reading you took and what the other one would lead to. |
| Contradicting a recorded design without saying so | An alternative that was set aside comes back as a new idea. | Start from the designs of the area and ask of each whether the work still agrees. |
| Stretching an argument to a new case | One more sentence in an existing design, which its reasons do not support. | Reread the argument with only the new case in mind. |
| Skipping what is worded as advice | "Consider" and "see" are read as optional, and the step does not happen. | Write what you expect as a plain instruction, with its moment and its limit. Say it openly where the choice is theirs. |
| Skipping a step that costs much or seems pointless | An order is read, and the work ends without it. The step would have taken long. We expect the same where it questions something that the agent is sure of. | Make the step cheaper. Otherwise [say in a sentence](handbook:methods/author.md#when-does-an-order-need-its-reason) what the agent cannot see and who would pay for it. |
| Not raising an idea that nothing suggests | The agent may know of another way or another kind of question, and does not mention it. | Put a short list of prompts where the choice is made, or ask someone who has not seen the proposal. |
| Adding to the file at hand | A subject or a function goes into the file that is open, though it barely relates to the rest. Nobody would look for it there. | Compare what is added with the title and opening of the file. Make a new area or module easy to start. |
| Losing conditions in a rewrite | The shorter text reads better and has lost a limit. | Put both versions side by side. |
| Making much of a detail | A remark in passing hides what matters more, or becomes the reason for a design. "37 tests added, 258 in all" goes into a document, and later agents keep it up to date because somebody found it worth recording. | Ask [what a reader will learn from it](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement), before you write it and before you update it. Often the answer is what the number means, or nothing. Give a remark the reach its author gave it. |
| Telling the change | "We moved this to", "the page now also says", in a design or a comment written just after the edit. The next reader never saw the earlier version. | Ask [whether it would be worth writing](handbook:methods/record.md#explain-why-it-is-this-way-now) had the project come there by another route. Have someone read the result before the diff. |
| Dropping part of a report | The first claim of a finding is repaired. The second, a remark outside the question or a question for the owner gets no word. | Have the last reviewer compare the reports with what became of them. |
| Keeping the old form for nobody | An alias, a near copy of a function, a reader for an old format or a fallback, and no one who still needs it. | Ask who would still use it, or which promise covers it. Compare with the last release and not with the last commit. |
| Applying a rule where it was never meant to go | Work done only because a rule asks for it. | Say what the rule is for and what is enough. |

## When you write an instruction

Try the new wording on each habit that could meet it. For example, "record
what the owner decided" asks an agent to tell a decision from a polite yes.
An agent that gives too much weight to the owner's words will find decisions
everywhere.

%% See `grounding@methodology@following-a-wrong-user` and `habit@agents@states-false-things-with-confidence`.
- **Say what to compare with what, and what to do if they differ.** "Be careful" and
  "ask if you are unsure" help little, since the agent is sure. In one study every coding agent did better when
  told to check the user's message against its own explanation and the repository, to point out a misunderstanding and to ask before acting.
  It has a cost, as the agent then also questions some things that are true.
- **Say it where the action happens, and do not rely on that alone.** Whoever read a rule hours earlier may not think of it when the
  moment comes. Repeating it at that moment can help, and many agents still slip. Where a slip is costly, let a second reader look too. A tool
  can repeat a count or a search. It cannot judge whether a statement is true.
- **Ask for something visible in the result**, such as a sentence that still holds without the
  owner in it. A list that only proves that a step was done helps no reader, and gets filled in by habit. A judgement about what someone meant leaves room for the habit.
- **When you ask for a reason, say what to do if there is none.** An agent that has to
  give a reason will find one.
- **Before you remove an instruction, ask whether it held a habit back.** It may
  look excessive because it worked. If you keep it for that, say so in a comment beside it. If you find
  no such habit, do not look for a far-fetched one. Say so and judge the removal on its merits.
- **Do not write a rule for each habit.** Agents follow rules beyond their
  purpose, which is a habit too.

## When you assign a reviewer

%% See `grounding@methodology@reports-and-self-checks` on disregarding a conclusion.
A reviewer is an agent with the same habits. Told that a change is safe
because nothing else calls a function, it may reason from there. Give it the work and what it is for,
and leave your own conclusion and your questions out. Asking a reader to
disregard a conclusion it has seen is less sure.

You choose the reviewers, and you may not see the question your work raises. A reviewer
who names a question that nobody was given is doing you a favour.
[Judging findings](handbook:methods/review.md#judge-findings) says what to do with it.

## Habits of your own project

Models change, and your project may meet others. When the same mistake
returns under different agents, write down what they did, how it showed and what
caught it, before you write a rule. Keep what you saw apart from why you
think it happens.
