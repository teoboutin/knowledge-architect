# The command line of knowledge-architect

The binary `klarch` and its library, the package `knowledge-architect`: the tools of knowledge-architect as one
program, and the API a binary that registers an extension is written against. The gates are a library of their own, since each
project writes its list. A project that runs `klarch`
names this package alone of those that make up the program. What the checks hold a project's documents to is
`path@check@README.md`, which also states how `check` and `commits`
behave. Every command needs Git 2.43 or newer. A command's logic is the crate that holds it: `check`, `query`, `transcript`, `worktree-pool`, `history` or `mutate`. `init`, `setup` and `new-component` are in this one.

**`klarch`, and a binary per set of extensions.** `klarch` runs every command below with no extension
registered. A binary that registers extensions runs the same commands unchanged, and its extensions'
own commands beside them, per `design@cli@the-commands-are-a-library-module`.
Pass the parsed command and extensions to `cli::Embedding::dispatch`.
See the compiled example in `path@cli@src/lib.rs`.

Over a manifest
holding a table no extension of the binary claims, the binary reports that table in phase 1, rather
than skip in silence what the table configures, per
`design@model@an-extension-claims-its-manifest-tables`. The commands below are written
`cargo klarch <command>`, the command this repository declares: a cargo alias over the binary it runs,
built from the checkout. A project declares its own command with `[project] command`, and `klarch` is the
command when it declares none. The checker prints the declared command in its messages, in the header of
the assembled changelog, and in the root introduction, per `design@check@declared-command`.

**The library is for a binary that registers an extension.** Its public API, and how to write and
test an extension with it, is described at <https://docs.rs/knowledge-architect>, for each
published version. The text is the crate documentation of `path@cli@src/lib.rs`.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@built-for-rust-projects-developed-by-agents` for the
conditions of the development workflow.
The Git history commands also work without adopting the workflow.
What a project has to arrange is listed in .knowledge-architect/handbook/references/setup/tools.md,
which `init` writes.

```sh
cargo klarch migration registers [--apply]  preview or remove verified old register indexes
cargo klarch check                     every check, over one walk, in four phases
cargo klarch check --fix               apply the admitted safe fixes, list each, then every check
cargo klarch check --staged            every check, over the tree git's index would commit
cargo klarch show <kind>@<anchor>@<id>…
                                       each recorded entry, and every reference to it
                  [--without-supplement]
                                       an issue entry up to its `## Supplement`
                  [--references-only]
                                       where each is and what cites it, without the text
cargo klarch show <register or area>… --tag <tag> [--bodies]
                                       the design headings marked as warnings or implementation gaps
cargo klarch id <id>…                  whether each id is free, or every entity defined under it
cargo klarch list                      every component and location, and how much each keeps
cargo klarch list <register> [<word>…] [--in <component>] [--kind k] [--group g]
                                       the titles of a register, or those that have every word
cargo klarch search <word>… [--limit <n>]
                                       the entries, comments and documents closest to the words
cargo klarch search --phrase <words>      every place that has the words, wherever a line breaks
cargo klarch search --change              what the changes of a branch may make false elsewhere
cargo klarch generate                     refresh the handbook, changelog and extension outputs
cargo klarch generate --staged            stage the generated files the tree git's index would commit needs
cargo klarch model                     every observation the walk produced
cargo klarch changelog <package> --from <version> [--to <version>] [--package <name>]…
                                       the changelogs of the project's dependencies over a range of versions
cargo klarch commits [<range>] [--base <rev>]
                                       judge the messages of the range and the files of its newest commit, or HEAD alone
cargo klarch setup [--handbook] [--apply]  preview adoption or apply it explicitly
klarch init [PATH] [--name n] [--component DIR DESCRIPTION]… [--docs-only] [--vcs git|none]
                                       create a project, overwriting no hand-written file
cargo klarch new-component DIR --description TEXT
                                       add a Component: its manifest line, its documents and homes
cargo klarch partition REGISTER [--anchor NAME] [--heading TEXT] [--partitions N] [--bodies]
                                       split a register into balanced inventories
cargo klarch transcript list [--branch b] [--containing t] [--since d] [--before d]
                         [--limit n|all] [--agent-runs] [--all-projects]
                                       local Claude Code and Codex sessions in the project
cargo klarch transcript show <session> [--from t | --from-line n] [--to t | --to-line n]
                         [--subagents] [--tools] [--conversation] [--full]
                         [--all-projects] [--redact]
                                       one session's lines, each labelled by what the harness recorded
cargo klarch transcript search <regex> [--role r]… [--tool n] [--tools] [--subagents] [--all-projects]
                         [--session s | [--branch b] [--since d]]
                                       every line whose text matches, in all sessions or in one
cargo klarch worktree take --agent <name>… [--at <commit>] [--json]
                                       lease one slot per agent at one commit, and print each slot, target and scratch;
                                       a reused slot's contents are discarded, its target kept
cargo klarch worktree release <take id> [<slot>…]
                                       end the leases of that take, or of the named slots of it; the next take or prune
                                       discards everything in a released slot; on Linux, warn about programs still working there
cargo klarch worktree release --force <slot>…
                                       end the named slots' leases, whatever take holds them; the owner's
cargo klarch worktree list [--json]    each slot, its lease and last use, and each take directory
cargo klarch worktree prune --unused-for <days> [--slots-only] [--dry-run]
                                       remove the free slots and take directories unused that long, or the slots alone;
                                       with --dry-run, show what would go and its size
cargo klarch worktree feature <branch> [--at <commit>]
                                       make a feature worktree on a new branch, and print its path, then its branch and commit
klarch mutate run --file <file> (--replace <old> --with <new> [--line <n>] | --patch <diff>) [--build <probe>] -- <command>…
                                       apply one mutation, run a command that should notice it, put the file back
klarch mutate restore [--discard]      recover after a run that was killed
klarch history list-large-paths [--min-bytes <size>] [--base <rev>]
                                       the blobs the branch adds at or above a size, each path alive or dead at HEAD
klarch history reword --message-for <commit> <file>… [--base <rev>] [--apply]
klarch history reword <commit> --message-file <file> [--base <rev>] [--apply]
klarch history reword <commit>… (--replace <old> <new>… | --filter <command>) [--base <rev>] [--apply]
                                       replace or edit the messages of commits of the branch, every tree kept
klarch history backups [--older-than <n>d] [--drop <ref>…] [--apply]
                                       the backup refs a rewrite left; drop them by age or by name
klarch history move-commits <commit>… --after <rev> [--base <rev>] [--apply]
klarch history move-commits --onto <rev> [--base <rev>] [--apply]
                                       move commits of the branch after a destination, or the branch onto a new base
klarch history squash-scattered <commit>… [--anchor oldest|newest|<commit>]
                               [--message-file <file> | --keep-anchor-message] [--base <rev>] [--apply]
klarch history squash-scattered --fixups [--base <rev>] [--apply]
                                       gather commits of the branch into one, or fold each fixup! commit into its target
klarch history split-by-path [<commit>…] --group <name>=<pattern>… [--base <rev>] [--apply]
                                       split commits that change files of several groups, such as code and records
