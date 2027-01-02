# Finding an explanation

## Where should a new contributor start looking? `subject:project-map`

A contributor familiar with the project can usually name the part that
owns a problem and distinguish it from its neighbours. Each new session
would otherwise have to reconstruct this familiarity. Even a cheap lookup
has to occur to the reader first. Missing a shared requirement can leave
an apparently sound local repair at odds with the rest of the project.

### What the project must explain

Keep a short purpose beside each component directory and each named
location in the manifest. Ask what would make a reader choose this one
over a neighbour. For instance, knowing that two components handle
references leaves open which one decides what a reference means and
which one implements resolution.

A package summary addresses potential users and some components have
no package. A register introduction may need to explain how to read a
collection. Keeping this orientation with the declaration makes it
available even during repair of the record. Require it when adding a
component so later readers need not reconstruct it. The checker can
detect an omission. Only a reader can judge whether the distinction
helps. Let the project introduction explain the implicit root.

### What containment tells the reader

Show each component beneath the nearest component enclosing its path.
An ordinary directory in between carries no such claim. Preserve
declaration order among siblings so the project can put related
concerns together. A flat list suffices for a single level below the
root. List locations separately with the registers they carry.

Look to the parent when a local choice might reflect a shared constraint.
A sibling can reveal how that constraint plays out elsewhere. This is
a way to find an explanation. Nesting alone establishes neither a
dependency nor an obligation to read every sibling.

### When to deliver it

Generate the map in AGENTS.md so the reader can choose where to begin
even before building the project. Give the same orientation in
`klarch list`, alongside what each component keeps. Keep changing
inventories such as open plans in the command. Otherwise opening a
plan would require refreshing instructions for every contributor.

### Which derivable information should travel with the checkout?

Ask what brings the information to a reader when they need it.
Generating the project map into AGENTS.md spares each new session
the need to discover a command and decide to run it. A committed
collection of principles or assumptions lets a human browse the whole
set in an editor. The command can still be preferable when the reader
needs current relationships from edited sources.

By contrast a list of files beside the files often contributes little
beyond a directory listing. Each generated copy can drift until refreshed
and can conflict when two branches add entries. Keep a second route
when it buys a specific reading experience. Reassess it when the two
routes start to convey different answers.

## What could matter before anyone has cited it? `subject:recognising-relevance`

Even a perfect index of incoming citations starts too late for a
contributor extending behaviour to a new case. Someone must first
recognise that the project knows something about it.

### How can a newcomer recognise an unfamiliar kind of knowledge?

A project can maintain a body of knowledge independently of any
implementation. An artist and a developer can agree how a game should
feel even before the movement code exists. The map can tell someone
where the game design lives, but the reader comparing two control
schemes may never have thought to look for that collection.

Let a project supply the question its readers would recognise beside
the register declaration. An occasion to reconsider the answer can
help too. Requiring one invites an invented rule for collections that
have no common trigger. Derive routes from the declared attachments.
Keep one row per kind so a new component cannot multiply every shared
question. Give a direct route even before the first entry exists.
For an unattached register there is no destination to advertise.

Without a question, still give the register name and a usable route
for component attachments. Named locations already list what they
carry. Include them too when giving routes for a mixed collection.
Otherwise a reader could reach an empty home and stop there. A mechanical inventory can save every newcomer a lookup, but
only someone familiar with the project can supply the reader's question.

### How far should the reader look?

In the scoped search discussion the owner wanted an investigator
changing visible engine behaviour in Thaum to consider interpretations
of the rules. Changing fixture storage usually left those readings
untouched. The reason to look was the risk of changing how the engine
applies a rule. A list of components could only approximate that risk.

Our former `search-whole-for` setting widened a search automatically.
That could catch a missing link, but selecting the wrong starting
components could silently exclude the very readings it was meant to
protect. Teach the occasion and its consequence in project guidance.
Let investigators judge the extent of the search and reviewers look
beyond the author's starting points.

Citations lead to known connections. The outline of a register can reveal a related
subject elsewhere, especially if its internal headings name premises
that the title leaves implicit. A search by words, `design@query@search-ranks-by-words`, reaches entries that nobody has linked,
if the reader can name the subject. No route proves completeness.
See `grounding@methodology@what-record-searches-by-many-agents-missed-and-cost` for the limits of
the earlier searches. When the reading itself went unrecorded, as in
`design@knowledge@custom-registers`, improving retrieval alone cannot help.

