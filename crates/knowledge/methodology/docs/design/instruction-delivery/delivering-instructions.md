# Delivering instructions

## Publish the introduction and handbook together `subject:root-introduction`

A contributor arrives to repair a build that fails before producing
anything. They need the setup instructions most at the moment when no
command of the project can print them. Our earlier delivery had readers
obtain guidance by running a command. Committed files remain readable
when the build is broken. They also let someone else see what a session
could have read at a particular revision, where a transcript may show
only fragments of it.

Publish one edition, with AGENTS.md as the entry point and the chapters
beside it. Generate every page from one set of sources so that the
introduction cannot describe a handbook the project does not have.

### What should a newcomer meet first?

Let the project speak first. A newcomer needs to know whose work
the page describes before reading examples shared by unrelated projects.
Introduce the vocabulary of the record before the methods use it.

Demonstrate the first lookup with the goal register. Choosing a particular
goal would make the introduction change as goals move and leave a new
project with no example until it has a goal. A register lookup also
teaches the reader how to get an actual citation from this project.

Give readers a way to start without knowing the responsible component.
For example, someone investigating a truncated listing may suspect
the query tool while an existing issue explains how an agent read
the result. Offer the project-wide issue search at entry. Teach
filtering and its limits at diagnosis, where it can save a reader
from losing part of a long listing to a tool's output limit.

### Why each subject stands in one place

Every session and agent reads AGENTS.md, projects add their own instructions to it, and
Codex reads 32 KiB by default. A page whose subjects stand in several places grows, since each return has to introduce its subject again. The owner suspected this of ours when it held 31 KB, that it had come to carry too many examples and reasons and had
"got a bit disconnected between subjects covered, which leads to longer sentences needed when reintroducing a subject". Review stood in three places and citations in two tables.

So a subject has one
section, which stands beside the list that the generator adds. How to read a method stands above the list of methods, and how to
cite a component above the map. The essential
responsibilities are listed once in short, each with a section on how to apply it. A reader can take in the whole list, and a reader who comes back finds
the details of one. The methods are arranged in the same way, per `design@methodology@methods-gathered-by-subject`.

The responsibilities come after the goals, the table of knowledge and the map, so that a reader knows what a goal, an issue and the record are when
a responsibility names them. The cost is that they come late, and later still in a project with many goals and components. The goals differ in each project and a new one has none, so the
shared text may use the word goal and never rely on what the list says.

Before you add to this text, look for the section that has the subject. If a method can say it in time, say it there, and leave most examples there too. Before you remove a rule, look whether it holds back a habit in `register@agents@habit`. Many do.

### Why the lists have no links

The directory stands once above each list, and a line has the
path below it, which an agent can join. Repeating the long path of the handbook as a link in each line would add 1.3 KB to our AGENTS.md, and every session and agent reads it. A person has the links in the handbook index.

We kept every reference in the list. The index has them all too, but that is one more file to open before a reader knows what exists.
The methods lead to most references too, but only someone who has opened the right method meets them there. `grounding@methodology@links-to-references` tells how seldom such a link is followed.

### Who may change a published page?

Editable project sources live apart from the generated files. After
adoption the whole generated directory belongs to the publisher, so
that a renamed chapter leaves no obsolete copy for someone to follow.
An edit made directly to a page disappears at the next generation. See
`design@check@one-list-of-generated-files` for how publication and
retirement work together.

Adoption is more delicate because the project may already have written
its own introduction. Carry the whole text into the editable sources and
publish it from there. Refuse text that already uses the handbook's syntax,
since assembling it would change or drop what the project wrote.

Committing generated pages costs larger differences whenever the map
or a shared chapter changes. It can also stop a rewrite of history when
two commits conflict there, as
`design@check@history-gets-generated-files-from-the-checker` explains.
We accept both so that readers can open their instructions without
running anything. A harness that delivered project instructions reliably
without a build would be a reason to look at this again.

### Which revision should a review example name?

A new repository can have a local main and no remote. A preview
against origin/main then fails before the contributor sees the
assignment. Generate the comparison argument from the manifest base
alongside the project command. Where the declaration is absent, use
main in the example because setup creates that branch. Keep the
choice of an earlier checkpoint visible for intermediate reviews.