klarch history prune-dead-paths [<path>…] [--base <rev>] [--apply]
                                       remove from every commit the files that the branch adds and deletes again
cargo klarch --version                 the version of the checker that runs
```

## Exit codes

A script can act on them without reading the output. `design@cli@exit-code-ladder` has the reasons.

| code | meaning | where it comes from |
| ---- | ------- | ------------------- |
| `0` | the command ran | a clean check, a matching query, or a successful write |
| `1` | the command ran and returned a negative answer | findings, an absent entry, a taken identifier or a failure after writing started |
| `2` | the command could not run | invalid arguments, wrong pin or checkout, missing inputs, an unsafe destination detected before writing or failed output |

`mutate` has codes of its own. It gives `0` for a mutation that no test noticed, so read its verdict.

If `cargo klarch` ends with `101`, Cargo failed before the program started. You may be outside the
project, or its code does not compile.

A pipe returns the code of its last command. After `cargo klarch check | tail`, read the last line instead.

### When there is nothing to show

- A command that **searches** gives `0` if it found something and `1` if not, like `grep`.
- A command that **lists a whole collection**, or has **nothing to do**, gives `0`.
- `show`, `list`, `search`, `id` and `partition` give `2` and print no answer while the first three phases of `check` find
  something, such as a file that cannot be read. The message gives the first finding, and `check` all of them.
  A citation that names nothing brings a warning on stderr and leaves the code as it is.

| Command | Code |
| --- | ---: |
| `list <register>` with words, `--kind` or `--group` | `1` |
| `search`, `transcript search`, `show <register> --tag <tag>` | `1` |
| `show` with a reference that names nothing, or with a `path@elsewhere@<path>` that nothing cites | `1` |
| `history list-large-paths` when the branch adds no large file | `1` |
| `list`, `list <register>` and `partition <register>`, alone or for one component | `0` |
| `show` with an empty register, `principles` or `assumptions` | `0` |
| `history squash-scattered --fixups` with nothing to fold, `history move-commits` with the commits already in place, `history split-by-path` with nothing to split, `history prune-dead-paths` with nothing to prune | `0` |
| `history backups`, `worktree list`, `worktree prune`, `migration registers`, `mutate restore` | `0` |
| `commits` or `changelog` with an empty range | `0` |

In a gate that looks for large files, `1` is therefore the good answer.

`list` gives `2` for a register, component, kind or group that does not exist, and prints those that do. A group exists while an entry is in it, so
`--group` gives `2` once the last one closes. `partition --heading` gives `2` if no entry is under that heading. Both give
`2` for a component or location that never holds the register.

`transcript list` does not follow the rule. It gives `1` for an empty list, since a `0` could hide that a file was unreadable, per
`issue@transcript@an-unreadable-store-leaves-a-success-exit`. `history reword` gives `1` when the new message equals the old one.

### Where a command runs

A command works on the nearest project at or above the working directory. In a Git repository of its own inside
a project, such as a trial in a scratch directory, it refuses with `2` until that repository has a manifest.
`history`, `mutate` and `transcript` run there, since they need none.

Arguments are read before the project is located, so `--help` answers from anywhere.

## `show` and `list`

These commands explore the record. They refuse with exit 2 while the first three phases
of `check` find something anywhere in the project, such as a file that cannot be read, a missing home,
a definition without an identifier or two with the same one. An answer over such a record could lack an entry
or a reference and look complete. A tracked file that you deleted or moved also stops them until you stage that with
`git add`. So does a symlink or another repository that Git does not ignore, and a manifest table
of an extension that the binary lacks. The refusal gives the first finding with its repair, and `check` gives all of them.
Meanwhile, read the files directly.

While a citation in backticks names nothing, for example because its entry was renamed, they answer and print a warning first, on stderr.
It gives the number of such citations in the whole record and the first three places. Each of them could be
a reference to the entry you ask for, and is missing from its list. After a rename, `check` gives the places in Markdown and Rust files and in the
comments of TOML and YAML files that still cite the old name, and `show` opens the entries that hold them. For other places, such as a shell script or the script of a CI step,
nothing warns you. Run `show` on the old name before the rename, which lists them after the other references, except in paths that the project excludes. Or search for the old name afterwards with `git grep -F`, which finds both. A citation without backticks is missing too, and only `check` reports it.
Even a passing check leaves the grounds of each claim to the reader.

`show` takes several references of any form below, and its options apply to each. It answers in the order given, with
a blank line between two answers, and reads the project once.

**`show <kind>@<anchor>@<id>`** prints one entry and its incoming references
with `file:line` locations. For subjects of design, of grounding and of a register your project declares, and for principles and assumptions,
declared applications appear separately with the source identity and any explanation.
Other references can still lead to dependencies. Each comes after the citation of the subject, issue or other entry
that holds it, and several places in one entry share a line, as `parser.md:12, :30`. A place in no entry, such as a Rust
comment, stands alone. The places that `check` does not read, such as a shell script or the script of a CI step, come
at the end of the references, under a heading of their own. No finding tells you when one of those cites something that is gone. Files that a
`[walk]` row excludes and the material of working documents are not searched.
For a design subject, the references of each principle and assumption that it defines follow, since they cite that by its own name.
If nothing has the citation, `show` exits `1` and names the entries that have the same `<id>` elsewhere.

- a file register's entry is printed **whole**, frontmatter included;
- a heading register's entry is printed as **its section** — the heading through to the next
  heading at the same level or shallower. The opening of the register and the introduction of
  the group around it come first, so `klarch show goal@<id>` brings the priorities and conditions
  that govern the goal;
- `path@<anchor>@<path>` prints the walked document's text, or says the path is outside the walk;
  its inbound list includes the `planned` citations of the same path, and those written for
  every component with `*`. If the file exists and `check` refuses the path in a citation, the answer is that refusal, with the form to use, and the exit is `1`;
- `klarch show 'path@*@<path>'` lists the components that have the file and the passages that
  cite it in this form.
- `path@elsewhere@<path>` names a file outside the project. `show` lists the places that cite it, and exits `1` if there are none.
- `work@<id>` prints the README.md of a working document. Its references include those
  to its headings from other working documents, so that you can revisit them before you
  retire it.
- `planned@<anchor>@<path>` says whether the tree's listing holds the target yet, and lists the
  working documents that cite it, with or without the trailing slash; one the check refuses
  resolves to nothing.
- `register@<anchor>@<register>` lists entries in that home, with their sources,
  groups and declared metadata where applicable. A heading register also shows its introductions,
  in reading order. For instance, try
  `klarch show register@work` or `klarch show register@goal`. A missing title
  or metadata value is marked. A register of subjects shows the internal
  headings under each title. A path stands where the file changes, and the
  lines after it give only `:<line>`. If you filter the outline, save it first.
  The file of a match is the last path above it.
- `klarch show 'register@*@design'` gives a path and count per component.
  Replace the wildcard with a component name to see its entries.

**`show --without-supplement <ref>`** prints an issue entry up to its `## Supplement`, then one line
in its place: the words it omits, every reference they hold, and the command that prints the entry
whole. An entry with no supplement, and an entry reached by its path, print whole.

