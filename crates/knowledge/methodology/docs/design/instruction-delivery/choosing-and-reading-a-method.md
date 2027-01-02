# Choosing and reading a method

How a reader recognises which method a situation calls for, also when a change looks small, and what they have to read in full.
Also what makes a page a method, and how long it may be.

## How does someone recognise which chapter to open? `subject:method-occasions`

### Describe the situation before the reader knows the technique

A contributor wondering whether a test would notice a mistake can
recognise that question without knowing the term “oracle”. A catalogue
that names only the technique asks a newcomer to supply the connection
that an experienced contributor has learned. Give an occasion for
consulting each reference too. References offer deeper help as needed.

### Avoid bringing in a whole procedure through a shared word

An early reading of an experiment needs Review. Triggering Contribute
on every request for independent scrutiny also brings the project's
integration procedure into the discussion. Likewise a one-off search
assignment needs a question and evidence routes. Author earns its
place when shaping instructions that will govern future assignments.

A documentation change can require verification even when it touches
no executable behaviour. Recording reaches that reader and can teach
how to check an explanation. Keep
guidance about documenting code and citing its reasons in Implementation
where an engineer changing behaviour needs it. File location alone
cannot distinguish editing a comment from altering a test. Local file
standards still apply. Keep a route from Contribute to the repair
guidance because an integration conflict can turn into a code change
after the contributor has finished implementation.

### Knowing that a method exists is only the start

The catalogue in AGENTS.md can tell someone that a method exists.
It gives no assurance that they will open the chapter containing a
project addition. Trace the reader’s route to the actual instruction
before relying on that addition or copying its contents into the role.

The catalogue alone can miss someone who has already begun work.
See `design@knowledge@methods-together`. At the close of design,
point to transcript review even for a discussion that leaves only a
record. Someone who sees no code change may never think to prepare
a contribution for review.

## Recognise when to investigate a design before judging its scope `subject:recognise-design-work`

### Why the request itself is the signal

A request can look settled because the owner suggested a solution.
A one-line repair can reverse a consequential choice. If a reader has
to decide the design is unsettled before consulting the method that
teaches that judgement, they may never reach it. The same difficulty
arises when the owner questions a design without requesting an edit.

Use the request or the impending change as the signal. Investigate to
establish scope. Consult design to decide what needs discussion and
recording to notice knowledge while the reasons are available. Reading
the methods costs time even for small work. Reuse them across related
actions and let the investigation determine how much work is warranted.
An investigation can also end in an explanation alone. A surprising or
costly result can call for recording even then.

### What does it cost to recognise a small change?

A shortcut for apparently small changes would ask a newcomer to
recognise the consequences before learning where to look for them.
We accept the initial reading cost even when investigation confirms
a trivial repair. The owner reports that routinely loading substantial
instructions worked well in earlier Claude sessions. That experience
supports trying this scope here, with no assurance about other readers.
They also expect a small task to use the methods lightly. The chapters
were written with larger work in mind and leave much to discretion, so a
short repair that skips a technique is no sign that the instructions
failed.

General engineering competence can produce a plausible reason for an
existing mechanism. Several reasons may fit it equally well and imply
different choices when the mechanism changes. The owner reports losing
important reasoning across two refactors here. For example, a shorter
method can keep every action yet lose the example that taught someone
when to question the action. By the time the replacement works, the
occasion to notice that loss may have passed. This is why Recording
belongs alongside investigation and design from the outset.

Evaluate the cumulative cost separately from whether a reader receives
one chapter intact. A session can have ample space and still lose the
middle of a tool result. After compaction a summary can retain the
decision while losing the example that shows when to reopen it.
Restore missing methods and reuse complete current readings. See
`grounding@methodology@handbook-file-reads` for the measured cost
and the limits of transcript evidence.

## Let the reader select a method `subject:readers-choose-the-method-not-a-tool`