A comparison revision can name a remote-tracking ref. Procedures for
starting work and advancing a local branch have their own reasons
to name a local ref. Stripping a prefix would also misinterpret a
local branch whose name contains a slash.

### Which parts should reach an assigned reader?

A reviewer needs the intended use and standards of the project. An
investigator needs to recognise the right register or component before
choosing where to look. Neither should have to rediscover the project
layout or infer that instructions to start a new contribution belong
to someone else. Directing every worker to the whole root page and
copying that page into every role both expose them to the same problem.
An agent launched by its harness receives the whole page anyway. Its
definition has to say which directions belong to the caller. See
`design@methodology@agent-definitions`.

Give an agent AGENTS.md and its role. AGENTS.md brings the purpose of
the project, the knowledge guide, the map and the lists of methods. The
role brings the assignment. The published role holds the same text as the
definitions, so someone without either harness can hand it to a worker.

Repeating the context of AGENTS.md in each published role would help a worker that starts without AGENTS.md, and an owner could read everything a worker received in one file. Workers of our own launcher did start that way. But
agents launched by the harness receive AGENTS.md, so most would read the same context
twice, and it would make up more than half of the text of the roles. A worker
started without AGENTS.md depends on following the direction in the
role to read it. We accept that because the project map changes often and
a second copy can only repeat it. If workers without AGENTS.md became the usual case, this would have to be weighed again.

Keep project.md and introduction.md apart as sources even though agents
now receive both. In a project's own sources the first describes the project and the second directs
a main session. A role asks its reader to leave such directions to the
caller, which is easier when they sit together under a heading of their own. In the shared text the first holds the record and the
responsibilities, which bind agents too, and the second how to work. An agent launched without a role learns in the first what to leave to
the main session.

## Put the whole role in the context of a native agent `subject:agent-definitions`

A main session can launch a general agent and tell it to read a role.
The agent may print the page with a shell command, receive part of it
and carry on. Whoever reads the page controls how much arrives, so no
page size makes delivery certain. The owner wants a guarantee that the
agent has its brief. That was their most important reason for definitions.

Generate an agent definition for each role in the format of each harness
the project selects. The harness puts the text in context before the agent
does anything. A definition also offers one role at a time, which
discourages asking one reviewer to cover them all. Claude Code and Codex
have no way to import the published page, so each file holds the text.
We generate only for these two. Another harness can use the published role.

- `relies-on` `grounding@harnesses@native-agent-definitions`
  The two harnesses, in the versions examined, cannot import a role and
  put a definition in context whole.
- `relies-on` `grounding@harnesses@role-definitions-arrived-whole-in-trials`
  Claude Code and Codex delivered every definition whole to real agents.

### Why are methods plain pages and not skills, when roles are native agents?

Before 0.13 the methods were skills of the harness. The owner explained on 24 December 2026 why the two differ now.

| | What the harness adds | What it costs us |
| --- | --- | --- |
| A method as a skill | Another way to deliver and find a page of documentation. The result is the same. The settings of each harness restrict access more than they help. | A form for each harness |
| A role as a native agent | A context of its own, messages to a running agent and other means to communicate | A form for each harness |

So the same cost buys something only for roles. Each harness would also need its own copy of every method. Someone who meets several copies has to find out
which one counts. The handbook is one set of pages in one place. Keep this difference if someone proposes one mechanism for both. If a harness comes to offer something for methods that a page cannot, look again.

### What a definition leaves out

Leave out AGENTS.md. The harness normally supplies it, and it would more
than double the size of most roles. This can fail. Claude Code ignores
AGENTS.md when it finds a CLAUDE.md, and Codex stops reading at 32 KiB.
The opening asks the agent to read the file if the map or a list is
missing, or if its session started outside its checkout. That read can be cut
like any other.

The same AGENTS.md tells a main session to arrange work and dispatch
agents. The opening says that those directions belong to the caller.
The published role leaves it out too and differs only in its links, which
start from its own file.

Set no limits on tools or permissions. The owner has seen agents without
the access they needed investigate poorly and report nothing amiss, and
prefers to isolate them from outside the harness. The closing asks for
anything missing to be reported. Withholding `Write` alone would prevent
nothing, since the shell writes too. An auditor here was once told to write
drafts with a tool list that left it out.

- `relies-on` `assumption@cooperative-participants`
  With every permission, only the agent's conduct keeps it to its task.