**`show --references-only <ref>…`** leaves the text out. It suits a question about uses, such as what cites each file of a
change, where the texts could fill the screen before the places appear. `principles` and `assumptions` are refused with it.

A lookup of a subject, a leaf area, a principle or an assumption ends with
the limits of its direct premises. These are the applicability headings of a finding and
the implementation gaps of a design. A premise that nothing defines is listed too. Open the premise to judge whether they affect the argument.

**`show <scope> --tag <tag>`** lists the headings carrying `warning` or
`implementation-gap`, each under its subject's citation and with the headings around it.

| To look in | Try |
| --- | --- |
| Every component | `klarch show 'register@*@design' --tag implementation-gap` |
| One component | `klarch show register@<component>@design --tag warning` |
| One area, with each match whole | `klarch show design-area@<component>@<path> --tag warning --bodies` |
| A register your project declares | `klarch show register@<component or location>@<register> --tag warning` |

Only `warning` applies to the last row, which needs a register of the subject shape. An area includes the areas nested in it. `--bodies` adds each matching subject whole, once, with
its introductions. No match exits 1, and cannot establish that nothing is missing. Another kind
of reference is refused with exit 2.

**The two failures are different questions**: an argument that is not reference-shaped is exit 2
with the grammar named, and a reference the grammar accepts that names nothing is exit 1. Among several references,
one of the first kind stops the command before it prints anything. One of the second kind says so in its place, and
the others are still answered.

**`list`** alone prints each component and location, with its path, the number of entries in each of its registers and its
description. These are the names that a citation can use. The last lines say where each component keeps the registers that all
components carry. A line gives the path of any other register, and of one kept elsewhere. Working documents have no line here, and `list work` gives them. The
output is internal, per `design@knowledge-architect@printed-output-internal-unless-named`.

**`list <register> [<word>…]`** finds the entries of a register by their titles. Each row begins with the citation to give to `show`.

| To find | Try |
| --- | --- |
| The issues that mention two words, in any order | `klarch list issue windows path` |
| The design subjects about exit codes | `klarch list design exit code` |
| What is open in one component | `klarch list issue --in <component>` |
| The defects | `klarch list issue --kind defect` |

- Every word has to occur in the title or the identifier, in any case. For subjects, a heading inside can
  supply the words that the title lacks. It is then printed after `under it:`. The text of an entry is not searched.
- Issues stand under their kind. A group is a subdirectory of a register of files, and `--group` selects one.
- The name of a component among the words is looked for in the titles like any other. A note on stderr then points to `--in`.
- With `--in`, the first line says where the component keeps the register, even if it is empty. A first entry goes there.
- The last line gives the number of rows. Without it, your harness has cut the list. A whole register can be long, so add words or `--in`.

### `search`

**`search <word>…`** finds what the project says about a subject. Give it ten to twenty words, synonyms included. A sentence or the text of a draft works too, less well.

    klarch search stale outdated obsolete statement sentence update rewrite remove delete

- No entry needs all the words. The ones that share the most come first, and a rare word counts more than a common one. `removed` finds `removing`.
  The command knows no synonyms, so give the words that the author may have used.
- The ten closest entries of the record come first, with the citation to give to `show`. Then come ten functions, tests, comments or sections of other documents. `--limit`
  changes both numbers. Below each stands the sentence that fits best, and its line.
- `No passage has:` names the words that occur in none of the texts it reads. Code outside a comment can still have one.
- It reads what `check` reads, except changelogs. A name in code is found faster and completely with `grep`.
- Something that matters can be missing. An empty or a poor answer is no proof that the project says nothing.

**`search --phrase <words>`** gives every place that has the words in this order, in any case. Use it to find every copy of a sentence. The same statement
in other words needs a search without the option.

- Only the words are compared. Line breaks, the signs of a comment, punctuation and emphasis do not matter. An underscore inside a name does.
  Leave backticks out, since a shell runs what is between them.
- It reads the whole text of every file that Git lists, code and strings included, and also those below a `[walk]` row. The last line says how many files it read and how many it left out.
  Those are generated files, binary files, text that is not UTF-8, links, submodules, the material of working documents and saved discussions.
- If no other file has the words, it looks in the generated ones, such as AGENTS.md, and says so. Their source can name a command by a placeholder, or belong to a dependency.
- A text that a program puts together is not found as it is printed. Search for a part without a number, an escape such as `\u{2014}` or an HTML entity.

**`search --change`** lists what the changes of a branch may make false elsewhere. It is experimental, so a release can change or remove it. It compares the working tree with the merge base of HEAD and `base` in the
manifest, or `--base <rev>`. Edits that are not committed count, and new documents and source files too.

- The first lines say how many places and entries follow.
- First come the sentences that cite an entry or a file you changed, below what they cite. A `*` marks one in an entry that you also edited. `relies on it` marks a declared reliance.
  A citation that your change added is left out.
- Among them are links to a section you changed or removed, and text that names a heading you removed. A link to a whole page is listed if the page lost a heading. Run `generate` first if you edited a source of the handbook.
- Each place shows one sentence. Another sentence of the same entry can be the one that is false now.
- Then come the entries that are cited in a changed entry, in a changed section of another document, by a comment within 30 lines of changed code, or in a line you removed. Comments of files that `check` does not
  read, such as shell scripts, are not looked at here.
- Last come the closest entries and passages that are not linked, compared by the commit messages and the changed text. `--limit` changes how many.
- It judges nothing, so most rows will still be true. A branch that rewrites much gives hundreds. What is false and in no list needs a search in your own words.
- Generated files and changelogs do not count as changed, but links to a changed or lost section of a generated page are listed. Nothing says that an entry was deleted, and `check` reports the citations left behind.

Put `--` before a text that begins with a dash.

### Organising an explanatory register

Use a subject register for explanations that readers should be able
to find by topic or cite individually. For example, put this table in
knowledge-architect.toml to make numerical methods available in every
component. With `scope = "opt-in"`, attach the register to selected
components or locations instead.

```toml
[registers.numerics]
scope = "component"
shape = "subject"
```

The directory can stay absent until the first contribution. In a component
named solver, start docs/numerics/README.md with a title, an optional
introduction and one bullet for each immediate area in reading order.

```markdown
# Numerical methods

All measurements use SI units.

- `numerics-area@solver@flows` covers the fluid models.
```

Put shared conditions in the opening of each map. Readers arriving
through a subject inherit only the text before the first navigation
bullet or heading after the title, whichever comes first. Keep later
sections for navigation.

An area can be a file such as flows.md. To subdivide it, use a directory
instead. Give flows/README.md the same map structure, listing its own
children by full path, for example `numerics-area@solver@flows/time`.
In flows/time.md write a title, any shared introduction, then subjects.

```markdown
# Time integration

## Choosing a time step `subject:time-step`

### Stability limits

Use the smallest admissible step across the coupled regions.
```

End an internal heading with `tag:warning` for a sign that the explanation may
no longer hold. Declare a premise with a `relies-on` bullet here or in a design.
`klarch show` of the premise then lists the arguments that use it.

