%% See `design@methodology@observed-habits`. The evidence is in `register@agents@habit`, which adopting projects do not receive.
# What agents tend to do

Read this when you write instructions for agents, assign a reviewer or ask
why a mistake keeps coming back. Most of these habits were seen again and
again while several projects were developed with agents. The one about outdated
instructions comes from a published study. The agent does not
notice them, and the result looks fine. So an instruction has to say exactly
what to compare, or someone else has to look.

%% See `habit-area@agents@owner`, `habit-area@agents@claims` and `habit-area@agents@knowledge`.
| Habit | How it shows | What helps |
| --- | --- | --- |
| Inventing a fact to justify a choice | "Users will expect this" or "someone may call it from a script", when nobody said so and the project holds nothing about it. | Ask where the fact comes from. Let "this is a guess" be a good answer, and ask the owner. |
| Giving too much weight to what the owner says | "Looks right" becomes "the owner decided", and nobody questions the choice again. | Take the owner out of the sentence. Is a reason left? |
| Losing the owner's doubt | "I think" and "likely" are gone from the record. | Compare with their own words. |
| Stating false things with confidence | A count, "nothing else uses this" or "the tests pass", written from memory in the same tone as checked facts. | Run it again, open the source or have a fresh reader go through the statements. |
| Building on a wrong premise | The reasoning is sound and its first statement is not. It may come from the owner, a document, another agent or the agent itself. | Go back to the first statement. Give a reviewer the question and the sources without your conclusion. |
| Following an instruction that is out of date | The agent notices that the file and the code disagree, and follows the file. | Keep instructions few and current. Say what wins when they disagree with the project. |
| Settling a goal by one reading | "The goal requires this", when its words allow something else. | Say which reading you took and what the other one would lead to. |
| Contradicting a recorded design without saying so | An alternative that was set aside comes back as a new idea. | Start from the designs of the area and ask of each whether the work still agrees. |
| Stretching an argument to a new case | One more sentence in an existing design, which its reasons do not support. | Reread the argument with only the new case in mind. |
| Losing conditions in a rewrite | The shorter text reads better and has lost a limit. | Put both versions side by side. |
| Applying a rule where it was never meant to go | Work done only because a rule asks for it. | Say what the rule is for and what is enough. |

## When you write an instruction

Try the new wording on each habit that could meet it. For example, "record
what the owner decided" asks an agent to tell a decision from a polite yes.
An agent that gives too much weight to the owner's words will find decisions
everywhere.

%% See `grounding@methodology@following-a-wrong-user` and `habit@agents@states-false-things-with-confidence`.
- **Say what to compare with what, and what to do if they differ.** "Be careful" and
  "ask if you are unsure" help little, since the agent is sure. "Compare the user's last message with the code, and say
  so before acting if they disagree" changed the behaviour of every coding agent in one study.
  It has a cost, as the agent then also questions some things that are true.
- **Say it where the action happens.** A rule to check each claim before a commit,
  read hours earlier, was still broken at least once in 103 of 126 sessions whose reports we read.
- **Ask for something visible in the result**, such as a sentence that still holds without the
  owner in it. A judgement about what someone meant leaves room for the habit.
- **When you ask for a reason, say what to do if there is none.** An agent that has to
  give a reason will find one. Earlier instructions of ours did this, and records ended up with arguments nobody had held.
- **Before you remove an instruction, ask which habit it held back.** It may
  look excessive because it worked. Say in a comment beside it what it protects.
- **Do not write a rule for each habit.** Agents follow rules beyond their
  purpose, which is a habit too.

## When you assign a reviewer

A reviewer is an agent with the same habits. Told that a change is safe
because nothing else calls a function, it may reason from there. Give it the question, the
work and where to look, and leave your own conclusion out. Asking a reader to
disregard a conclusion it has seen does not work well.

You choose the reviewers, and you may not see the question your work raises. A reviewer
who names a question that nobody was given is doing you a favour. Send
someone for it.

## Habits of your own project

Models change, and your project may meet others. When the same mistake
returns under different agents, write down what they did, how it showed and what
caught it, before you write a rule. Keep what you saw apart from why you
think it happens.