### How the harness finds the agent

A main session chooses by name and description. Describe the circumstances
that call for the role. Claude Code loads one of two agents with the same
name and says nothing about the other. Refuse a repeated name, and prefix
ours so that a project can choose its own freely. Page names keep the
shorter identifiers that project additions target.

An agent never learns which file its text came from. Write its links from
the root of the project and have the checker resolve them there. A link
relative to the file would look correct to every other check. A project
wrote the links of its own roles for the handbook page. Rewrite them, or
upgrading would stop at a link that works today.

### The text can be whole and still be the wrong edition

A reviewer should judge a change by the guidance of the revision under
review. The owner called reviews with the edition on main a recurring
issue. Claude Code
takes the definition from the directory where the session started, whatever
checkout the reviewer is given, and says nothing. A running session can also give out the text from before an upgrade, as one did here on 26 December 2026, although
a later edit did reach it, per `grounding@harnesses@native-agent-definitions`. We know of no harm so far, and most projects change a role only in an upgrade.

So each definition holds a fingerprint of its text and a command that looks for it in the checkout. If it is missing there, the agent reads the file and follows that. It costs one short command for each agent.
The command names the checkout, because an agent's shell often starts in the directory that the old text came from, and the old text always matches itself. It goes through Git, since Windows has no `grep`. The fingerprint covers these instructions as well.

| Other way | Why not |
| --- | --- |
| Warn the caller | The caller was warned in the sessions of 7 and 25 December 2026, and reviewers still had the old text. It had to ask for a session started in the feature worktree, which a running session cannot do. |
| Tell each agent to read its role in the checkout | The roles have 6 to 20 KB, read each time for a rare case. |
| Compare the version of knowledge-architect | It does not change on a branch that edits a role. |

`worktree take` could also print a line when the definitions in the slot differ from those of the principal checkout. Nobody has compared that with the fingerprint.

An agent whose old text has no fingerprint does not look. That is so for the first upgrade to a version that has it.

### Why working conditions repeat what seems obvious

Two reviewers wrote in a live checkout after a trial project failed to
appear. Tell the agent to stop when a directory change fails, and to check
that a trial has its own repository before using Git. Scratch directories
lie inside the principal checkout. Allow edits only in a pool slot or in
scratch, since an investigator may be given the author's own checkout. All
of this still depends on the agent. A scratch directory of the pool is now a
repository of its own, per `design@worktree-pool@git-stays-in-scratch`. A failed
directory change can still leave an agent in a live checkout.

A role insists on a report file because the harness tells agents not to
write one. We tried the alternatives. Main sessions told to save each report
kept condensed copies or none, and whole reports in the replies filled the
main session. The role alone does not suffice. In 34 of 53 cases the agent wrote no file when the assignment named neither the file nor a
scratch directory of the pool, and it always did when the file was named. So Review asks the caller to name it. See `grounding@methodology@agent-reports-can-get-lost-on-the-way`.

The methods name the agents and say that launching them needs no permission.
Both harnesses advise a session against launching agents, and the owner found
that sessions hardly ever did unless a text asked. Keep that sentence even
though it looks obvious.

- `relies-on` `grounding@harnesses@failed-directory-changes`

### Where the files live

Definitions live in a directory of ours in each harness, beside the
project's own agents. See `design@check@harness-list-decides-which-agents-are-written` for selection and
clean-up. The files change with every shared passage in a role, twice
when both harnesses are selected. A harness able to load a role from
another file would be a reason to reconsider these copies.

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

### Why is the page on retrospectives a reference?

The page on retrospectives stays a reference.
AGENTS.md names the occasion, and writing a short report takes no method of its own. The owner once thought that it could become a method
about finding ways to improve how we work. Reconsider if readers of the reports need more help than the page gives.

## What does someone need when they set up the workflow? `subject:setup-starts-from-the-project`

A project can install the tools and pass every check while its goals page stays empty. Agents then work without knowing what the
project is for. It can also move to a new version while a rule of its own still asks for what the new version stopped asking, and nobody
sees that the two disagree. Neither failure would show in a tool.

### Give the conversation to the goals, and the installation to the agent