Choose a unique identifier of two or more hyphenated words for each
subject within the register. Give each explanation at least one internal
heading. This layout fixes the heading levels and leaves the internal
titles to the author. Omit level, sections, metadata and carries from
the declaration.

Try `klarch show numerics@solver@time-step` to read the subject with
the introductions it inherits. `klarch partition numerics --bodies` gives
each reader the relevant introductions in map order. Repair an invalid
hierarchy before using either command. A missing citation target can
still be investigated by reading the explanation that cites it.

Keep supporting files under material/ at the register root or inside
an area directory. Cite a file by path. Its contents stay outside
the documentation scan.

## `generate`

Regenerate the handbook, assembled changelog and extension outputs from
the selected tree. Each file is written only if its bytes differ.

Register inventories come directly from entries. Use
`cargo klarch show register@work` to list working documents or
`cargo klarch show register@<component>@issue` to list issues.

Use `cargo klarch migration registers` to preview retired paths. Update
links and repeat with `--apply` to remove clean committed listings.
Their contents remain in Git. Inspect any local changes before removing
the remaining files. The command leaves the Git index untouched.

To inspect currency without writing, run `cargo klarch check`. Its
`generated` check names the first differing line. `generate` has no preview, and it
replaces what somebody wrote into a generated file, per `design@check@regeneration-discards-hand-edits`.
A file that differs only in line endings is current for `check`, and `generate` rewrites it, per
`design@check@generated-text-compared-without-line-endings`.

**`generate --staged` writes into git's index instead, for a commit of part of the working tree**,
per `design@check@generate-staged-writes-only-the-index`.
It generates each file from the tree git's index would commit, which is HEAD's tree with the
staged changes, and sets the staged entry of each one whose bytes differ. No working-tree file
changes: after it, `check --staged` passes on what will be committed, and the working tree keeps
the rows of the working tree for a later commit. Each generated file whose working copy is out of
date for the working tree is named, with `generate`, which rewrites it; one that differs by its line
endings alone is not out of date.

```
$ cargo klarch generate --staged
AGENTS.md                                already current
CHANGELOG.md                staged
CHANGELOG.md                the working copy is out of date for the working tree: `cargo klarch generate` rewrites it
```

It refuses with exit 2, having staged nothing, when phases 1 to 3 of the staged tree find
anything, when a generated path is staged as a symlink, a gitlink or a directory, or its directory
is not in the staged tree, when Git ignores a page of the handbook or an agent definition, when the index holds an unmerged path, and when git cannot take its index lock.

## Project adoption

Use the project's pinned command. Preview adoption with `setup --handbook`.
Inspect the paths and ownership changes before adding `--apply`. The generator
owns AGENTS.md and everything in .knowledge-architect/handbook/,
.claude/agents/knowledge-architect/ and .codex/agents/knowledge-architect/.
Keep edits in .knowledge-architect/handbook-src/ and publish them with
`generate`. Commit both sources and outputs. A reader can consult the methods
before building the project. Setup never takes ownership of unrelated
harness files.

Setup preserves the prose of an existing AGENTS.md and leaves what an older
version installed under .claude/ in place. Remove those files yourself, as the
[changelog](CHANGELOG.md) explains. Preview in an exclusive checkout, inspect
the paths, then repeat with `--apply`. Never stage machine data. Verify that each harness reads AGENTS.md.

Your harness launches the agents we define, with the permissions it grants
them. They run shell commands and can read whatever the host lets them read.
Provide any isolation you need on the host. A command an agent left running
can outlive it. Check before giving its checkout to someone else.

A released pool slot holds no durable work. The next take or an
age-eligible prune discards its edits, staging, detached commits, mutation
records and untracked or ignored files, keeping only its target directory
as a build cache. Keep findings in reports or the take's scratch and project
work on a branch. A pool made by 0.12 has to be cleared before upgrading, as
the [changelog](CHANGELOG.md) explains.

List the harnesses that should get an agent definition for each role.
`generate` removes the definitions of a harness you drop. The choice affects
neither the root instructions nor access to transcripts.

```toml
[agents]
harness = ["claude"]   # the default when the table is absent
# harness = ["codex"]  # Codex agents only, no Claude files
# harness = ["claude", "codex"]  # either client or both
# harness = []         # no definitions
```

Every selection needs the same root instructions. For new projects use init below. For an existing pinned
binary, use the adoption preview above. After adoption read the setup
method, methods/setup.md, which AGENTS.md lists.

### Finish a migration

1. Preserve access to the prior checkout and its pinned command. Save local
   edits independently before changing the pin. Use the same command spelling
   during migration that rendered the old files. Rebuild project binaries.
   Compare remaining harness files with their sources. Keep unrelated files.
   Move unique scoped rules into design records, API documentation or comments.
   Replace references to installed sections with activity directions, local
   arguments or checked references to project decisions as appropriate. Remove
   obsolete paths from walk exclusions and citation-free declarations.
3. Put shared project additions in .knowledge-architect/handbook-src/.
   Follow the format in `path@methodology@README.md`. Check each affected
   role's delivered guidance. Keep machine facts in the ignored local file only.
4. Regenerate indexes, run `check`, inspect the diff and stage the reviewed
   files. Run `check --staged`. Verify AGENTS.md and handbook navigation from a clean
   checkout in each selected client. Keep the edits you saved until the
   owner has reconciled any remaining differences.

## `init` and `new-component`

**`init` creates a project before the first agent session**, so that the agent finds our methods when it
starts. Install the binary with `cargo install --locked knowledge-architect`. The new manifest pins its version.

```sh
klarch init my-project              # new Rust workspace with maintenance tools
klarch init . --docs-only --component crates/check "Check records" --component tools/xtask "Run maintenance commands"
```

As with `cargo init`, PATH is `.` by default and is created if missing, and the project is named after its last part
unless you pass `--name`. It asks nothing. Give PATH explicitly with `--component`, even for the current
directory. The reasons are in `design-area@cli@creating-projects`.

- **What you had is kept.** An existing README, goals, design or grounding map stays as it is. The text of an existing
  AGENTS.md moves to .knowledge-architect/handbook-src/introduction.md and opens the new page.
  Move what every agent needs to project.md beside it. Other harness files stay. See `design@cli@adoption-keeps-what-the-project-wrote`.
- **A refusal writes nothing and exits 2.** It refuses a file that Git ignores, for example. In a directory
  that Git ignores as a whole, `--vcs git` gives the project a repository of its own. See
  `design@cli@init-asks-no-confirmation`.
- **A run that breaks off exits 1 and says how to go on.** Usually you remove the files it lists as `wrote`, which are all new,
  and run it again. Leave the others, which are yours. If only its output was closed, it exits 2 and the project is complete.
- **A repository is created** in a new or empty directory outside every other, on the branch `main` and without a commit. In a directory
  there that holds files, `init` stops until you pass `--vcs git` or `--vcs none`. Inside a repository it uses that one. With `--vcs git`
  it creates another, and the outer project then has to ignore it or name it in `[walk] skip-dirs`. See
  `design@cli@init-follows-cargo-init`.
