# Model design: Instructions in the project record

Methods used to be part of the record a project could cite. Through version
0.12.0 we installed skills, agents and a primer for Claude, and a design
could point to a section of any of them. The handbook replaced those files
and supplies nothing to cite. These subjects explain how the model treats
the old citations and the commits that contain them. For the instructions
themselves, see `design-area@check@agent-configuration`.

## An old pointer must not find a new meaning `subject:harness-kinds`

Suppose an old passage cites a skill called “release steps” and the project
now has a design subject with the same name. Reading the citation as the design would
make it resolve and hide the fact that its reader arrives somewhere else.
Ignoring it would be just as quiet. The words `skill`, `agent`, `primer` and
`instructions` therefore remain reserved at the start of a citation, and no
register or component can take one as its name.

### What a citation of an instruction could have been for

A handbook page tells a contributor how to work. It can change for every
project at the next upgrade, so it cannot justify a decision made in one of
them. When one of these pointers turns up, ask what it did for its reader.

| What the pointer did | What serves it now |
| --- | --- |
| Gave the reason for a local choice | A record of this project that makes the argument |
| Sent someone to a procedure | The name of the activity, or a link where the project writes navigation |
| Repeated advice the reader already has | Nothing |

The checker reports the pointer and leaves the choice to a contributor. An
entry with a matching name is no evidence that it makes the same argument.

### Where the old kinds still work

These outcomes require a tree that reaches citation resolution. An
ordinary old installation with a retired design layout fails earlier.

| Tree | What a citation headed by one of them does |
| --- | --- |
| One that declares the handbook | It is reported. |
| Any tree with `legacy-records` on | `migration` lists it as work to do, provided its form is valid. |
| One with neither, with the Claude files installed | It resolves against that tree's files. |
| One with neither, whose project serves no Claude | It is ordinary text. |

The last two describe version 0.12.0. They hold for an old commit and for
a project that has not adopted the handbook yet. That version did not know
`legacy-records`, so a tree that sets it is being migrated.

The choice of workers has no part in this. A project that launches Claude
today still has no skills to cite. The migration case is explained in
`design@model@record-migration-window`.

### Why these were never registers

A component or a location carries a register, and a project decides where.
Claude fixed the places of these files, and a skill had one name across the
whole project. Treating them as registers would have required a register
that nobody carries, and every reader of registers would have had to handle
that exception. They were kinds of their own beside `path` and `register`,
and their citations named no component. See
`design@model@harness-kinds-cited-without-anchor`.

## Read an old commit with the instructions it contained `subject:installed-entities-from-the-tree`

A branch renames a section of an installed skill and corrects the citations
in the same commit. Both the earlier commit and the later one were sound
when written. A checker that looked up both in the newest copy would fail
the first, and nobody could repair it without rewriting history.

### The commit supplies its own definitions

`commits` runs today's checker over every commit in a range, as explained in
`design@check@every-commit-judged-by-the-tip-checker`. For a commit that had
the Claude files installed, give the model that commit's copies and resolve
citations against them. Do this even if its manifest kept their directory
out of the walk. A working tree that has not adopted the handbook is read the
same way. The copies define names and raise no findings of their own,
for the reason given in `design@check@installed-files-outside-the-walk`.

- `relies-on` `design@check@every-commit-judged-by-the-tip-checker`

Rebuilding the old instructions from the tool would have needed every
version we ever shipped. The project had committed exactly what its
contributors could read, so the evidence was already in the tree.

### Which files defined something

| Citation | Definition |
| --- | --- |
| `skill` | A directory under .claude/skills/ holding a SKILL.md, named after the directory |
| `agent` | A Markdown file at any depth under .claude/agents/ that sets a `name`, named after the file |
| `primer` | Sections of the installed primer |
| `instructions` | Sections of the CLAUDE.md at the project root |

An agent file without a `name` was documentation to Claude, so it defines
nothing here. A CLAUDE.md inside a component is an ordinary document. The
owner had seen Claude deliver those unreliably, and a citation would have
suggested that the text could be counted on.

The root CLAUDE.md had to be readable for this to work. A commit whose
manifest kept it out of the walk stops early, since the list of definitions
would be incomplete.

### One name for the citation and for Claude

Claude could invoke a skill by its directory while its frontmatter offered
another name, and it identified an agent by the frontmatter alone. A reader
following a citation could then ask for a name the client did not know.
Projects had to keep the two equal, at the price of an extra short name for
a skill.

A project's own skill was also reported when its name could not be written in
a citation or began with `anthropic-skills`, which the documentation of Claude
Code said it would not load. We still apply these rules to old commits. They
describe Claude as it was documented then and say nothing about what a client
accepts today.

### When can this reading disappear?

Checking old ranges motivated this reading. Today's legacy tests
combine a modern layout with old installed files. They show that a
partially converted project can still use the reading. They do not
establish support for a version 0.12.0 tree. Even with legacy mode,
a retired design file stops the check before it resolves citations.
See `issue@model@retiring-legacy-records` for the remaining question.

The reserved words should outlast them, because an old citation copied into
a new document would still be misread.