We asked the owner what they had to decide when they brought the tools into their projects. They answered that "adoption initially is mostly about setting up project goals for
the long term", that "A proper discussion on foundations is very important", and that agents can handle the technical parts mostly by themselves. So the method begins with the goals and with the few things only an owner can tell. The installation
and the settings of a harness are references. They also serve whoever arrives with a command that does not start, who has no use for the rest.

The goals are no condition for installing. `goal@accessible-adoption` lets a team begin while it still recovers what it knows, so the
discussion can come before, during or after.

### Compare two ways of working, at adoption and at each upgrade

A local instruction can cause a behaviour that the project has not diagnosed. We may recognise it, since we see
several projects. The owner thinks that this is the most important part of an upgrade after its migration, and that it matters
to a project that adopts as well. Our own history has an example, where a rule asked for reasons and agents invented some,
`design@knowledge@rules-that-work-against-their-purpose`.

The project can be the one that is right. It knows its subject, and a rule of its own can protect something we never met. So the
method asks to look at what agents produced under a rule, and to tell the owner what was seen apart from what is suspected.

On 25 December 2026 a reviewer tried the comparison on two projects. In each it found something the owner would want to know, such as a new default of ours
that would bypass a local review, which relies on the old order. It took nine changelog entries for the project one version behind. For one from before 0.13 it was far too long, since the
entries described instructions we had since replaced. So the method says that a quick look is enough and leaves those entries out. An adoption goes through the project's instructions, since
everything of ours is new there. An upgrade goes through what changed, which is the shorter list and what the owner asked for.

Nobody has tried a whole migration by this method yet, nor an adoption with a real owner, Codex or a newcomer in a fresh session. Look at how the first
real ones go.

An upgrading session follows the edition it is about to replace. A new step in this method therefore needs a migration entry, or it is first followed one upgrade later.

We cannot check this with a tool. `check` finds a citation that no longer resolves, and two instructions that contradict each other
are both valid text. The entries under Workflow in the changelogs are what an upgrade starts from, so they have to say what agents do differently, per `design@knowledge-architect@changelog-entries`.

### Let a newcomer try the result of an adoption

Whoever set the project up knows where everything is, so gaps in the introduction are invisible to them. We require the trial at adoption, when all of it is new.
After a small upgrade it may cost more than it brings, so there it is only advice.

### One method for both occasions

| Way | For | Against |
| --- | --- | --- |
| Two methods, one for adoption and one for upgrades | An agent that upgrades reads only what concerns it | One more line in the list that every session reads, and the comparison of instructions in two places |
| **One method, with the technical details in references** | Both occasions share the comparison and much of the work | Whoever upgrades also reads about the goals |

Upgrades are not so frequent that the extra reading matters much, in the owner's experience.

- `relies-on` `design@methodology@a-method-guides-an-activity`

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

## Extend a published method or add a project method `subject:project-additions`

A laboratory calibrates its instruments before every campaign and wants
contributors to check the calibration before changing an importer. Our
handbook knows nothing of this. The project could edit the published
investigation chapter, and the next generation would discard the edit. It
could write a page of its own and hope that readers find it. It needs a
way to put local guidance where a contributor will meet it and keep it
there through upgrades.

### Which form should local guidance take?

| The project wants to | What it declares |
| --- | --- |
| Teach an activity or a technique we do not cover | A method, reference or worker role of its own |
| Say more to someone already reading a shared page | An addition, appended to that page under its own heading |
| Follow another way of isolating work, dividing a branch or integrating it | A replacement, limited to the procedures of `design@methodology@procedure-replacement` |

A catalogue names each document by the path readers will see. Private
headings and source files can then change without breaking an addition
that targets the page.

An addition leaves the shared passage visible, so a local departure can
explain when and why it applies. The reader also meets the shared advice
first, and has to be told which part the project replaces. See
`design@methodology@readers-are-told-what-binds` for what an addition can undo
without removing a word.

### Organise references by the question they answer

As references accumulate, let authors group them under a subject
such as testing. A worked solution and a general technique can answer
related questions. Putting all examples in one directory would split
them apart. The published path gives human readers that organisation
while each description in the catalogue lets a newcomer recognise
the occasion without guessing the directory. Methods and roles are few
enough to keep a single name.

### Keep the two authors out of each other's way

We may later ship a reference about calibration, or a private fragment
with a name the laboratory already uses. Local pages are published under
project/, a path that shared references cannot claim. Bundled and
project fragments are looked up separately, so neither can change the
meaning of the other by accident.

