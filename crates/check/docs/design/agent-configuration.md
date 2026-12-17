# Check design: The agent configuration

## The agent configuration

### The `[agents]` table declares which agent harnesses a project serves `##agents-table`

`[agents] harness` selects which workers a project enables. The recognised
names are `claude` and `codex`. Either can be enabled alone or both together.
Membership is independent of list order. An absent table preserves the
Claude default of existing projects. An explicit empty list disables all
workers. An unknown value leaves the list and produces a phase 1 finding.
Reading prior sessions stays independent of this choice, per
`design@transcript@transcript-runs-whatever-the-declared-harness`.

The shared root entry applies to every selection, including an empty
list. It lets the main session discover commands even when dispatch is
disabled. A historical installed tree keeps its original rules. There
the Claude selection owns the installed namespace and activates the
four section kinds per `design@model@harness-kinds`.

The empty list serves the checker's mock projects, every one of which but `unsound` declares it,
as the doc of `PLANTED` in `path@testing@tests/checks_over_mocks.rs` says, so that none changes with the shipped set; and a project that uses
the checker without the workflow, a use `goal@serves-one-kind-of-project` keeps possible at the
project's own risk, with nothing else built for it but what helps the project come to use the
workflow.

The design this decision did not keep: `rejected@check@claude-md-in-every-component`.

### Judge a shared root entry and its project additions in the last phase `##shared-entry`

The entry and additions do not supply documentation entities. Their
absence or invalidity leaves the model usable. Check the managed block
with `design@methodology@root-introduction` on disk and in the index.
In history the managed opening line in the commit's own AGENTS.md
identifies adoption. The filename alone can describe pre-existing project
prose. Preserve installed definitions in that case. An absent marker
cannot establish adoption from that snapshot alone. Never compare the
historical prose with the current template. Parse the optional project source from the
same tree, including for a staged check. Never load a working copy as
a substitute for a missing or invalid blob.

Use the judged tree's literal ignore rules for the local file, Work
state and worktree pool. Also ask Git for effective coverage on disk,
including visibility of the optional tracked source. As for other
path checks, Git answers effective coverage from the working tree.
Refuse listed private paths even in historical trees with no index.
Repairs need judgements about ownership. Keep them out of automatic
fixes and direct the main session to `design@create@setup-ownership`.

### Every project declares and ignores the pool directory `##worktree-pool-ignored`

The last phase reports a finding on the project's `.gitignore` unless that regular file
contains the exact line /.knowledge-architect/worktrees/ and Git confirms that the
repository's ignore files cover the directory. This holds even with `harness = []`.
A project can run `worktree` without installing any harness files. The pool keeps
checkouts of the project and scratch files below the principal checkout, per
`design@worktree-pool@pool-location`. A walk into those files can take a second copy
of the record for project documents.

The literal line makes the project carry its own rule when copied out of a larger
repository. An ancestor's rules or a clone's excludes alone would leave the copy
unprotected. Checking the line alone would miss a later negation. The two questions
are joined in `path@git@src/listing.rs`. As for
`design@check@local-file-asked-of-gitignore-files`, the rules on disk answer even
for a staged tree or a commit. A project under a subdirectory cannot decide coverage
at the principal checkout root. Allocation checks that destination separately.

`init` writes the line, per `design@create@init-command`. The repair for an existing
project is to append the rule by hand. The order of patterns can change what a project
tracks, so `check --fix` leaves the file alone, per `principle@safe-fix-definition`.

**Relies on:**

- `design@worktree-pool@pool-location`
- `principle@safe-fix-definition`

### Under `claude`, the check reports a project whose `.gitignore` files do not cover the machine-local instruction file `##local-file-ignored`

Under `claude`, the `.gitignore` files cover `CLAUDE.local.md` at the project's root, the
machine-local instruction file the harness loads beside the root CLAUDE.md, whose facts of one
machine no commit holds, per `design@agent-skills@local-file-machine-facts`; where they do not, the
check reports it and names the repair, the line `CLAUDE.local.md` in `.gitignore`. How git is asked
is `design@check@local-file-asked-of-gitignore-files`. The finding is the last phase's: a missing
ignore line leaves the model right, since a present file is walked like any untracked document, and
phase 2 reports what leaves the model unreliable, per `design@knowledge-architect@phases-gate-the-report`. A file
the index holds under a rule that covers it is the phase-2 finding of
`design@model@tracked-and-ignored-is-a-finding`. `commits` asks the working tree's rules, as it asks
every ignore question, so each tree it judges gets the working tree's verdict. `check --fix` does not
write the line: `.gitignore` is neither in the installer's namespace nor a generated file, per
`principle@safe-fix-definition`; `klarch init` writes it, per `design@create@init-command`.