A discussion can alternate between investigation, design and recording.
A repair can reopen any of them. Someone has to notice each time that
another method now applies, and the reader is the only participant who
sees every change of direction.

### Why no tool chooses the next chapter

A tool selecting the next instruction needs a description of the
situation. The agent would have to keep supplying one in a second
representation, and the tool could still miss a consequence the agent
discovers while working. We tried tracking work mechanically to deliver
the matching guidance. The owner recalls substantial administrative
effort for little value. See “Two ways of anticipating the next activity” in
`grounding@methodology@repeated-instructions-drifted-and-lost-conditions` for
that account and for the opposite difficulty of writing out every return
to an earlier activity.

Describe when each method helps and link to it from the
places that raise the question.

## What makes a page a method or a reference? `subject:a-method-guides-an-activity`

### An activity, or something to look up

A method guides an activity that someone undertakes. A reference supplies
knowledge that someone looks up in the course of one. The difference
decides how a reader treats the page. A method can state responsibilities
and deserves a complete reading before the activity starts. A reference
can be opened at the passage that answers the question.

An activity can be optional to start and carry responsibilities once
undertaken. Nobody has to adopt our tools. Someone who does makes choices
about how the project will operate, whether or not they ever need the
details of configuring a particular CI host. On these grounds
setup is a method, `design@methodology@setup-starts-from-the-project`, and host instructions are reference material.

References hold the deeper techniques that only some work needs. The method keeps enough to recognise the
problem before the reader knows the technique by name.

### Would each reader of a reference need the rest of it?

A page is divided where two kinds of reader open it and no task needs both parts. Whoever saves a discussion before a merge, or looks for an answer of the owner after a
compaction, has no use for the page on recovering a lost reason. So these are two pages, although someone who recovers a reason sometimes needs an exchange too. A link leads there.

A link to one section does not spare its reader the others. Agents have no reliable way to read one section, and with the file reader they nearly always took the whole page. In the saved
transcripts of one machine on 2 January 2027, 166 such reads were whole and 2 partial. Reads through a shell were mixed. They can miss a part, or have their output cut.

Each page adds a line to AGENTS.md, which every agent reads. So parts that are mostly needed together stay together, such as finding an oracle and judging a mutation that survives.

### Why is the page on retrospectives a reference?

The page on retrospectives stays a reference.
AGENTS.md names the occasion, and writing a short report takes no method of its own. The owner once thought that it could become a method
about finding ways to improve how we work. Reconsider if readers of the reports need more help than the page gives.

## What does an agent read in full, and when again? `subject:principles-and-methods-are-read-in-full`

Someone who received part of a method, or only the titles of the principles, may not notice what is missing.

### Can a reader use the chapter in full?

A contributor can consult several chapters as the need arises. The
risk within one chapter is different. A reader can miss a truncation
notice and lose the qualification that makes an instruction safe to
apply. Even the last line can survive a cut in the middle. Teach readers
to check the ranges they received and recover missing text. This also
covers additions an author of a shared method could never anticipate.

### Can a list of titles stand in for the text?

While preparing 102e30b5b a session handled the same difficulty in two
ways. It noticed that its first shell calls had returned previews of the
methods and read each chapter again in full. It then asked for the
principles, the assumptions, an index of the goals and two issue searches
in one command. That answer was cut too. This time the session listed the
headings and opened the one goal that looked relevant.

We found no decision it got wrong as a result. The session may have seen
the methods as instructions to follow and the foundations as an inventory
to choose from. Nothing in the exchange confirms that reading. The risk
is easier to establish. A title states what a principle asks, while the
condition that brings it to bear on this change, or excuses the change
from it, may appear only in the body.