- **`--docs-only` leaves out the Rust files.** Without it `init` adds a Cargo workspace, the
  maintenance crate `xtask/` and the aliases `cargo x` and `cargo klarch`, in any directory without a
  Cargo.toml in it or above. With one, it refuses. The gates compare with `main`, or in an existing repository with
  the branch it finds instead, which it prints. See `design@cli@rust-scaffold`.
- **The project's command** is `cargo klarch`, or `klarch` with `--docs-only`. For another, set `command` under
  `[project]` in the manifest and run `generate`.
- **.gitignore gains three lines** where they are missing: /target, /.knowledge-architect/local.md and
  /.knowledge-architect/worktrees/. `klarch worktree` needs the first in every project. If the project is not at the root of
  its repository, add the worktrees rule for its directory at that root too.
- **It ends as `check --fix` does**, then prints what to do next. Outside Git, `--vcs none` stops before that.
- **A CLAUDE.md gets a note**, in the project or above it. Claude Code then does not read AGENTS.md, unless the file imports it. In Codex, look
  for an AGENTS.override.md, and check that the introduction fits the size configured for project instructions.
- **A project may lie inside another.** The run says so. The outer project reads its files too, until its `[walk] exclude`
  names the inner one.

**`new-component DIR --description TEXT` adds a component.** It appends the directory and its purpose to
`[project] components` and keeps every other byte of the manifest. Then it writes the component's documents and ends as `init`
does. It refuses while the first three phases of the check have findings, and where Git ignores the directory. A
register declared `opt-in` is not guessed. Name the component in its `components`, and the check
reports what is missing. See `design@cli@component-command`.

The new component changes the project map in AGENTS.md. A new goal likewise
changes the list of goals there. With staged changes, the working tree and the index can need different editions. If generation stops
after creating the component, use `generate` for the working tree or
`generate --staged` for the staged tree, then check the same one.

## `model`

Every observation the walk and the scanner produced, one per line, as `file`, `line`, `kind`,
`value`, tab-separated on stdout; the document and observation counts go to stderr, so redirecting
stdout gives a file that is only observations.

## `changelog`

**`changelog <package> --from <version> [--to <version>] [--package <name>]…`** prints the
changelogs of packages the project depends on, read from the sources cargo fetched, over the
versions above `--from`, up to `--to` included where it is given; `Next release` is never printed.
When you move to another version, edit the pin, run `cargo fetch` and then this command. The refusal
that `klarch` prints for another version names it too:

```sh
cargo klarch changelog knowledge-architect --from 0.10.0
```

- **It reads the project's resolved dependency graph** with `cargo metadata --format-version 1
  --manifest-path <root>/Cargo.toml --locked --offline`, run at the project's root, so it reads the
  graph of the Cargo project the root holds, never one of a package enclosing it, per
  `design@query@changelog-reads-the-root-s-graph`, writes nothing of the project, `Cargo.lock`
  included, and reaches no network, per
  `design@query@changelog-runs-cargo-locked-and-offline`. A root with no `Cargo.toml` is refused,
  exit 2, since it holds no Cargo project for the command to read. After the
  versions a `Cargo.toml` requires are edited, the lock file is stale and a run of the binary
  fails with cargo's message, exit 2: run `cargo fetch` first. A package the graph holds at several
  versions is read in its newest.
- **What it reads**: without `--package`, every package of the graph whose `repository` equals the
  named package's, or the named package alone where it sets none; with `--package`, exactly the
  named package and those, per `design@query@changelog-selects-by-repository`. A name the graph
  does not hold is refused, exit 2, and so is a `--to`
  not above `--from`, while parsing. Each package's `CHANGELOG.md` is the one beside its
  `Cargo.toml`, in the format the check named `changelog` judges, and each package's entries are
  placed by the categories and the unclassed versions its own preamble states, per
  `design@query@changelog-entries-read-by-their-own-crate-s-categories`.
- **What it prints** is the layout of an assembled changelog with no generated header: each version
  as `## <version>`, newest first; under it each category, in the order of first appearance in the
  preambles, the named package's first; under it each crate, the named package first, then the
  others by package name. In a version a crate's preamble
  lists as unclassed, that crate has no category level, and its block comes before the categories.
  Where nothing is printed, a line says the range holds no entry, where it holds none and nothing
  is listed below; otherwise it says that nothing of the range is printed, and what the layout
  cannot hold is listed below.
- **What the layout cannot hold is reported after it, never dropped**, per
  `design@query@changelog-reports-what-it-cannot-print`, under a line `Not printed,
  since the layout has no place for it:`: one line per selected package whose `CHANGELOG.md` cannot
  be read, or holds a carriage return that no line feed follows, which the read would take as one
  line, naming the file; one per line of a preamble of no shape the read takes, and per line the
  parse could not read, whatever its section, since a version heading the parse does not take is
  such a line and leaves its entries in the section above it; and, in a section of the range, one
  per entry of a category its preamble does not list, or with no tag in a classed version, each of
  these naming the file and the line. The exit is then 1.

The output is internal, per `design@knowledge-architect@printed-output-internal-unless-named`.

## `id`

**`id <id>…`** answers, for each argument in order: `free` where nothing defines it; every entity
the project defines under it, one per line, as the reference `show` takes, of every kind and every
anchor; or `not an id` where it is outside the grammar `[a-z0-9]+(-[a-z0-9]+)+`. Which collision
matters is the reader's rule: a new design entry's slug, for instance, collides only with a design
subject of its Component. Like `show`, it refuses a record that could not be read in full, since a name an unread file defines would read as free.

## `transcript`

Read local Claude Code and Codex history for this project and its verified
worktrees, including sessions started below a checkout. `--all-projects`
widens discovery to every project. Neither command execution settings nor
the installed harnesses control which histories are searched.

Claude Code uses `$CLAUDE_CONFIG_DIR/projects` or `~/.claude/projects`.
Codex uses `sessions` and `archived_sessions` under `$CODEX_HOME` or
`~/.codex`. No model runs. Use the handle from `list`. A Codex handle
is `codex:<thread-id>`. If short ids collide across providers, use
`claude:<handle>` or `codex:<prefix>`. Check the opening message before
extracting a discussion.

It needs no manifest. In a Git repository without one, the project is the repository with its worktrees. Outside
Git it is the current directory and what is below it. The header of `list` and `search` then names that directory. In a submodule or
a worktree of a bare repository, only `--all-projects` works, without `--redact` and `--branch`.

An empty answer says what was not searched, such as tool results, agents or other
projects, and names the option that adds it. A project that moved keeps its older sessions under
the old path, which `--all-projects` reads.

- **A Codex session** follows a thread. Completed user messages in interactive
  sessions provide owner input. A user role alone can also carry context.
  Programmatic prompts are unattributed. Children attach by parent id.
  Lines are physical file positions. A compaction marks a boundary in the
  same thread. Tool output can contain private information.
- **A Claude Code session** is a run of a transcript file cut where its `sessionId` changes or where a new root
  opens, with the subagent files it dispatched. A compaction and a resumed session stay in their
  session; `/clear` starts a new one. Its handle is its `sessionId`'s first 8 characters, with `#2`
  and on for a later session whose handle those characters already give, of the same id or of
  another sharing them, a number already given passed over, so every handle `list` prints names one
  session.