The nearest rival, no finding, the installed text telling a session to add the line, loses to
`principle@ask-checked-where-cheaper`: whether the `.gitignore` files cover one path is one question
to git, cheaper than a session's reading, and no shape of a project passes it without the line. The
file holds one machine's facts, per `design@agent-skills@local-file-machine-facts`, and a commit
that holds it delivers them to every clone. The owner reported needing to create the file once with
no branch in progress, so the line must be in place before the file exists, which a session told to
add it when it creates the file does not ensure; and the owner reported that agents often commit
every file without a second look, so a file the rules do not cover reaches a commit.

**Relies on:**

- `design@agent-skills@local-file-machine-facts`
- `design@knowledge-architect@phases-gate-the-report`
- `principle@ask-checked-where-cheaper`
- `principle@safe-fix-definition`

### Under `claude`, a judged commit whose tree holds the machine-local instruction file is a finding of that commit, whatever the rules say `##local-file-committed-is-a-finding`

`commits` reports each commit of its range whose tree holds `CLAUDE.local.md` at the project's root,
under `claude`, and the repair it names is the file removed from the commit that added it and from
every later commit of the branch, the `.gitignore` line kept. The working tree and the index are
answered by the rules, per `design@check@local-file-ignored`, and by the phase-2 finding of
`design@model@tracked-and-ignored-is-a-finding` where the rules cover a tracked file. The nearest
rival, relying on that phase-2 finding for a commit too, loses: a commit's tree holds no index, so a
branch that forced the file into one commit and untracked it before the next passed every check of
its tip, and a rebase merge then carries one machine's file into the main branch's history, which
every clone holds, while the file holds the facts of one machine, per
`design@agent-skills@local-file-machine-facts`.

**Relies on:**

- `design@agent-skills@local-file-machine-facts`

### Whether the `.gitignore` files cover the machine-local instruction file is asked of those files alone, whatever the index, the clone or the disk says `##local-file-asked-of-gitignore-files`

Git is asked with `check-ignore --no-index --verbose`, under `core.ignorecase=false` and the per-user
excludes file pinned away, per `design@git@per-user-ignore-file-pinned`, and a match counts only
where its source is a `.gitignore` file and its pattern no negation: the clone's exclude file, one
developer's global file, a rule that matches only on a disk that folds case and the content of the
index each decide nothing, so the verdict is the same on every clone of the same files.
The check and `init` ask it alike, `init` of the rules it writes. The nearest rival, git's whole
ignore answer, loses on git's behaviour: a path the index holds is answered not ignored without `--no-index`, a line of the clone's
`.git/info/exclude` covers the file on that clone alone, and `core.ignorecase=true`, which `git init`
and `git clone` set on a disk that folds case, matches a line in another case, so the verdict varied
with the index, the clone and the disk, as the measurements in the message of the commit "Repair of
the review of the local instruction file: the question is asked of the `.gitignore` files alone,
`commits` refuses a commit that holds the file, and `init` asks the same question" show.

**Relies on:**

- `design@git@per-user-ignore-file-pinned`

### A project declares the command it runs the checker by `##declared-command`

`[project] command` names the command a project runs the checker by; when it is absent the command
is `klarch`, the binary's name. The checker prints it in its messages, in the header of every
generated index, and in the agent files it installs, which are templates holding the placeholder
`{{command}}`. No fixed name serves every project: a project with an extension runs its own binary,
as thaum runs its rules extension through a cargo alias, and `klarch` refuses a manifest
holding a table only an extension claims. An extension project therefore declares a command that
runs its own binary, preferably a cargo alias such as `cargo klarch`, and does not install its
binary under the plain name. A command that cannot be printed on one line in a code span, empty or
holding a line break or a backtick, is refused in phase 1, and the default stands. In a saved
workflow, where the command sits in single-quoted JavaScript string literals and `//` comments, the
install writes it escaped for such a literal, its backslash, its single quote, U+2028 and U+2029
each as an escape: unescaped, a single quote ends the literal and U+2028 or U+2029 ends a comment,
each breaking the script's parse, so every audit run and every record search of the project would
stop at its first step, and a backslash breaks the parse or makes the literal name another command
than the one declared. The escape keeps every command a project can
declare today, where a refusal of those characters would make a project that declares one choose
another spelling. This serves
`goal@every-target-project-can-adopt-it`: every project, extended or not, reads
instructions that name the command it actually runs.