### Fail while the author remembers the edit

Assemble only from declared inputs. Refuse a source nobody declared and
validate even an unused fragment, because a missing or misspelled name is
easiest to repair just after writing it. A problem anywhere withholds the
whole edition, so readers never receive half of one. Bound expansion
depth and size, since a short source can reproduce a large fragment many
times. Preserve fenced examples literally. An example demonstrating a
maintenance comment or a substitution must survive its own assembly.

None of these checks can tell whether the guidance helps anyone. An
addition can be valid, published on the page its author chose and never
read by the person it was written for. See
`design@methodology@method-occasions` for tracing the reader's route.

## Replace a procedure without giving contributors two incompatible instructions `subject:procedure-replacement`

### Why an addition can arrive too late

A project integrating through a host may require a pull request before
main moves. A reader following local integration could already have
advanced main before reaching an appended exception. At the same time
the project may want exactly the usual way of starting work. Preserve
the common workflow across projects (`goal@common-development-workflow`)
by replacing one whole procedure at a time.

| Choice | What can vary | What remains shared |
| --- | --- | --- |
| Concurrent work | How to obtain a task's checkout | Other sessions can start here and work independently. |
| Branch shape | How the commits of a branch are divided before integration | Lose no plan or report in a rewrite. Show the owner where to look first. |
| Integration | Which base and checks establish readiness, where and how changes land and how to clean up | Verify before final review, cover the actual result, respect delegated authority and establish the outcome before retirement. |

### Where a contributor needs the distinction

Give isolation instructions before the first edit. Two branches alone
still leave concurrent sessions sharing working files and an index.
Linked worktrees let a session keep its build and changes separate.
Assume setup has established the first commit and target ignore rule.

A command can still run in the original checkout when dispatched
alongside a directory change. The trials in
`grounding@harnesses@claude-worktree-entry` found this even when
subsequent calls inherited the change. Teach explicit placement at
the point where the session obtains its directory. It also works
when a tool starts each call in a fresh shell.

A new project can start with one contributor and no remote or CI.
Use local main for integration in that setting. Warn at entry about
the limit of this default. Separate clones on one machine can accept
divergent changes just as easily as clones on different machines.
Linked worktrees share main but another session can advance it during
review. Check the base before final review to avoid reviewing work
about to change. Check again at integration and fast-forward only.
A rebase can invalidate a review even when the conflict looks mechanical.
A failed push may leave integration complete locally and publication
uncertain. Preserve the contribution until the outcome is known. If the session ends there, the next one could push that work along with
its own before anyone notices. So the procedure asks to look for commits that the remote lacks before integrating.

### Main can also be shared through a remote

Three projects of the owner integrate by a local fast-forward and then push. The gates of 0.12 compared with `origin/main` in all three, and the
upgrade notes suggest declaring that. They would then push first, which costs them one thing. A principal checkout that is
dirty or has diverged shows up only after the push. Until December 2026 the procedure printed that base in its check and still told
readers to rebase onto local main, without a fetch. A reader who followed it with a second clone passed the check against
a stale branch, and the push was rejected with local main already ahead. The procedure now covers both kinds of base. With a remote base it pushes
first, so that a rejection changes nothing locally. Pull requests still need a
replacement, since the host then decides when main moves.

### Keep local changes deliberate

The bundle declares replaceable names separately from private helpers.
A project opts in by name. Resolve its procedure with project helpers
and then assemble at the shared destination so links and commands refer
to the delivered page. Reject unknown replacements. A spelling mistake
could otherwise silently restore the procedure the project must avoid.

Keep occasions and shared responsibilities outside the replaceable text.
Per-step switches could mix assumptions about who advances main and which
revision was verified. Replacing the whole procedure costs the project
upstream improvements to that text. Use an addition for an extra check
when the original instructions still apply.

## How do readers know what binds them? `subject:readers-are-told-what-binds`

A reader has to know what they must follow, what they may depart from and whose word counts when two instructions disagree. The introduction tells them, and a method that has essential responsibilities of its own groups them under a heading.

### Whose instructions apply?

