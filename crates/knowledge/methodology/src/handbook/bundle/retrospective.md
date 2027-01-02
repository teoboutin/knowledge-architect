%% See `design@methodology@session-reports` for the whole page.
# Learn from how the work went

A review examines the result of the work. This page is about the way of working, with its
methods, its tools and the project's own instructions. While you follow a method you may not
notice that the method is wrong. Someone who reads how several pieces of work went can.

## Leave a short report

If the project or the owner names a directory for session reports, leave a file of about 200 words there after a
substantial piece of work, and tell the owner in a few lines what it says. Without such a
directory you may still tell them how the work went. Write one for work that belongs together, even if it took several merges. A small
task needs none. The main session writes it, and an agent it launched does not.

| Say | Example |
| --- | --- |
| What happened | "Two importers, and a migration of the old files. Three reviews, the last after the owner changed the format." |
| What helped, with the event that shows it | "A reviewer tried to start from the plan alone and could not. The sample files existed only on my machine." |
| What got in the way | "Every reviewer rebuilt the project, and I waited an hour for them." |

Tell each as something that happened. "I looked for a command that compares two exports, found none
and wrote a script" shows a lack to whoever reads several reports.

%% The form had a row "What was missing". It asks for half a solution, and the first report answered with a safeguard that nobody can build. Do not bring it back.
%% See `habit@agents@magnifies-the-incidental` and `habit@agents@states-false-things-with-confidence`.
- **Describe before you judge.** "The review of the plan took longer than the work" helps the reader even if
  you think the review was right. Say too what you did only because an instruction asked for it.
- **Tell the trouble and leave the repair out.** You saw one place where it showed. A repair thought up on the spot for that
  place can leave a larger problem standing and make it harder to see. Someone can work one out later, with more cases in view, if
  any is needed at all.
- **Do not turn a failure into something that was missing.** Suppose you gave the owner a wrong count. "Nothing warned me that
  the count was wrong" sounds like an observation. It assumes that something could have warned you, and the next agent may try to build
  it. "I counted from a summary, and a reviewer who opened the files found another number" is what happened.
- **Leave out a lapse that was caught** unless it shows something about the way of working. A few
  lapses are normal. Tell about a mistake that reached the result, and how it was noticed.
- Write a number only if it matters, and check it.
- If nothing stood out, say what happened and stop. Do not look for a finding to fill the report.
- Name the file after its date, project and subject, since one directory can serve several projects. Give
  the version of knowledge-architect in it, and for a finding on how the harness behaves, the harness and its version too. Follow the project's
  policy on private details.

**Nobody owes a report anything.** The owner reads it when they like, and no one has to sort or
answer it. So it does not replace the usual ways. A defect, or an improvement you want kept, still needs an
issue, and what the owner should know now belongs in your message to them.

## When agents try a new method

Agents are the ones who work under a method, so real sessions show how it does. Write down beforehand what you
want to learn, such as where a reviewer was blocked or which step nobody used. Ask the sessions
that work under the method to cover it in their report. Stop asking once you know.

A session tells what it noticed. It can follow every step and still miss a defect, so
examine some of the results as well.

## Ask the reports a question

Start from a question, or from a trend that someone noticed. Reading a whole
collection to see what it holds costs a lot and tends to return what reviews already caught.

%% See `design@knowledge@interpreting-reports`.
- **Open the reports.** A list of findings that others extracted makes different events look alike. Do not count from it. Such a list, or a
  search for a word, can help you choose which ones to open.
- **Check what still applies.** A report describes the methods of its day. A repair proposed in it is an idea of someone who saw one place.
- **Ask what a sentence takes for granted** before you act on it. "There was no check for this" assumes that a check is possible and
  worth having. Go back to what happened.
- **Ask who caught the problem.** A mistake that a reviewer found can show that the review works.
- **Look for what the events share.** One episode with its cost can say more than ten mentions of a lapse.
- **Ask whether the method fits at all** before you add to it. Many small corrections can slowly bend a method until
  it serves nobody. Try removing a requirement, making something easier to find, offering an example or building a
  tool.

Then go on with ordinary [investigation](handbook:methods/investigate.md) and
[design](handbook:methods/design.md), or with [authoring](handbook:methods/author.md) when an instruction should
change. Leave the reports as they were written, and put what you conclude somewhere else. A finding you do not
use needs no answer.

## Pass experience on to others

Keep apart what concerns your own project and what could help the maintainers of a tool or
handbook that you share. Sending them something is voluntary. For
knowledge-architect, open an issue at https://github.com/teoboutin/knowledge-architect/issues. Write
a short account that can be understood without your project and holds nothing private, such as its code or its names. Show the owner the text and wait for their permission, since an issue there is public.