- **`list`** prints one row per session, the most recently active first: its handle, its first and last time, its git
  branches, its count of lines the owner typed, of compactions and of subagents, and its first
  message from the owner. `--branch` keeps the sessions that worked on a branch, by a line that
  carries it or a line whose `cwd` lies in its feature worktree. Both the current path and
  the earlier path under Git’s common directory count, even after removal. If Git cannot
  answer the path query, `list` and `search` report the failure. `--containing` keeps the
  sessions holding a text the owner typed, and `--since <YYYY-MM-DD>` those whose last line is on or
  after the date, in UTC, and `--before <YYYY-MM-DD>` those whose last line is earlier.
  It leaves out sessions in which the harness recorded nothing from the owner, such as runs an
  agent started, and counts them. A session with a line of unknown author stays.
  `--agent-runs` prints all of them. It prints 20 sessions unless `--limit` gives another number or `all`, and says how many
  the filters kept. In the text `--containing`, `--from` and `--to` take, a space matches any
  whitespace of the owner's line but a line break, a non-breaking space included.
  A linked fork shows the adjacent handle (`forked_from` or `continued_by` in JSON).
  Follow that handle to inspect the other run. The filter matches each run separately.
- **`show <session>`** prints the session's lines in order, each with its line number and its label;
  `<session>` is a handle or a prefix of a `sessionId` that names one session. `show <session>/<agent>` prints one
  agent, by the name `search --subagents` gives it, and line numbers then count in the agent's own file. If Claude Code stored
  the agent in two files, a line that only the second holds comes last and names that file, as `file` with `--json`. `--from` starts at a
  text the owner typed, `--from-line <n>` at the first kept line of the session's own file numbered `n` or
  above, such as the agent's line where a piece of work begins; `--to` ends after the first line the
  owner typed, after the first line printed, that holds a text, so `--from` and `--to` with the same
  words end at the next line that holds them, and `--to-line <n>` after the last kept line numbered
  `n` or below; `--subagents` adds each subagent's lines, after the session's end, `--tools` the tool calls and their
  results, and `--full` an injected or a tool text whole, which otherwise prints its first 5 lines
  beyond 40. `--conversation` leaves out what the harness or another agent inserted and ends with a
  count of each kind and of the tool lines. Lines of uncertain author stay. A plan put to the
  owner for approval, and their refusal of a tool call, are tool lines. A subagent's lines are numbered with its id, as `<id> L<n>`. `--redact` replaces the
  machine's private data, as described under `show --redact` below.
- **`search <regex>`** prints each line whose text matches, as the line of the text where the match
  starts, with `--role` keeping one role, `tool` keeping the tool lines, `--tool <name>` one tool's
  calls and their results,
  `--tools` every tool line, and `--subagents` the subagents' lines too; `--branch` and `--since`
  keep the sessions `list` keeps with them.

**Every line is labelled by what the harness recorded of it, never by a substring of its text.** The owner's words are the lines
labelled `owner`, `owner-queued` (typed while the session was busy), `owner-answer` (an answer to a
question tool) and `owner-command` (a command such as `/clear`); `owner-interrupt` is the owner's
interrupt of a turn and `owner-shell` a shell command the owner ran with the `!` prefix; `injected`
lines are what the harness or another agent delivered, with their kind, the command's output, a
fork's inherited context and an error of the API included; `agent` is the session's own text, `dispatch` the text a subagent
received, `tool` a tool call or its result. A message line no field places is labelled by its text
only where the harness writes that text whole, as an interrupt's, or writes a tag first, as a shell
command's or a command's such as `/compact`; a recognised top-level SDK prompt
(`claude -p`) is `unattributed` even if it quotes such text. Other unplaced prompts
are `dispatch` in a subagent file and `unlabelled` elsewhere.

**A `> ` before a heading means that a text only quotes it.** Such a line, as `> [L99 owner 2026-12-01 10:00]`, belongs to the entry
above, and so does what follows it. `show` adds the `> ` and ends with the number of lines where it did. The author can also have written one, so
take the original text from `--json`.

**Look for a note beside `owner` before you quote a line.** `owner (accepted suggestion)` means that the owner sent words the harness
proposed. `owner (replaced by L618)` means that they edited the message, and line 618 holds the later version. With `--json` the
note is `owner_note`. Only sessions of Claude Code have them.

With `--json`, tool rows in `show` and `search` carry `tool_id` and
`direction` (`call` or `result`). A result's `is_error` is null when
the transcript gives no flag. A call alone leaves the outcome unknown.

**The format is the harness's own, which it documents as internal and liable to change between
versions.** The command goes on when it meets something it does not know. The header, before the rows, says what that was.

| The header | What to do |
| --- | --- |
| `unrecognised`, `unlabelled lines` or `not JSON`, followed by a request to report it | A message or its author could be hidden there. Tell the owner, who can report it to knowledge-architect. |
| `new kinds of line without a text` | Nothing. They hold no message. |
| `could not be read` | That file or history is missing from the answer. The others were read. |
| `another file of the same thread` | Codex kept two files of one thread. Both are in the answer, the second under a name that ends in `#2`. They can hold the same messages. |
| `line out of order or repeated` | Nothing is left out. A message can stand twice or in the wrong place. |
| `unfinished last line` or a Codex note such as `call without recorded result` | Usually a session that is still running. |

**A text the harness cut** carries a note in `show`, with the size of the original or the number of characters left out,
and the file that holds the whole if the harness named one. The command never opens that file. A note that says "possibly" means that the text might only quote the mark of a cut. The header counts the cuts that are not
shown. A result that Codex shortened is counted too. It holds Codex's own warning, and carries a note only when the lines printed do not reach the warning. The whole output is often in the
`tool command` entry before it, which `--tools --full` prints.

**`show --redact` replaces private data of the machine** in everything it prints, errors included.
Read the result before you publish it. It is a help and no guarantee. See `design@transcript@redact-option-guarantees-nothing`.

| What | Written |
| --- | --- |
| the project's root, its main checkout and its live linked worktrees | `<project>` |
| the home directory, `HOME`, or `USERPROFILE` on Windows where `HOME` is unset or empty | `~` |
| another user's home, `/home/<x>`, `/Users/<x>`, `C:\Users\<x>` | `<home>` |
| the local user name as a part of a path, never in prose | `<user>` |
| an e-mail address | `<email>` |
| a term of `redact.toml` | `<redacted>` |
| the hostname and its first label, as a whole word | `<host>` |

These stay, and `--tools` prints many of them:

- names of people, clients and other projects, unless you list them as terms
- the local user name outside a path, as in the output of `ls -l`
- tokens, keys and IP addresses
- commit ids and session identifiers
- unusual spellings of a path, such as `%2Fhome%2F<x>`

The output ends with the number of replacements of each kind and a reminder of what was not looked for.
A zero can also mean that something was not recognised. `--from` and `--to` match the text before the redaction.