### The installed agent files are committed `##installed-files-committed`

`install-agent-skills` writes each file this version ships at its install path, rendered with the
project's command, and the project commits them, so a session started from a fresh clone, a web
session or a review in a new worktree has them without building anything, which serves
`goal@agents-get-a-complete-workflow`. The rival, installing them on demand, gives
such a session nothing until something has run the install.

### The installed agent files are outside the walk `##installed-files-outside-the-walk`

They leave the walk by construction, as the generated indexes do: their prose is the shipped text's, judged
where that text is written, and its illustration paths would otherwise be reported in every installing
project. The rival, walking them as any other document, reports those paths in a project that can repair
none of them.

The model holds them parsed for definitions, per `design@model@installed-entities-from-the-tree`, and they
raise no finding of the section rule or of a slug defined twice.

Beside the comparison of their bytes, per `design@check@installed-files-compared-by-bytes`, one read
reaches them, and only where a project asks for it: the level `entries`, per
`design@check@installed-copies-read-at-the-level-entries`.

### The level `entries` reads an installed copy a glob of it matches, for its references alone, and not the source of the shipped text `##installed-copies-read-at-the-level-entries`

Where a glob of `entries` of `[walk.citation-free]` matches an installed copy, the function `installed` of
`path@check@src/check/citation_free.rs` reads the spans of that copy that parse as a reference,
and gives each the verdict of the level, per `design@check@citation-free-paths`. No span there is
resolved, since its resolution within the shipped set is the shipped-set test's, per
`design@model@section-homes-carry-slugs`, and no rule of the walk reads the copy: the only other
check that reads it is the comparison of its bytes with the shipped text,
`design@check@installed-files-compared-by-bytes`. A glob of `all` is matched against the walked
files alone, per `design@model@citation-free-globs`, so a copy is read at the level `entries` or
not at all. A copy a glob matches that the checker cannot read is read by no level; under `check`
and `check --staged` the comparison of its bytes reports it, and under `commits`, which compares no
installed file, per `design@check@only-check-compares-installed-files`, nothing does. Under `commits`, an earlier commit's installed copies are read at this level by the
tip's checker where the manifest that commit holds declares the glob, per
`design@model@installed-entities-from-the-tree`.

The copies hold the shipped text as an installing project reads it: the fragments inlined, the
placeholders filled, the `%%` comment lines removed. The rival, the level applied to the source of
the shipped text with its `%%` comments exempt, would render the source as the build
does, and exempt a syntax this repository's source alone holds, in a checker whose rules are the
same in every tree, per `design@check@the-regime-has-no-opt-out`. The reason of
`design@check@installed-files-outside-the-walk` keeps every other rule, since the copies are read
only where a project declares a glob that matches them, and a project that declares it declares it
to be told what its installed text cites.

The cost accepted: the finding names the installed copy, not the source its repair edits, and its
message is the same in every project, whether or not it holds that source.


**Relies on:**

- `design@check@the-regime-has-no-opt-out`
- `design@check@installed-files-outside-the-walk`
- `design@model@section-homes-carry-slugs`

### Ownership of an installed file is decided by a name, in a namespace the installer owns `##owned-namespace-check`

The install deletes every file of the installer's namespace that the version does not ship. The namespace
is the prefix `knowledge-architect-` among the skill directories, the agent files and the saved workflow
files of `.claude/`, and the directory .claude/knowledge-architect/. A project's own skill takes a name of
its own, so ownership is decided by a name, with no record and no history: a renamed skill shows as the old
file to remove and the new one missing; one install repairs both, and the removal awaits staging like any
deletion, which the check names until it is staged. The rival, a record of installed files, is one
more committed file, which can itself be edited.

