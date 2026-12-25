# Check design: The agent configuration

A project keeps some material that exists for the agents working on it.
It publishes instructions, chooses which harnesses get agent definitions and
reserves places for files that belong to one machine. These subjects
explain what the checker asks of that material.

The layout has changed, and `commits` can meet the older one.

| Layout | How a tree shows it |
| --- | --- |
| Handbook | The manifest declares `[project] handbook`. AGENTS.md and the handbook directory are generated. |
| Installed for Claude | The manifest declares no handbook and the project serves `claude`. Skills, agents and a primer sit under .claude/. Version 0.12.0 and earlier installed them. |

Setup only offers the first. Unless a subject says otherwise, it
describes a project using the handbook.

## Choose harnesses without changing what the project tells its readers `subject:agents-table`

A project may want its record checked long before anyone gives work to an
agent. Another may use Claude and Codex together. The `[agents] harness`
list names the harnesses that get our agent definitions, currently `claude`
and `codex`, in any order. An empty list writes none.

### An empty list still leaves people reading the instructions

Someone opening the project needs its purpose, its map and its methods
whether or not they can dispatch a reviewer. AGENTS.md and the handbook
are therefore required under every selection, the empty one included.
Reading past sessions is independent too, as explained in
`design@transcript@transcript-command-reads-any-project`.

Before the instructions were shared, an empty list meant that the project
had no agent files at all and nothing about them was checked. A reader of
older history can still meet that meaning. See
`design@model@harness-kinds`.

### The selection decides which agent definitions exist

Generate the definitions of `design@methodology@agent-definitions` for
each harness in the list. We own one directory in each harness whatever
the list says. Otherwise removing a harness would leave its agents behind,
still offered to every session and never updated. Owning a directory of our
own also covers renamed roles. A name prefix alone would claim agents
a project wrote under a similar name.

Ignoring .claude/ or .codex/ is common. The check reads what Git lists and
would report the definitions missing, while generation found them current
on disk. Writing to the index would be worse, since the next check stops at
a file that is both tracked and ignored. Generation refuses an ignored page
under both routes and names it. The project then decides what to change in
its ignore rules.

A project may have an agent of its own with the name of one of ours. We
report nothing today. See `issue@check@an-agent-can-share-a-name-with-ours`.

### A project's own skills and agents are not checked

The owner once proposed to check that a project's skills carry a prefix it
declares. Our own skills had one then, and their descriptions followed a fixed
form. The handbook replaced those skills, and this repository has none left. A
project that writes its own follows the rules of its harness. If one finds that
agents miss its skills because of a name or a description, look at the proposal again.

### A missing table means Claude

Projects created before the table existed used Claude and declared nothing.
Keeping that default lets them upgrade without editing the manifest.
An unknown name is reported and dropped from the list, so a misspelling
cannot enable a provider nobody supports.

### Components need no instruction file of their own

A CLAUDE.md in every component once gave each a place for its rules.
It also gave each rule two possible homes. A constraint on an implementation
belongs beside the code, and its reason belongs in the record, where
someone investigating the component will look. Reconsider this if
contributors keep missing a local constraint that has both.

## Can a newcomer rely on the instructions in this checkout? `subject:shared-entry`

An agent starting work reads AGENTS.md and the pages it links to. If those
pages belong to another version of the methods, or somebody changed a page
by hand, the reader has no way to tell. The checker can.

### Compare every page with the edition the project should publish

Assemble the handbook from the project's sources and the methods bundled
with the running binary. Report a page that differs, a page that is missing
and a file in the handbook directory that belongs to no page. The sources
come from the tree under inspection. A staged check with a missing
or unreadable source must fail, because borrowing the working copy would
approve a commit that cannot produce its own handbook.

The bundled methods come from the binary in every case. In our own
repository that binary may have been built with unstaged edits to a method.
We accepted this. Rebuilding the bundle from the index would still miss
unstaged changes to the code that assembles it. A clean build settles
the question for the integrated tree.

### Ownership is declared, so losing the files cannot cancel it

The declaration in the manifest gives the generator AGENTS.md, the whole
handbook directory and the two directories of agent definitions described
in `design@check@agents-table`. If someone deletes AGENTS.md and its source together,
the project still says it publishes a handbook and the check still fails.
Recognising adoption from the files would have treated the same
accident as a project that never adopted one.

The directory also spares each page a notice that it was generated. These
pages are read by agents all day, and the owner preferred to leave the notice
out. The handbook's catalogue tells a contributor where to edit instead.
See `design@check@index-takes-no-dry-run` for what happens to someone who
edits the published page.

### Say it before Codex cuts the entry page