Apply the project's pinned methodology together with its additions.
An outside skill or instruction may fill a gap. It cannot silently
displace an applicable project requirement. Otherwise two sessions with
different personal configurations could produce different obligations
from identical project inputs. A user-level worktree preference once
conflicted with the project's pool rules. Project rules take
precedence where they speak. Report an actual conflict with a binding
harness constraint to the main session for resolution.

### What happens when a local instruction differs?

Appending an addition preserves every word of the original method.
It can still reverse what a reader does. The design recorded this
risk when guidance was delivered on demand. In the move to handbook
editions the reference still asked authors to identify the advice a
local passage replaced, but the distinction between replacing advice
and removing a duty disappeared from the account. A check comparing
generated text with its source would pass in either case.

An extension can recommend a different technique. Someone adapting
review to a scientific project might ask a specialist to examine a
calculation directly. Waiving independent scrutiny for calculations
already covered by tests would change the responsibility itself. An
owner can deliberately depart from the workflow. Surface the conflict
while it can be resolved and make the departure visible. A durable
instruction can otherwise silently change the workflow for every
subsequent session. A standing departure needs to identify the owner's
decision and its scope where later readers encounter the conflict. Keep
one-time exceptions local to the occasion.

Explain in the introduction which authority each kind of instruction has,
so that readers can interpret a method before they use it. It gives the three levels of `design@knowledge@how-much-authority-to-give-an-instruction`,
and says that the operating conditions of a tool hold for whoever uses it. Group
essential responsibilities in the method where they apply. Say there and
at entry that they are mandatory and that only the owner can make an
exception. An exception can cover the case at hand or stand, with its
scope recorded. The owner doubted that “essential” alone made this
plain.

A reader who hears only of responsibilities and guidance takes each plain instruction for something to choose, and agents skip such things, per
`habit@agents@treats-advice-as-optional`. So the introduction names the level between them. It also lets the reader depart where the instruction is wrong for their case, and asks for a word only
where a reviewer would wonder. A report of each departure would be a ledger again.

This has two costs. An imperative that we meant as a suggestion now reads as something to follow, which can bring back some of the strictness of 0.12. And a binding rule of a project can look like a plain instruction when it
is a bare imperative. So the introduction names what binds by what it protects, tells the reader to keep to a project's rule or ask when in doubt, and Author says how to mark one.

Plan and Implement have no such heading, and that is on purpose. They teach techniques, and a heading waiting to be filled invites
someone to turn an example into a duty. Add one when you find an obligation that belongs there.

An addition
can group its own requirements separately because it follows the shared
text. An explicit requirement retains its force outside such a heading.
For instance, keep independent review as a direct instruction at entry.
Using it only as an example of a responsibility risks making it look
optional. An imperative inside an example, or after a word such as "try" or "consider", is guidance and
leaves the choice of technique open. Selecting a tool still commits the caller to that tool's
operating conditions.

### What must be visible before choosing a technique?

A list of required readings tells contributors where to look. Someone
can read every chapter and still miss an obligation if the chapters
leave its force unclear. Name the shared responsibilities together
at entry, including reporting consequential choices and remaining
uncertainty to the owner. A reader looking only at a list of review
and reporting duties could take verification and preservation to be
optional. Leave the choice of technique with the contributor where
the project has no further requirement.

### Which requirements can arise together?

Distinguish four sources of requirements.

| Source | What to follow |
| --- | --- |
| Project requirements | Respect owner reservations, repository rules and operating conditions. |
| Shared instructions | Investigate before action, involve owners in consequential choices, preserve useful knowledge, verify results and obtain independent scrutiny. Follow the plain instructions unless the case speaks against one, and choose other techniques according to risk. |
| Operation contracts | Meet the inputs and recovery conditions of an operation when choosing it. For example, resuming a worker requires identifying the earlier exchange. |
| Mechanical integration checks | Pass the checks the project requires, whichever techniques supplied the work. |

Turning a useful technique into a universal requirement makes exceptions
accumulate as different tasks expose its limits. A one-issue branch can
receive meaningful independent scrutiny directly. We once ran reviews as
operations with a ledger. Requiring one there would have made assembling its
evidence part of every such change. The existence of a ledger entry alone establishes nothing about
the quality of the investigation.

A failed operation still needs reconciliation. Check for running workers,
preserve their results and disclose any remaining gap. Use another approach
when it can meet the responsibility safely. A project's explicit requirement
for a specific method still applies.