List your own terms in `redact.toml`. It is a file of the user, in `$XDG_CONFIG_HOME/knowledge-architect/`, or
`~/.config/knowledge-architect/` where that variable is unset, empty or relative. On Windows it is in
`%APPDATA%\knowledge-architect\`. Both keys are optional:

```toml
terms = ["acme", "~/clients/zed"]   # each prints <redacted>, in any case
paths-outside-project = true        # other paths print <outside the project>
```

A term is plain text. `acme corp` does not find `acme-corp`, so list the shortest word that is distinctive.
`paths-outside-project` finds a path that begins with `/`, `~/` or a drive, also after `=`, `:` or a comma. It leaves a path
with a single component alone, since `/clear` is a command. It also leaves relative paths, and prints the end
of a path that holds a space. List a name you must hide as a term too. Outside Git and without a manifest, the project is the
current directory. Run the command from the project itself, since from your home directory every path below it counts as inside.

An unknown key, a value of the wrong type, an empty term and a file that cannot be read are refused with exit 2
before anything is printed. So are an unset home directory and, on Windows, an unset `APPDATA`. See
`design@transcript@user-level-redaction-file`.

**The harness deletes transcripts after 30 days by default**: the setting `cleanupPeriodDays` of
Claude Code's own settings keeps them longer.

Every verb takes `--json`, which prints one JSON object per row or line instead, the header first. The output, the JSON
included, is internal, per `design@knowledge-architect@printed-output-internal-unless-named`.

## `worktree`

One pool serves all checkouts of a clone. Before creating a worktree, add this line
to the `.gitignore` at the principal checkout root and make sure no later rule
uncovers the directory.

```gitignore
/.knowledge-architect/worktrees/
```

`check`, `check --staged` and `commits` ask the working tree's rules at the project
root. `check --fix` leaves `.gitignore` alone. Where a project occupies a subdirectory,
both the project and the principal checkout need the line. The pool verifies the
destination even when no project manifest is present.

The pool lives under `path@agent-config@worktrees/` in the principal checkout,
which is the clone's first working directory. Slots are in `slots/`, scratch
directories in `scratch/` and feature worktrees in `features/`. Use the paths that the
commands print. Every command here refuses to run while `GIT_INDEX_FILE` is set,
as in a commit hook.

Commands on the same pool take turns. `list` and `prune` let others in between. One that waits for more than two seconds says so on
standard error and goes on waiting. Where the Git directory cannot be written, as in some sandboxes, a
command does not wait, and can fail when another runs. If it never gets its turn, look for a `klarch worktree` that hangs, for
example in a `post-checkout` hook. Such a hook must not run one itself, and you would see no message, since Git's output is
only shown at the end.

### `take` lends one slot to each agent

A slot is a detached checkout at the commit given by `--at`, or at HEAD. For
each agent the command prints the slot, its path, the directory to export as
`CARGO_TARGET_DIR` and a scratch directory. The take id on top is what `release` needs. With `--json`
it prints one object,
`{"take", "commit", "slots": [{"agent", "slot", "path", "target", "scratch"}]}`.
Warnings go to stderr.

- **The slot is reset.** Only `target/` stays from the previous use, so that the next
  build is small. That build can come from another commit. Let Cargo build
  again before you treat a program there as evidence.
- **A slot that is not usable is skipped**, and the reason printed. A lease older
  than 24 hours is reported and left alone.
- **`target/` has to be ignored**, by the project's `.gitignore` or the clone's
  `.git/info/exclude`. Your own global ignore file does not count.
- **Several heavy builds at once can exhaust the memory.** Build the slots one after the other
  first, with the command the agents will run, such as `cargo test --no-run`. Then start
  the agents.

### Trying something in a scratch directory

A scratch directory is an empty Git repository and holds a `Cargo.toml` with an empty workspace. Git and `cargo new <name>`
there leave the project's own files alone. A command that needs the project,
such as `cargo klarch`, has to run in the slot.

Trials in one scratch directory share its repository. For a trial
of `klarch` make a directory with a repository of its own.

```console
mkdir trial && cd trial
git init -b main
klarch init . --docs-only
```

### `release` gives up what the slot holds

Edits, commits made in the slot and ignored files are gone with the next take.
Only `target/` and the scratch directories stay. Save what you want to keep first. `release
<take id>` ends the whole take, and slot numbers after the id end part of it.

On Linux it warns on standard error about your programs whose working directory is in the slot. It
frees the slot all the same and exits 0. Another agent can take the slot at once, so stop the
program promptly.

```console
$ klarch worktree release 20261224-112957
warning: programs still work in slot 2 and can write under its next holder. Stop those you started and ask about the others:
  40289  cargo test --workspace