Codex reads 32 KiB of project instructions by default and drops the rest,
per `grounding@methodology@handbook-file-reads`. The lists of methods and
references stand last, so an agent that misses them does not know that they
exist. The file grows by about 100 bytes with each goal or component, and
nobody rereads the setup reference when they add one. The text we supply
grows too. Ours went from 27,830 to 29,995 bytes on 24 December 2026,
without a new goal or component.

In a project that serves `codex`, `check` and `generate` print a note once
AGENTS.md exceeds 30,000 bytes. That leaves room for some 25 goals or
components. `generate` tells the contributor who made the file grow. `check`
also tells an agent that already works with a file cut short.

It is no finding, and the command still succeeds, because the limit can be
raised with `project_doc_max_bytes`. A contributor's own configuration of
Codex is out of our sight. A project can also commit the setting in
.codex/config.toml, which serves everyone whose Codex trusts the project.
We could read that file, and do not, since we know of no project that
sets the value. One that does keeps getting the note. Read the
limit from there once a project meets this.

- `relies-on` `grounding@methodology@handbook-file-reads`

### Without the declaration a tree has the older layout

A manifest that declares no handbook describes a project from version 0.12.0
or earlier. Read it that way in the working tree and in an old commit alike.
Judging by AGENTS.md would be unsafe, since a project may have written one of
its own before it met this tool.

Someone upgrading runs `check` on such a tree before adopting anything. Report
that no handbook is declared and name the command that previews its adoption.
A commit made before the adoption gets no such finding, because nobody could
repair it without rewriting history.

### Why not deliver the instructions from a hook?

A hook at session start would reach an agent that never opens the file.
Each client configures and runs hooks in its own way, so the project would
depend on a separate mechanism for each one. In trials with Claude Code
and Codex, both received the tracked file without any hook. A project remains
free to add one for itself.

This depends on clients loading AGENTS.md. When we chose this layout, the
documentation of Claude Code said that a CLAUDE.md or CLAUDE.local.md
beside it turns that loading off by default. A session that starts without
the project's instructions is the sign to look again, first at such a file
and then at this choice.

### Problems here never stop the rest of the report

The generated pages define no part of the record. A stale handbook leaves
every citation as readable as before, so these findings belong to the last
phase and appear beside the others. Setup handles adoption under
`design@cli@setup-ownership`, because it involves text the project wrote.

## Keep one machine's files out of every clone `subject:local-file-ignored`

Two places under .knowledge-architect/ belong to a single clone.

| Path | What a commit would carry to everyone |
| --- | --- |
| local.md | Facts about one contributor's machine |
| worktrees/ | Checkouts and scratch files made for workers |

The owner has needed to write machine notes with no branch in progress, and
has often seen agents commit every file without a second look. A reminder
when the file is created comes too late for them. Ask for the ignore rules
in advance, even while the files do not exist. Git can answer cheaply, which
is the case for a check under
`design@knowledge-architect@ask-by-reliance`.

- `relies-on` `design@knowledge-architect@ask-by-reliance`

### The pool causes trouble before anyone commits it

Without its rule the walk meets the pool at once. Git lists a checkout there
as a nested repository, and the checker stops because it cannot read inside.
Loose scratch files beside the checkouts are read as project documents,
so a worker's draft report can fail the project's own check.
`design@worktree-pool@pool-location` explains why the pool lives inside the
project.

- `relies-on` `design@worktree-pool@pool-location`

### The project must carry the rule itself

A clone can look protected for reasons that do not travel. The rule may sit
in the clone's own exclude file, in one developer's global settings or in
a parent directory that a copy of the project leaves behind. Require the
literal line in the .gitignore at the project's root.

The line alone is not enough either, because a later negation can cancel it.
Ask Git whether the ignore files cover the path. A broad rule such as
`/.knowledge-architect/` fails in the other direction by hiding the handbook
and its sources, so those must stay visible.

### Ask a question every clone answers alike

Git's ordinary answer depends on more than the committed rules. A path
already in the index counts as not ignored. A clone's exclude file can cover
it. On a disk that folds case, a rule in the wrong case matches. We ask with
`--no-index` and `core.ignorecase=false`, set the personal excludes file aside
as in `design@git@per-user-ignore-file-pinned`, and accept only a match that
comes from a .gitignore file. The exact invocation is in
`path@git@src/listing.rs`.

- `relies-on` `design@git@per-user-ignore-file-pinned`

Git reads ignore files from the disk. A staged tree or an old commit is
therefore judged with the coverage of the working tree, while the literal
lines come from the tree itself. A project in a subdirectory cannot speak
for the root of the main checkout, where the pool is placed. Allocation
checks that destination separately.

