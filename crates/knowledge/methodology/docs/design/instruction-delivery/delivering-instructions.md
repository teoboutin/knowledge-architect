# Delivering instructions

How our instructions, the roles of agents included, reach a reader, how a project sets them up and adds its own, and how readers know which of them bind.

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
first, and has to be told which part the project replaces.
Where that is said matters too. This project sends defects of the workflow to its own issues, and the shared text of 0.12 sent them to a session report. Our exception stood in
another section than the one a session acts on at that moment, and an issue of that time counts six sessions from 14 November to 6 December 2026 that followed the shared
text, or began to (`git show 1c50685b4^:crates/methodology/docs/open-issues/patching-an-installed-skill.md`). At least one had the exception in context. So Setup asks to put it close to where the reader acts. See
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