released slot 1, held by take 20261224-112957, agent a, since 2026-12-24 11:29:57 UTC
released slot 2, held by take 20261224-112957, agent b, since 2026-12-24 11:29:57 UTC
```

If the lease of one slot cannot be ended, `release` still ends the others, names the failure and exits 1. It exits 2 if every lease is still held.

Without a warning something can still be running. The search cannot see an agent of Claude Code or
Codex, a program that uses the slot from another directory, or one of another user. On another
system, or in a sandbox or container, `release` says that it could not see everything.

### `list` and `prune`

`list` shows each slot with its holder, last use and build size, and each take
with its age. A line `unusable:` says why no take can use a slot. `prune
--unused-for <days>` removes free slots and scratch directories unused that long, whatever
they hold. With `--slots-only` every scratch directory stays, and an agent may do that without
asking. Nearly all of the disk space is in the slots.

`prune` acts at once. Look at `list` first, or add `--dry-run` to see what would go, with sizes. On
Linux it leaves a slot where one of your programs still works, names the program and exits 1. After
something it cannot delete it goes on too, names it and exits 1. A
scratch directory can hold the only copy of a report, so ask the owner before deleting one that
another session made. The owner decides on `release --force`, which can free a
slot while its holder still runs.

### `feature` makes a worktree for a branch

It creates the branch at `--at` or HEAD, and refuses one that exists. The directory name replaces
each `/` of the branch with `+`. The command prints the absolute path alone on the first
line, then `branch <branch> at commit <sha>`. If it fails, it removes what it made, or
says what is left. No command of ours removes a feature worktree. Use `git worktree remove`
and `git branch -D` once the work has landed.

## `history`

These commands work on the branch checked out in the current directory. They also run in
a repository that has no manifest.

A rewrite needs a branch checked out. The commands look at the commits it adds, `merge-base(<base>, HEAD)..HEAD`. The base is
`--base`, or else `[project] base` in the manifest, so without a manifest give `--base` each time. `backups` needs none.

They are meant for projects that rebase and do not merge, per `assumption@linear-branches-to-rewrite`. Every rewrite refuses a branch that contains a merge commit.
Rebase it first, or give `--base` a commit above the merge.

| Command | What it does |
| --- | --- |
| `reword` | Replaces the messages of commits, or edits them. The files stay the same. |
| `move-commits` | Moves commits after another one with `--after`, or the whole branch onto a new base with `--onto` |
| `squash-scattered` | Gathers the named commits into one, or folds each `fixup!`, `amend!` and `squash!` commit into its target with `--fixups` |
| `split-by-path` | Splits the commits that change files of several groups, such as code and records |
| `prune-dead-paths` | Removes from every commit the files that the branch adds and deletes again |
| `backups` | Lists the backups that the rewrites leave, and drops them |
| `list-large-paths` | Lists each large file the branch adds, `alive` if HEAD still has it at that path and `dead` if not. The default is 512 KiB, and `--min-bytes` takes `K`, `M` or `G`. A file that a merged branch added and deleted again is not listed, although the history holds it. |

### Read the plan, then add `--apply`

Without `--apply` a rewrite prints the commits it would replace, the signatures it would drop and
the notes it would leave behind. It moves nothing. It exits with 0 if `--apply` would succeed or there is
nothing to fold, to move, to split or to prune, and with 1 if it would refuse and why. The plan of `reword` shows the first
line of each message and counts the lines that change below it.

`reword`, `squash-scattered` and `prune-dead-paths` also name each message of the branch and each file at HEAD that still quotes
a subject they replace. Correct those yourself. A subject of one or two words is not looked for.

With `--apply` it keeps the old head in a backup and moves the branch. It then prints two Git
commands. One goes back to the old branch. The other drops the backup. Run that once you have checked the
result. `backups --older-than <n>d --apply` clears those that were forgotten.

### New messages come from files, or from the old ones

`reword` takes `--message-for <commit> <file>` as often as needed, or one commit with
`--message-file <file>`. The file is used as it is, so the shell cannot change it. It must be UTF-8. A commit
that declares another encoding is refused, and so is text that a gathered commit would
misread.

To change the messages that are there, name the commits and say how.

```sh
klarch history reword <commit> <commit> --replace 'importer' 'reader'
klarch history reword <commit> <commit> --filter 'sed "s/importers*/reader/g"'
```

`--replace` looks for the text as you typed it, and refuses unless each message contains it exactly once. You
can repeat it. `--filter` runs a command with `sh -c` for each commit. It reads the message from its input, and
what it prints is the new message, byte for byte. `GIT_COMMIT` holds the commit. The command runs for the plan and again
with `--apply`. If it fails for one commit, nothing changes.

The shell runs what stands between backticks, except in single quotes. Those are enough for `--replace`. The command of
`--filter` then goes through a second shell, which does the same again: in the example above it would run a word in
backticks, since `sed` has its script in double quotes. Put such a script in a file, as in `--filter 'sed -f edit.sed'`,
or the whole message in one and use `--message-for`.

`reword` leaves uncommitted work alone.

`squash-scattered` puts the gathered commit where the oldest of them was, or where `--anchor` says. It joins
their messages, oldest first, unless you give `--message-file` or `--keep-anchor-message`. The author of that
one commit stays, and the plan names any other. To credit them, add a `Co-authored-by` line to the message.

If you gather the commit that adds a file with the one that deletes it, among others, no commit holds that file afterwards. The plan of `squash-scattered` says so with
`in no commit afterwards`. Leave such commits out if someone should still find the file, such as a retired plan.

`move-commits --after` also accepts the commit the branch starts from, which puts the moved
commits first.

### Split code from records

```sh
klarch history split-by-path --group 'records=*.md'
```

Each commit that changes Markdown and something else becomes two. The first keeps its message and holds what no group matches. The second has
the same message with `(records)` at the end of the subject, which for Git is the whole first paragraph. Name commits to split only those. The author and the dates stay.

A pattern is a pathspec of Git, from the top of the repository, and `*.md` matches at any depth. Put it in quotes. Give `--group` again for another
group, or with the same name for another pattern, such as `--group 'records=:(exclude)src'` to leave out what lies in `src`. A file
that two groups match is refused.

Fold `fixup!` commits before you split. For each group, the output has a line with the ids of the commits that hold that group alone, `commits of records:`. The ids of the plan are
those that `--apply` writes. Use `--apply`, and pass them on to gather the records in one commit.

```sh
klarch history squash-scattered --anchor newest --message-file <file> <ids>
```

It stands where the newest of them was. If a commit of code follows, `move-commits` can put it last.

Those ids include commits that archive a discussion or retire a plan. Give such files a group of their own, and gather only the ids of `records`.

```sh
klarch history split-by-path \
  --group 'records=*.md' --group 'records=:(exclude)docs/work' --group 'records=:(exclude).knowledge-architect/history' \
  --group 'kept=docs/work' --group 'kept=.knowledge-architect/history'
```

An issue that the branch opened and closed is still among the `records`. The plan of `squash-scattered` names it, and you decide whether someone will look for it.

If the old and the new name of a moved file end up in different commits, Git no longer sees the move, and the plan says so with
`history cut`.

### Remove a file from the past

A file added by mistake stays in the history after you delete it. Delete it, commit that, and run the prune.

```sh
git rm big.bin && git commit -m 'Remove the sample file'
klarch history prune-dead-paths big.bin            # the plan
klarch history prune-dead-paths big.bin --apply
```

To clean up a whole branch, give no path. It then takes every file that the branch added and deleted again. A path can be a directory or a pattern of Git, and `':(exclude)src'` spares
what lies in `src`. The plan gives the size of each file and the commit that added it.

**Read that list before `--apply`.** It can hold source files that someone wrote and later replaced. Without them, the commits in between may not build, and a commit can lose the work that its message describes.

A commit that did nothing else is dropped with its
message, and the plan names it. `list-large-paths` shows which large files are `dead`. These stay, and the plan gives the reason.

- A file that was moved and is still at HEAD under another name. A copy counts as a move only if the commit that made it changed the original too. Otherwise the
  prune can take the original, and `git log --follow` then ends at the copy.
- In a project with a manifest, working documents, archived discussions and issues. Run it from inside the project, since it does not look for a manifest in directories below.
- What the manifest names.

```toml
[history]
keep = ["samples/", "*.reference.bin"]   # patterns of Git, from the directory of the manifest
```

To remove one of these too, name the exact path of the file. The backup still holds the content until you drop it, and so does any other branch or tag on the old commits, here or on a remote.

### When files change

`split-by-path` and `prune-dead-paths` leave the files at HEAD as they are, so uncommitted work can stay. They do not write generated files again in the commits.

`move-commits` and `squash-scattered` need a clean tree, and refuse to run while
`GIT_INDEX_FILE` is set. They run none of the project's hooks and bring your files
to the new branch at the end. In a project with a manifest they write the generated files of each new commit
again, so those cause no conflict.

They stop and move nothing in these cases.

- Two changes conflict in a file that is not generated.
- A commit would no longer change anything.
- Reordering or folding would change the files at HEAD.
- An ignored file stands where the new branch has a tracked one.
- The new branch changes a file that you marked `assume-unchanged` or `skip-worktree`, unless a sparse checkout
  leaves it out.

The text these commands print may change in any release
with no changelog entry, per `design@knowledge-architect@printed-output-internal-unless-named`.

## What to respect

**An item is public only through the facade**: `path@cli@src/lib.rs`, the module `cli` and the re-exports of
the checker's library, per `design@knowledge-architect@api-facade`. The module `klarch` is public for our own
program and tests alone. Read `register@cli@design` before changing how the
command line works.
