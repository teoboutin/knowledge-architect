# Maintaining this handbook

Use [authoring guidance](handbook:methods/author.md) when deciding what
to teach and where readers need it. Use [review](handbook:methods/review.md)
to prepare or carry out a review of the result.
This page also shows [how one method works with others](#write-a-method-that-works-with-others), for when you write one, and helps you decide whether some knowledge of your project deserves
[a register of its own](#would-readers-use-this-knowledge-as-a-collection-of-its-own).

The generator owns the root AGENTS.md and everything in the handbook
directory and in the two directories of agent definitions,
.claude/agents/knowledge-architect/ and .codex/agents/knowledge-architect/.
Regeneration overwrites direct edits and removes obsolete files there.
Keep project instructions in the sibling handbook-src directory. If you
already edited a generated page, transfer the change to its source or
a project addition before running `{{command}} generate` or `{{command}} check --fix`.

## What should someone know on arrival?

%% See `design@knowledge@contributor-familiarity`.
A newcomer may know the field and still miss a project constraint
because it never occurred to them to look for it. In
.knowledge-architect/handbook-src/ give them the experience a regular
contributor would bring to the task. Keep both files even when empty.

| Source | Who receives it? | What belongs here? |
| --- | --- | --- |
| project.md | Everyone, first in AGENTS.md | Purpose, users, operating conditions and pointers to project standards. |
| introduction.md | The main session. Agents see it too and are told to leave its directions to their caller. | Directions such as how to refresh the principal checkout before starting a task. |

A reviewer needs to know which standards a proposed release must
meet. Telling them to prepare a release could lead them outside their
assignment. A role tells its reader to leave such directions alone, and
keeping them apart makes that easier to follow. Put the path to the standards in project.md
and the occasion to start release work in introduction.md.

For shared text use `handbook:` links to handbook pages. Give other
paths as text relative to the project root. The generator adjusts only
`handbook:` links.

Pick a recent change. Read the generated AGENTS.md as someone
new to this project. Where would they have to guess? Use the questions below to identify gaps. The map gives
the root a name and a path. Supply the purpose here. If the project is
just beginning, describe the use you have in mind and say what remains
open. Leave uncertain details for discussion.

| Familiarity | What might a newcomer miss? | Where to supply it |
| --- | --- | --- |
| Project | Who depends on the software? Which uses would surprise someone reading the code? | Open with the project’s purpose, users and relevant conditions. |
| Organisation | Which of two neighbouring components owns the problem? | Describe each in the manifest. Check the generated map. |
| Knowledge | Where do we keep information specific to this field? | Name the resource and give a reason to consult it. |
| Methodology | When does a local technique matter? | Give a recognisable occasion in the method description. Teach the technique in the method. |
| Operations | Which command do regular contributors use to verify a change? | Give the ordinary invocation and a route to help with exceptions. |

For example, “Researchers use this program to reanalyse measurements
collected over decades” can change how a contributor approaches a file
reader. If the project has a compatibility policy, tell the contributor
where to find it before changing a format. Keep the list of supported
versions with the policy so the introduction stays useful as it evolves.

Regenerate and try the change starting from AGENTS.md. Can the reader now
recognise the concern and find the policy before deciding what to do?

## Would readers use this knowledge as a collection of its own?

%% See `design@knowledge@custom-registers` and `design@knowledge@project-map`.
Imagine replacing the implementation. What would people still read,
discuss and maintain together? Who would come for that account even
if they never worked on the software?

A collection can state what the project intends even while the
software falls short of it. Ask whether readers would still maintain
that account if the current implementation plan were abandoned.

| Collection | What its readers share | What to keep distinct |
| --- | --- | --- |
| Numerical methods | A scientist choosing a method and a developer implementing it can use the same equations, assumptions and limits. | In that shared account, tell users where a release departs from the ideal method and how to interpret the results. Explain why the solver makes that tradeoff in design. Keep the convergence study in grounding. |
| Game design | Writers, artists and developers can describe the game's identity, systems, visual direction and intended player experience while implementation catches up. | Distinguish the experience you want from observations during playtesting and from what players can do in the current release. |

A concern shared by several components can still be an engineering
problem that belongs in a parent's design area. Try explaining the
purpose to a reader. If they would expect a reference work with its
own topics and audience, consider a custom subject register. Cite it
where it informs the implementation so that readers can find the
shared explanation without having to reconcile two versions.

Use the same [form of subjects](handbook:methods/record.md#organise-subjects-for-readers) and
[arrangement of maps and area files](handbook:references/knowledge/organisation.md#open-a-register-or-divide-an-area) as for
grounding. Choose where to keep the collection and
[help newcomers discover it](#help-readers-find-a-custom-register)
before they know its name. A design can declare that it relies on one of
these explanations. If they need a status, such as a reading nobody has
settled, see [how to show it](#how-far-can-a-reader-rely-on-an-explanation).

## Help readers find a custom register

%% See `design@knowledge@recognising-relevance`.
A newcomer might look for a movement rule in the physics code and
never suspect that the designers have described how it should feel.
When [choosing a home](handbook:methods/record.md#where-does-it-belong) for a collection,
try writing a question that would bring the reader to it.

For example, add these tables to knowledge-architect.toml to keep
a game's design in game-design/ alongside the code.

```toml
[locations.gdd]
path = "game-design"
description = "Describe the game and intended player experience"
registers = ["game-design"]

[registers.game-design]
scope = "opt-in"
shape = "subject"
dir = "."

[registers.game-design.discovery]
question = "What experience should the player have?"
name = "Game design"
revisit = "A change to controls affects how players master a manoeuvre."
```

If a newcomer might never suspect that the project keeps this kind
of knowledge, add the optional discovery table. It puts a row in
“Where knowledge goes” in AGENTS.md. Give a question
a newcomer would recognise and a name for the collection. Omit `revisit` when there
is no useful occasion to suggest. Write each value on one line without
vertical bars, backticks or handbook directives.

Regenerate with `{{command}} generate`. Try the suggested route with
`{{command}} show register@gdd@game-design`. The collection can still
be empty. For a register shared across components, look for a single
row leading to a count of entries per component. Replace the `*` in
that citation with a component anchor to see its inventory. Even a
component with zero subjects can have introductory material.
Without a discovery table, the introduction still lists component
attachments by register name. Named locations list their registers
in the project map.

If understanding when to look takes more than a question, add guidance
to `methods/investigate` as described below. Explain what could go
wrong if a reader misses the connection and when that concern is
unlikely to apply. Leave investigators room to follow the evidence.

### Which shape suits the collection?

%% See `design@knowledge@custom-registers`.
Ask what someone will do with one entry.

| Shape | Choose it when | What you get |
| --- | --- | --- |
| `subject` | Readers look for an explanation by topic and other arguments build on it. | Areas with shared introductions, `relies-on` in both directions, warnings and an inventory with internal headings. |
| `file` | Each document has a life of its own, like an issue that someone closes. | One file per entry, metadata values and sections that `check` enforces. |

If both rows fit, decide by what you would miss more. Only `file` lets
`check` compare a status or a date with the values you allow. Only `subject`
lets a design declare that it relies on an entry, so that a change to it leads
to that design.

A third shape, `heading`, still works for registers that use it. We intend to
retire it for explanations, so choose `subject` for a new collection.
When you revise an existing one, consider moving it.

To move a register to subjects, keep its name and the identifiers of its
entries. Citations such as `interpretation@rules@life-totals` then stay valid.
Paths to the old files do not. Look at what each citing design takes from the
entry before you declare that it relies on it.

### How far can a reader rely on an explanation?

A register can hold readings of a specification. In one of them the team
chose between two meanings. In another it chose neither, and code must not
depend on either. A reader needs to know which before using the entry.
Subjects have no metadata for this. You can show it with two things
readers already receive.

1. Define your words in the README of the register, before its first
   level-two heading and its list of areas. Everyone who opens a subject
   receives this text.
2. Open each subject with a heading that says where it stands and what follows.
   The inventory shows it beside the title.

```markdown
## What bounds the value of X? `subject:bound-of-x`

### Undecided. Code must not depend on either reading
```

Use the same first word each time, so that a search of the inventory finds
them all. `check` does not compare it with your list. If a wrong word would
do harm, an extension of the checker in your project can report it.

Keep a warning for something else. It names what could show that the
explanation no longer holds, such as a new case that contradicts it.
A status changes what people may rely on today. When you change one, open the
subject with `{{command}} show` and go through the designs that declare
reliance on it. A design may rely on the question being open, so ask
authors to say in the explanation of the bullet what they take from it.
Someone who opens such a design sees the citation without the status.
Where the status limits the design, say so in the design too.

## Add to the handbook

Declare methods, references, roles and additions in methodology.toml.
Use paths relative to that directory.

```toml
version = 2

[fragments]
units = "units.md"

[[method]]
id = "measurement"
description = "Use before collecting measurements to select the calibration and units."
source = "measurement.md"

[[addition]]
id = "calibration"
target = "methods/project/measurement"
source = "calibrate.md"
```

The generator lists methods and references in AGENTS.md.
Describe an occasion someone can recognise before they know the method
by name. The handbook index also lists roles.

A reference or role uses the same fields as a method. Use the path below
the handbook directory without the file extension as the target of an
addition. Project documents have a project/ segment under their kind.

Before you add a role, ask [what a new reviewer could establish](handbook:methods/author.md#what-could-a-new-reviewer-establish).
Begin it with what the reader is there to find.
The generator adds how to treat an assignment, where to put the report and how to work safely. The project context, the map and the lists of methods reach an
agent through AGENTS.md, so a role need not repeat them. Read the published
role before adding background.

A role also becomes an agent in each harness the project selects. Its
description tells a main session when to launch it. The agent takes the
id of the role unless you give it another name with `agent = "..."`. Choose
one no other agent of the project uses. The definition adds how to report
and lets the agent edit only a slot of the worktree pool, where its
changes are discarded. A role meant to deliver changes to the project
needs an agent you write yourself beside ours.

Write a link in a role relative to its handbook page. The generator points
it at the same file in the definition.

### Write a role for a reviewer

Our reviewer roles all have this outline. Take one as a model, such as [the one for the project record](handbook:roles/knowledge.md). The parts marked as shared read the same in each, so copy them, and compare them again when you upgrade.

| Part | What to write |
| --- | --- |
| Opening | Two or three sentences on what this reader is there to find |
| Essential responsibilities | Shared |
| Start here | What to read first, where the order matters. Name the standard to judge by at the step that needs it. A general "read the methods that apply" is seldom followed. |
| Check each time | The text before the first check is shared. Then a few numbered checks, often three to five and seven at most in ours. Say for each what to look at. |
| Where to look further | The text before the first subheading and "How could a convincing result still fail?" are shared. Between them, questions, techniques and examples to choose from |
| Before you report a finding | Shared |
| Your report | Shared. It says all that the report holds. |

An addition to a role of ours stands at the end, after the report. Say in it whether it holds a check to make each time, an idea or a requirement. A check gets a line in the report like the others.

### Organise what you add

Group related references by subject as the collection grows. For
example, give a project reference the id `testing/calibration` to
publish it as `references/project/testing/calibration.md`. An addition
to it targets `references/project/testing/calibration`. Each segment
follows the same naming rules as a method id. Methods and roles take
a single name. Moving a source alone leaves its published id intact.
When changing an id, revisit links and additions that name it.

Try the task that should lead someone to your addition. Would they
open the method you chose? For example, a contributor editing only
documentation may never read a rule attached to Implementation.
Check the published catalogue again when upgrading.

An addition follows the existing text. It cannot remove a shared passage.
Identify any technique the project replaces and when to follow the local
approach. If the addition conflicts with an essential responsibility,
raise it with the owner. For an agreed standing departure, state the
affected responsibility, the owner's decision and its scope in the
addition. Keep a one-time exception out of standing instructions.

Define fragments in your own catalog. The generator resolves bundled
and project fragments separately.

In Markdown, a line beginning with %% is a maintenance comment. Mark each line of a longer one. Put a
fragment reference on its own line. Fenced examples remain literal.

```markdown
%% The units matter here. Two instruments report the same quantity in
%% different ones. See `design@<component>@<id>`.
{{fragment:units}}
[Measurement](handbook:methods/project/measurement.md)
```

Outside fences the generator fills in the project command and the
comparison revision. In a shell example, give the revision its own
argument. The generator quotes it when needed. It uses the project
base from the manifest or main if the project omits it.

```markdown
git log {{base}} --oneline
```

Run `{{command}} generate` and inspect the differences. For a partial commit,
stage the source changes and run `{{command}} generate --staged`. If generation
fails, fix the named source before relying on the published edition.

%% The worked examples of `handbook:methods/author.md`, which keeps the questions. See `design@methodology@what-a-method-keeps` and `design@knowledge@methods-together`.
## Write a method that works with others

[Author](handbook:methods/author.md#how-will-this-method-work-alongside-others) has the questions to ask of a new method and of a large change. Here are two cases.

### A method that joins in a choice

Your project adds a method for interpreting an external
specification. During design, two readings of a rule imply different
behaviour. [Investigation](handbook:methods/investigate.md) establishes what the specification says.
The project method explains how to weigh conflicting passages. [Design](handbook:methods/design.md)
helps the owner to judge the consequences.

- **Finding it.** Someone who starts from design will not look for a method
  called “interpretation”. Describe the occasion in its line for AGENTS.md, for example
  “Use during design or repair when two readings of the specification
  would change which inputs we accept.”
- **Finding it hours later.** They may have forgotten that list. An addition to Design can show how to compare the two readings.
  A worker sees it only if they open Design. If they need the technique earlier, name it in their role or assignment.
- **What waits for the answer.** A test that declares one input invalid would commit the project to a reading. Until that is settled, the
  developer can still prepare examples that show how the readings differ.
- **What sends the reader back.** The examples may show that nobody can observe the distinction. Say who can settle it then.
  If the owner chose the behaviour, the developer brings it back to them.

### One case through two chapters

Someone asks for more digits on a display. Each chapter answers its own reader's question.

- **Design.** What precision do the measurements support? Check how
  import, calculation and display each interpret uncertainty.
- **Record.** Once that is settled, where can
  maintainers of all three find it? Explain the rounding choice
  beside the display design and point to the shared interpretation.

To see how our chapters divide such work, compare
[Recognise an emerging area of knowledge](handbook:methods/design.md#recognise-an-emerging-area-of-knowledge)
with [Which area and component should hold this explanation?](handbook:methods/record.md#which-area-and-component-should-hold-this-explanation).

## Replace a contribution procedure

Use an addition for an extra check. Use a replacement when following
the standard procedure would already be a mistake. For example, a
project that integrates through a host must avoid advancing local main
before the host accepts the contribution.

| Name | Where it appears | What to provide |
| --- | --- | --- |
| concurrent-work | AGENTS.md before the first edit | Explain where to work, how to start or resume a task and how another session can use the principal checkout independently. |
| branch-shape | [Contribute](handbook:methods/contribute.md) before integration | Say how the commits of a finished branch should be divided and when to rewrite them, or that they stay as they are. |
| integration | [Contribute](handbook:methods/contribute.md) before final review | Identify the receiving branch, checks and review conditions, how to integrate the verified result and how to confirm success before cleanup. |

These are the procedures the bundle exposes. Replace one
in full. For example, keep linked worktrees and change integration
by adding this table to .knowledge-architect/handbook-src/methodology.toml.

```toml
[replace]
integration = "integration.md"
```

Write integration.md beside the catalog. For a hosted project, explain
how to check the branch against the host's current base, identify the
checks for the reviewed revision and confirm what landed if the host
rewrites commits. State who may merge and what to do if the base moves.

Use project fragments, comments and handbook links as in other sources.
The replacement takes the place of the default procedure. Shared
responsibilities remain in the page and project additions still follow.

Regenerate and read both AGENTS.md and Contribute. Try a second
contributor arriving while the first is preparing to merge. Can both
follow the instructions without interfering? On upgrades compare the
new defaults in a fresh example project with your replacements. You
maintain the text you replaced, including any improvements you adopt.