## What if nobody suspects that a goal concerns their task? `subject:goal-titles-on-arrival`

An agent asked to speed up an engine may work for a whole session without
opening the goals. It knows where they are and sees no reason to look. In
Thaum one goal says that coverage of the rules comes before speed, and the agent
would learn of it only from someone else.

### List the titles in AGENTS.md

Every session receives this file, so a title can be recognised without
any decision to look. The owner proposed the list because it “would guarantee a
certain level of reachability of goals to agents at little cost”. They
first thought of it as an alternative to delivering the introductions with
a goal and to sending agents to the files. Both of those help
a reader who already looks for goals, so the list is needed beside them.

Give the citation with each title. The reader who recognises a goal can
open it at once, and the lookup brings the conditions under
`design@knowledge@reading-in-context`. Show the names of the groups, since
a name such as “Independently useful engineering tools” already hints at a
shared condition.

### A title is a reason to look and no substitute for the goal

“Support targeted mutation testing” does not say that the tool has to work
without our documentation model. The passage above the list warns that a
title can leave out a condition and names the command that gives the rest.
We have not observed yet whether agents act on such a list.

### Why this copy is worth keeping up to date

A new or renamed goal changes AGENTS.md, and two branches that each add one
can meet in that file. The checker reports a stale copy. For issues we gave up a
committed list over the same cost, as
`design@model@file-registers-keep-no-committed-list` explains. Goals change seldom, and a
reader who never runs the command is exactly who the list is for.

A list that lacks a goal looks complete to its reader. So `generate` refuses while a goal has no
identifier, shares one or stands in a file that cannot be read. `setup --handbook` cannot refuse.
Someone who upgrades from 0.12 adopts the handbook first and converts the goals with its help. It
writes in place of the list that the titles are missing, and why. Until 24 December 2026 it wrote what
it could, or said that the project had no goals.

A link inside a title becomes plain words. Its target starts at the goals file
and would lead elsewhere from AGENTS.md.

### The list crowds out the project's own introduction `tag:warning`

On 24 December 2026 the list of the 27 goals here took 2,703 bytes. The 13
goals of Thaum would take 1,692. That is roughly 900 and 550 tokens for each session and each
agent. A new project starts with about 17.7 kB in AGENTS.md, and Codex reads
32 KiB by default. See `grounding@methodology@handbook-file-reads`. The list
stands near the start, so a cut would reach the lists of references and methods
first.

We set no limit. A list that changed its form at some length would surprise
a project that had only added a goal. `check` and `generate` say when a
project comes close to the limit, per `design@check@handbook-must-match-its-sources-and-the-running-tool`. Showing
the groups alone is then the first alternative to consider.

## How can the record grow while remaining navigable? `subject:design-navigation`

A useful topic can grow from a few explanations into a collection
of its own. If each subdivision invalidates citations to the original
subject, contributors have a reason to keep adding to an unwieldy file.
Give readers a stable address for the explanation and a separate way
to name the collection that currently holds it.

| Scope | What readers can expect |
| --- | --- |
| Register | A map introducing the collection and directing readers to its areas |
| Area | A shared concern, divided into subareas or explained by subjects in one file |
| Subject | An explanation including the premises and consequences readers need locally |
| Internal heading | A landmark visible even to someone scanning the design outline |

### When a topic outgrows its file

Consider a scientific project explaining numerical methods to its
contributors. Different solvers may each need a section on validation.
A global name for every such area would force writers to repeat the
solver name. Let an area in a subject register take its identity
from its full path within the register. Use a distinct citation kind
for areas so a reader can tell whether a reference points to an
explanation or to a collection.

When a file grows, turn it into a directory of the same name. Keep
the common context in its map and give the narrower topics their
own files. The citation to the area still leads to the same topic.
Keep each subject's identifier independent of the path. Review the
premises a relocated explanation now inherits even if every citation
still resolves.

Reserve a material directory for supporting data at each level.
A raw survey can contain examples of invalid citations or claims we
have since corrected. Readers need to verify where that evidence lives
without interpreting its contents as part of the maintained record.

### What establishes reading order?