So every agent reads the assumptions in full before it concludes anything from what it observes, and the principles before it takes a decision. The owner stated this on 27 December 2026. "Principles and assumptions are always needed to understand the project, and before taking any decision or reaching any conclusion about an observation."
At least, they said, a conclusion about an observation needs the assumptions, and a decision needs the principles, and reading them is important, "it comes just after the goals, maybe at the same level".
So AGENTS.md has a section for them after the goals. An observation is read through assumptions too, so someone who only explains a behaviour needs them as much. AGENTS.md says it, and not only Investigate, since an agent with a role may never open Investigate. It costs every agent about 5,000 words here, and little in a young project.

The goals are read in full before a choice that could change what the project does for its users, what they can rely on or what it spends effort on. AGENTS.md and Investigate have the same condition. The duty for the two other files is wider. Readers consult the design subjects behind the declarations
as the question asks. Name the files and ask for a separate read of each. A harness cuts the output of a command sooner than a file, per `grounding@methodology@handbook-file-reads`, and a collection can outgrow that. Combining
several commands can turn individually readable answers into a single
preview. A project whose foundations no longer fit in a few reads would
have to weigh this again. Reading everything would then compete with the
work, and choosing by title would still hide the same conditions.

### When does a contributor need the method again?

A summary can preserve the result of an investigation and lose the
conditions for involving the owner, or omit a project addition at the
end of a chapter. Ask contributors to work with the full applicable
methods in context. After compaction, recover what is missing for the
activities that continue. Elapsed time alone tells us little about
what the harness has retained. Resuming with the same full context
requires no restoration.

A switch of activity can add a method without displacing another.
Requiring a fresh read on every switch would repeatedly deliver the
same chapters during iterative design.

- `relies-on` `grounding@methodology@handbook-file-reads`
  It shows that a tool can return part of a page, and which ones do.

## When is a chapter too long? `subject:no-handbook-page-over-40000-bytes`

Some tools return only part of a long page, and a reader may not notice.

### A useful split around 30 KB

Use 30 KB of published text as an occasion to look for a useful split.
Refusing a page at that size would reject readable chapters and give false confidence
about others.

Record, Investigate, Implement and Author are longer than that. Their passages have been judged one at a time, per `design@methodology@what-a-method-keeps`. So most of their length is on purpose.

### No page of ours goes over 40,000 bytes

Codex shows a command's output up to about 10,000 tokens, which it counts as four bytes each, and leaves out the middle of anything longer. An agent that reads Record before a change would then lack some of its advice. A mark in the text says so, and
AGENTS.md asks to check for missing ranges, but a reader who overlooks both has no other sign. So a test in `path@testing@tests/handbook.rs` keeps each page of our own handbook below it.

- The limit is 39,500, since the shell can add lines of its own to the output, such as the errors of a sandbox.
- It does not cover a call that sets a lower limit, several pages printed in one call, which share the limit, or line numbers that a command adds. With them Record is over it.
- It counts our own additions, since they are part of the page. Other projects can go over with theirs. Whether `generate` should tell them is in `issue@methodology@a-page-can-outgrow-one-read`.
- Author is at it. Record was too, within days of being shortened, until parts of it moved to other pages. Whoever adds to such a page has to take something out, or move a part whose reader notices the need, per `design@methodology@what-a-method-keeps`. That sets a size above the judgement of a passage, which we otherwise avoid. We accept it because the text that Codex leaves out is chosen by nobody.
- An agent could read a page in two calls, and a project could raise `tool_output_token_limit`. We have tried neither. Both ask every reader or project for something, and the test asks only us.

### What a split has to keep

Keep the occasion visible before the reader needs to choose a method.
Teach enough in the method to handle an ordinary case, including a
worked example where a distinction is difficult. Put deeper help
where a reader who recognises the special case can follow it. Test
the assembled chapter through likely reading tools. Cutting the
example to fit one tool can leave a complete but unusable chapter.

- `relies-on` `grounding@methodology@handbook-file-reads`
  The Claude Bash preview motivates the size at
  which to look for a split, and the cut of Codex the firm limit. If a harness changes its limit, the size can follow. The
  need to check for missing text stays.