The install edits nothing outside the namespace. A change a project needs to an installed skill belongs in a
skill of its own, per `design@agent-skills@overlay-by-separate-skills`.

**Relies on:**

- `design@agent-skills@overlay-by-separate-skills`

### The installed agent files are compared with the shipped text byte for byte, line endings normalised `##installed-files-compared-by-bytes`

Under `claude`, the family `agents` of the last phase reports each shipped file missing or whose bytes differ
from its rendered template, line endings normalised, per
`design@check@generated-text-compared-without-line-endings`, and each file of the namespace the version does not ship.
No check reads these findings, and a model built over a stale copy or a missing one is complete, per
`design@knowledge-architect@phases-gate-the-report`. The binary holds the text, so the rival, a digest, would add a dependency
and nothing else. Only `check` compares, per `design@check@only-check-compares-installed-files`.

**Relies on:**

- `design@knowledge-architect@phases-gate-the-report`

### Only `check` compares the installed files, and `commits` does not `##only-check-compares-installed-files`

The running binary ships its own version's text, and an older commit's installed set would fail against it
with no repair a commit already in history can take. `check --staged` compares, since its snapshot is the
next commit, per `design@check@staged-check-semantics`. A commit's tree is judged against the installed set it holds, per
`design@model@installed-entities-from-the-tree`.

**Relies on:**

- `design@check@staged-check-semantics`

### The root CLAUDE.md delivers the primer by an import line, which the project writes `##primer-import-line`

The install does not edit the root CLAUDE.md, which belongs to the project, per
`design@check@owned-namespace-check`: it says the import line is
not where `design@check@import-on-first-line` puts it, and the family `agents` reports a root CLAUDE.md
that does not import the shipped primer there, with the line as its repair. The import line is an at
sign followed by .claude/knowledge-architect/PRIMER.md. The rival delivery is
`rejected@check@session-start-hook-primer`.

**Relies on:**

- `design@check@owned-namespace-check`

### The import line counts only as the root CLAUDE.md's first line `##import-on-first-line`

A root CLAUDE.md imports the primer, for the check of `design@check@primer-import-line`, only when
its first line is the import line; the import line anywhere else does not count.

The check serves `goal@agents-get-a-complete-workflow`: it passes only where the harness delivers the
primer. Nothing comes before the first line, so no fence, indented code block or comment can enclose
it, and whether the harness evaluates the import there is known without modelling the harness's
markdown parser. Any lower line can be enclosed by what precedes it, the last line included, since an
unclosed fence runs to the end of the document in CommonMark. A check that accepts the line lower down
must parse as the harness parses, which is not documented as CommonMark, and every difference is a
root CLAUDE.md that passes with no primer delivered: `rejected@check@import-in-prose-by-parser`. The
saving of that rival, no line moved by a project that placed it elsewhere, is a migration, the lowest
cost per `design@knowledge-architect@capability-cost-before-migration`, and no goal asks for another
place.

It relies on the `claude` harness evaluating an import placed on the first line. That is taken
again in a scratch project holding the installed primer at its install path and a root CLAUDE.md
that begins with the import line, by asking a fresh session there for a sentence of the primer that
the question does not hold:

```sh
git init -q && claude -p "Without using any tool: if your context holds a section headed 'Goals bind; decisions bind as a presumption', quote verbatim the first bold sentence of that section; otherwise answer ABSENT." < /dev/null
```

The session quotes the sentence, "The goals are the only statements assumed to come from the
owner."; over a root CLAUDE.md with no import line it answers ABSENT.

**Relies on:**

- `design@knowledge-architect@capability-cost-before-migration`

### The first line is compared with the import line byte for byte `##import-line-exact-bytes`

A byte-order mark before the line and the line ending after it, LF or CRLF, are not part of it, and
nothing else is stripped: a first line with a space before or after the import line does not count,
for `design@check@import-on-first-line`. The two shapes accepted are those an editor writes without
being asked, and the measurement of that head, taken again over a root CLAUDE.md that begins with a
byte-order mark and over one with CRLF line endings, quotes the primer's sentence in both. A space is
refused, before or after, so that one byte string is the only accepted line, which the finding's
repair states and which needs no reading of how the harness treats spaces: four leading ones make an
indented code block in CommonMark, and the harness's parser is not documented as CommonMark.

**Relies on:**

- `design@check@import-on-first-line`