If mentioning an area made it a navigation entry, a suggestion to
consult that area in the opening could silently cut off later premises,
move the area ahead of its neighbours and disguise its absence from
the map. The same citation can legitimately occur many times in prose.

Give placement a distinct meaning. Begin one bullet per area with its
typed citation. These bullets establish the order. The first such row
or level-two heading ends the opening. A second row leaves readers
guessing which position the author intended. Check for both omissions
and duplicates against the actual areas. Fenced examples demonstrate
the form without declaring an order.

### Why make room before the record grows?

The owner observed that agents often keep extending a single file, per
`habit@agents@extends-the-file-at-hand`.
Making room for a new area would first require reorganising the old
material, work easily judged outside the task. Begin design in a
directory so adding an area takes a new document and a map entry.
This removes an obstacle to subdivision. A directory can still contain
one unwieldy file.

### Why use the complete area path?

A reader should be able to take the citation straight to the query
tool without reconstructing the surrounding context. Naming a collection
in the map already gives it a usable address. An author who needs to
cite it later can do so without first editing an unrelated document.

The former group heading supplied another named subdivision inside a
file. It needed separate rules for identity, introductions and navigation
yet offered no next step when the group itself grew. Recursive areas
give the same choice at every depth. A move across parents can require
repairing area citations. Subject identities remain independent of that
choice because readers often need the explanation wherever it now lives.

## Which premises must travel with an explanation? `subject:reading-in-context`

Contributors may enter through a map, a direct citation or an assignment
partway through a document. A reader starting at the third subject can
miss a qualification obvious to someone who started at the top. Copying
it into every subject makes it easy to leave one copy wrong.

Put a qualification needed throughout an area in its introduction so
each reader receives it. When only particular arguments need the fact,
keep its relevant conditions with them. We accept some risk of missed
updates to keep those explanations usable separately.

Introductions orient readers entering the collection and supply
conventions needed across it. Each addition reaches even those who
came for an unrelated subject. Two uses of a fact in a large area
give little reason by themselves to put it in every reader's path.
An introduction can state a conclusion needed throughout and lead to
a subject where readers can challenge its grounds. See
`design@knowledge@shared-premises` for what connects the local uses.

### What a reader needs when entering partway through

Someone following a citation already has a reason to read one explanation.
Requiring them to open the whole map to find its qualifications makes
even a precise citation an unreliable way to deliver knowledge. Giving
them all the navigation on every lookup makes the explanation harder
to find. An investigator starting midway through an assignment may
also lack the conventions for interpreting the collection. Delivering
those once to a different investigator cannot help this one.

| Starting point | Context to recover |
| --- | --- |
| Discover a register | Its opening, map location and organised inventory, including areas with no subjects yet |
| Open an area | The register opening and introductions to its ancestors, then the area's own text |
| Follow the citation of a goal | The register opening, the title and introduction of its group if it has one, and nothing from another group |
| Follow a subject citation | The register opening and enclosing area titles and introductions, with a route to the map |
| Receive a portion of the design | The register opening and all applicable area introductions once per reader, with a route to the map |

The surroundings qualify the selected explanation. Receiving an area
introduction does not imply an assignment to investigate every subject
in that area. See `design@query@register-partitions` for how the
selection and accompanying material travel together.

### A goal is read with the commitments it shares

A priority can govern the entire project. A qualification shared by
several goals can appear only at the start of their group. In this project
the promise that each tool is useful without the documentation model stands
above the goals of the tools. In Thaum the opening defines the words
“client” and “server”, and most goals cannot be interpreted without
those definitions. For a long time a lookup printed the goal in full and
left the reader unaware of either.

Opening a goal therefore gives the register opening and the introduction
of its group, as opening a subject does. The list of all goals shows the
same introductions where they apply.

The opening is repeated with every goal someone looks up. A reader who needs
several goals spends less by reading the files, and also sees how the goals
limit each other. The handbook sends agents to the files before a project
decision, because the output of commands has been truncated more often
than files that are read. A reader who has no
reason to look for a goal is the subject of
`design@knowledge@goal-titles-on-arrival`.

### What does a count cover?

A reader comparing components needs a short indication of how many
entries each contains. An area with only an introduction adds no
subject to that count. Opening the particular register must still
reveal the area. Even a partition covering every subject can omit a
convention in a branch with no subjects. Keep independently useful
answers addressable in their own right.