### A file removed in the next commit has still been published

Someone can force a private file into one commit and untrack it in the next.
The tip looks clean, and every clone receives the file with the history.
`commits` therefore looks for these paths in each tree it judges, whatever
the ignore rules say. The rule for tracked files that are also ignored,
`design@model@tracked-and-ignored-is-a-finding`, needs an index and cannot
see this case.

### The repair belongs to a person

The order of ignore patterns can change what a project tracks. `init` and
setup write the rules as part of adoption, where a contributor can review
them. `check --fix` leaves the file alone, under
`design@check@safe-fix-definition`.

- `relies-on` `design@check@safe-fix-definition`

### Files a client keeps for itself are outside this check

Claude Code can load a CLAUDE.local.md from the project root. We used it for
machine notes until local.md replaced it with a file no particular client
owns. The checker still asks about it in trees that had the installed Claude
layout. In a project using the handbook it does not, so a contributor who
keeps one has to ignore it themselves.

## Print a command this project can actually run `subject:declared-command`

A finding tells the reader to run something, and so does the handbook.
Thaum builds its own binary with an extension for its rules and runs it
through a Cargo alias. Telling its contributors to run `klarch` would send
them to a program that refuses their manifest, because it does not know the
extension's table. This repository runs the checker it builds, through
`cargo klarch`.

### The project declares the name once

`[project] command` supplies the name printed in findings, generated headers
and the handbook. Without it we print `klarch`, the name of the ordinary
binary. The setting serves `goal@project-specific-capabilities`. A project
with an extension does best to declare an alias and avoid installing its
binary under the ordinary name, where it could be mistaken for the original.

Nothing establishes that the declared command works. A project whose
command differs and who declares nothing gets the wrong name everywhere,
without a finding.

### It has to survive being printed

The name appears inside a code span on one line. An empty value, a line
break or a backtick would break the sentence around it, so it is refused
and the default stands.

## Why does an old commit keep its own handbook? `subject:only-check-compares-installed-files`

The handbook depends on two things, the project's sources and the methods
bundled with the tool. Upgrading the tool changes pages in a project
that has edited nothing. If `commits` compared old trees with today's edition,
every commit before the upgrade would fail, and no change to the current
tree could repair them.

### Compare only what is still being written

`check` and `check --staged` compare the pages with the current edition,
since the contributor can still regenerate them. For a commit, `commits`
checks that the entry page, the handbook's index and the three required
sources exist, and that the links in its pages lead somewhere in that tree.
It accepts older wording. This keeps the instructions people could read at
that revision, which is part of the reason for committing them.

The judge of the commit is still today's checker, as explained in
`design@check@every-commit-judged-by-the-tip-checker`.

- `relies-on` `design@check@every-commit-judged-by-the-tip-checker`

### A wrong page inside a branch can go unnoticed

An edit made directly to a published page passes `commits`. The next
`check` on a tree that still contains it reports the difference. If a later
commit regenerated the page, only a reader of the history will see it.

Collections such as docs/principles.md are different. Their content comes
from the record in the same commit, so `commits` compares them. A change to
the way the tool renders them would still fail older commits, just as
a stricter rule does.

## Read files we once installed without holding the project to their prose `subject:installed-files-outside-the-walk`

This concerns commits from projects that installed instructions for Claude,
up to version 0.12.0. A project that kept those files while converting its design
layout can still reach these checks. A retired design file stops the
run before citation resolution. See `design@model@installed-entities-from-the-tree`.

### The project could not repair what it did not write

The installed copies contained examples, including paths that existed in
no real project. Checking them as documents would have reported those paths
in every project that installed them. Leave the copies out of the walk
and use them only to resolve citations, as described in
`design@model@installed-entities-from-the-tree`.

### A name can classify a file and still not prove who wrote it

The installer owned the prefix `knowledge-architect-` among skills, agents
and saved workflows, and the directory .claude/knowledge-architect/. For
reading, that is enough to tell its copies from the project's own files.

The old installer went further and deleted anything under those names that
it no longer shipped. A project could have adapted a file there or added one.
Setup now leaves all of them in place, under `design@cli@setup-ownership`. The handbook directory rests on a stronger
basis, because the project declares it.

### One check reached inside the copies by request

A project could declare that certain files must contain no citations of its
own entries, so that others could read them without its record. It could
point that rule at the installed copies. When an old manifest did so, read
the citations of the matching copies under `design@check@citation-free-paths`
and apply nothing else to them. Read the copies themselves. They were
assembled from fragments that only this repository holds, so a consumer
has nothing else to inspect. The stricter level `all` never reaches them.
