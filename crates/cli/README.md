# The command line of knowledge-architect

The binary `klarch` and its library, the package `knowledge-architect`: the tools of knowledge-architect as one
program, those whose result needs the project's build or tests apart, parsed here, and the API a binary that registers an extension is written against. A project that runs them
names this package alone of those that make up the program. What the checks hold a project's documents to is
`path@check@README.md`, which also states what the tool needs of git, 2.38 or newer, and how `check` and `commits`
behave; `history move-commits` and `history squash-scattered` need git 2.40, as `path@history@README.md` says. A command's logic is the crate that holds it: `check`, `query`, `transcript`, `create`, `worktree-pool` or `history`.

**`klarch`, and a binary per set of extensions.** `klarch` runs every command below with no extension
registered. A binary that registers extensions runs the same commands unchanged, and its extensions'
own commands beside them, per `design@cli@the-commands-are-a-library-module`.
Pass the parsed command and extensions to `cli::Embedding::dispatch`.
Set `prefix` to the arguments before the klarch command in the binary
itself. Use `&[]` for a standalone executable or `&["klarch"]` for the
generated maintenance binary. See the compiled example in `path@cli@src/lib.rs`.

Dispatch handles MCP startup, initialization before project discovery
and history outside a project. Extensions must reserve stdout for MCP
and resolve anew for each request. Over a manifest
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
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.
The Git history commands also work without adopting the workflow.

```sh
cargo klarch journal list              inspect the current session's observations
cargo klarch operation list            discover investigations on Linux
cargo klarch migration [--staged]      inventory compatibility uses during migration
cargo klarch migration registers [--apply]  preview or remove verified old register indexes
cargo klarch mcp                       serve the workflow over stdio
cargo klarch check                     every check, over one walk, in four phases
cargo klarch check --fix               apply the admitted safe fixes, list each, then every check
cargo klarch check --staged            every check, over the tree git's index would commit
cargo klarch show <kind>@<anchor>@<id> one recorded entry, and every reference to it
                  [--without-supplement]
                                       an issue entry up to its `## Supplement`
cargo klarch show <register or area> --tag <tag> [--bodies]
                                       the design headings marked as warnings or implementation gaps
cargo klarch id <id>…                  whether each id is free, or every entity defined under it
cargo klarch issues [anchor] [--kind k] [--group g] [text …]
                                       every issue entry, one row each
cargo klarch tripwires [anchor] [--guarding <ref>] [text …]
                                       legacy tripwire entries and what each guards
cargo klarch generate                     refresh the handbook, changelog and extension outputs
cargo klarch generate --staged            stage the generated files the tree git's index would commit needs
cargo klarch model                     every observation the walk produced
cargo klarch anchors                   every anchor, its kind, its path and each register's home
cargo klarch changelog <package> --from <version> [--to <version>] [--package <name>]…
                                       the changelogs of the project's dependencies over a range of versions
cargo klarch commits [<range>] [--base <rev>]
                                       judge every commit in the range, or HEAD alone, message and tree, against its own tree
cargo klarch setup [--handbook] [--migrate] [--apply]  preview adoption or apply it explicitly
klarch init [PATH] [--name n] [--component DIR DESCRIPTION]… [--docs-only] [--vcs git|none] [--command c]
                                       create a project, overwriting no hand-written file
cargo klarch new-component DIR --description TEXT
                                       add a Component: its manifest line, its documents and homes
cargo klarch partition REGISTER [--anchor NAME] [--heading TEXT] [--partitions N] [--bodies]
                                       inspect register inventories without dispatch
cargo klarch transcript list [--branch b] [--containing t] [--since d] [--before d]
                         [--limit n|all] [--agent-runs] [--all-projects]
                                       local Claude Code and Codex sessions in the project
cargo klarch transcript show <session> [--from t | --from-line n] [--to t | --to-line n]
                         [--subagents] [--tools] [--conversation] [--full]
                         [--all-projects] [--redact]
                                       one session's lines, each labelled by what the harness recorded
cargo klarch transcript search <regex> [--role r]… [--tool n] [--tools] [--branch b] [--since d]
                         [--subagents] [--all-projects]
                                       every line whose text matches
cargo klarch worktree take --agent <name>[=<kind>]… [--at <commit>] [--json]
                                       lease one slot per agent at one commit, and print each slot, target, scratch, job count;
                                       a reused slot's contents are discarded, its target kept
cargo klarch worktree release <take id> [<slot>…]
                                       end the leases of that take, or of the named slots of it; the next take or prune
                                       discards everything in a released slot
cargo klarch worktree release --force <slot>…
                                       end the named slots' leases, whatever take holds them; the owner's
cargo klarch worktree list [--json]    each slot, its lease and last use, and each take directory
cargo klarch worktree prune --unused-for <days>
                                       remove the free slots and take directories unused that long; the owner's
cargo klarch worktree feature <branch> [--at <commit>]
                                       make a feature worktree on a new branch, and print its path, then its branch and commit
klarch history list-large-paths [--min-bytes <size>] [--base <rev>]
                                       the blobs the branch adds at or above a size, each path alive or dead at HEAD
klarch history reword --message-for <commit> <file>… [--base <rev>] [--apply]
klarch history reword <commit> --message-file <file> [--base <rev>] [--apply]
                                       replace the messages of commits of the branch, every tree kept
klarch history backups [--older-than <n>d] [--drop <ref>…] [--apply]
                                       the backup refs a rewrite left; drop those another ref holds
klarch history move-commits <commit>… --after <rev> [--base <rev>] [--apply]
klarch history move-commits --onto <rev> [--base <rev>] [--apply]
                                       move commits of the branch after a destination, or the branch onto a new base
klarch history squash-scattered <commit>… [--anchor oldest|newest|<commit>]
                               [--message-file <file> | --keep-anchor-message] [--base <rev>] [--apply]
klarch history squash-scattered --fixups [--base <rev>] [--apply]
                                       gather commits of the branch into one, or fold each fixup! commit into its target
cargo klarch --version                 the version of the checker that runs
```

## Exit codes

Three, per `design@cli@exit-code-ladder`, and the third is what makes the other two mean anything.

| code | meaning | where it comes from |
| ---- | ------- | ------------------- |
| `0` | the command ran and its subject is in order | a clean check, a matching query, a successful write or an operation status returned to the caller |
| `1` | the command ran and returned a negative answer | findings, an absent entry, a taken identifier or a failure after writing started |
| `2` | the command could not run | invalid arguments, wrong pin or checkout, missing inputs, an unsafe destination detected before writing or failed output |

**A caller scripting against a run reads the exit code; a person reads the last line.** Arguments
are refused before the project is located, so `--help` answers from anywhere and a mistyped
invocation costs no walk.

## `show`, `issues` and `tripwires`

These commands explore the record. If the record may be broken, run `check` first
and repair the reported problems. An unreadable source can silently disappear from
a reference list. Even a passing check leaves the grounds of each claim to the reader.

**`show <kind>@<anchor>@<id>`** prints one entry and its incoming references
with `file:line` locations. For design and grounding subjects, principles and assumptions,
declared applications appear separately with the source identity and any explanation.
Other references can still lead to dependencies.

- a file register's entry is printed **whole**, frontmatter included;
- a heading register's entry is printed as **its section** — the heading through to the next
  heading at the same level or shallower;
- `path@<anchor>@<path>` prints the walked document's text, or says the path is outside the walk;
  its inbound list includes the `planned` citations of the same path.
- `planned@<anchor>@<path>` says whether the tree's listing holds the target yet, and lists the
  plans that cite it, with or without the trailing slash; one the check refuses resolves to nothing.
- `register@<anchor>@<register>` lists entries in that home, with their sources,
  groups and declared metadata where applicable. For instance, try
  `klarch show register@plans@plan` or `klarch show register@goal`. A missing title,
  slug or metadata value is marked. Multiple rows can share an identifier during
  editing. Use their source locations to distinguish them.
- `klarch show 'register@*@design'` gives a path and count per component.
  Replace the wildcard with a component name to see its entries.

**`show --without-supplement <ref>`** prints an issue entry up to its `## Supplement`, then one line
in its place: the words it omits, every reference they hold, and the command that prints the entry
whole. An entry with no supplement, and an entry reached by its path, print whole.

A lookup of a design or grounding subject, a leaf area, a principle or an assumption ends with
the limits of its direct premises. These are the applicability headings of a finding and
the implementation gaps of a design. Open the premise to judge whether they affect the argument.

**`show <scope> --tag <tag>`** lists the design headings carrying `warning` or
`implementation-gap`, each under its subject's citation and with the headings around it.

| To look in | Try |
| --- | --- |
| Every component | `klarch show 'register@*@design' --tag implementation-gap` |
| One component | `klarch show register@<component>@design --tag warning` |
| One area, with each match whole | `klarch show design-area@<component>@<path> --tag warning --bodies` |

An area includes the areas nested in it. `--bodies` adds each matching subject whole, once, with
its introductions. No match exits 1, and cannot establish that nothing is missing. Another kind
of reference or a selected register that needs repair is refused with exit 2.

**The two failures are different questions**: an argument that is not reference-shaped is exit 2
with the grammar named, and a reference the grammar accepts that names nothing is exit 1.

**`issues [anchor] [--kind k] [--group g] [text …]`** prints one row per issue entry — kind,
anchor, id, title, last change — sorted by kind then id. With legacy records enabled,
**`tripwires [anchor] [--guarding <ref>]
[text …]`** prints one row per tripwire entry — anchor, id, title, and every reference the
entry carries to what it guards — sorted by anchor then id. What a tripwire guards is an entry of
any register but `issue`, `tripwire` and `rejected`: a decision, a goal, or an entry of a register
the manifest declares, per `design@query@tripwire-guards-no-rejected-entry`. For both, the
text keeps the rows whose id or title contains it, case-insensitively, and **no row is exit 1**.

**The first positional argument is an anchor when something declares that name**, and text
otherwise, which is what lets one positional list mean both. A search for a word that is also an
anchor name is written with the anchor before it.

**The last-change column is git's**, taken in one `git log` for every issue instance at once. An
entry with no commit shows `uncommitted`; where git cannot answer the column shows `-`.
A date never enters a generated file, per `design@check@generated-files-are-pure` — it is printed
here and nowhere else.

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
`cargo klarch show register@plans@plan` to list plans or
`cargo klarch show register@<component>@issue` to list issues.

Use `cargo klarch migration registers` to preview retired paths. Update
links and repeat with `--apply` to remove clean committed listings.
Their contents remain in Git. Inspect any local changes before removing
the remaining files. The command leaves the Git index untouched.

To inspect currency without writing, run `cargo klarch check`. Its
`generated` check names the first differing line. A file that differs only
in line endings is current there, and `generate` rewrites it.
See `design@check@index-takes-no-dry-run` for the distinction.

**`generate --staged` writes into git's index instead, for a commit of part of the working tree**,
per `design@check@index-staged-write`.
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

To retire an older installation, preview `setup --handbook --migrate` in an exclusive
checkout. Inspect the files listed and repeat with `--apply`. The command
preserves project prose, replaces an exact opening primer import in CLAUDE.md
with `@AGENTS.md` and moves verified copies to the printed recovery directory.
It recognises the 0.12.0 and final development suites with the declared command.
For a different version or edited files, compare with the original release,
preserve project additions and move the old files aside yourself before retrying.
Inspect other harness configuration and scoped instructions separately.

At the principal checkout root migration also moves ignored CLAUDE.local.md
to .knowledge-architect/local.md. A linked checkout leaves this step to the
principal checkout. Never stage machine data or recovery files. Inspect the
diff, stage the intended changes, verify discovery and repeat the preview.

Set the worker selection independently of instruction discovery and transcript access.
Each worker launch is paid. A worker runs shell commands, writes to its
scratch directory and its leased pool slot, builds into the slot's target
and can read whatever the host lets its process read. The harness flags
give no containment: provide the isolation that access needs on the host.
The Linux supervisor monitors a user scope for each attempt. A process
outside that scope can outlive it. Check the host when unsure.

A released pool slot holds no durable work. The next take or an
age-eligible prune discards its edits, staging, detached commits, mutation
records and untracked or ignored files, keeping only its target directory
as a build cache. Keep findings in reports or the take's scratch and project
work on a branch. Before upgrading to a binary that reclaims slots this way,
move valuable slot work to a branch and warn every user of the clone,
including callers of older binaries. A lease from an older binary protects
its slot only until it ends.

The list also selects the harnesses that get an agent definition for each
role. `generate` removes the definitions of a harness you drop.

```toml
[agents]
harness = ["claude"]   # the default when the table is absent
# harness = ["codex"]  # Codex workers only, no Claude files
# harness = ["claude", "codex"]  # either client or both
# harness = []         # no worker launches and no definitions
```

Every selection needs the same root instructions. The empty list disables
worker execution. For new projects use init below. For an existing pinned
binary, use the adoption preview above. After adoption consult the setup
reference linked from AGENTS.md.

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
   checkout in each selected client. Keep recovery material until the owner
   has reconciled any remaining differences.

## `init` and `new-component`

**`init` creates a project before the first agent session.** Install the
binary with `cargo install --locked knowledge-architect` and use the version
it pins in the new manifest. Like `cargo init`, per `design@create@init-follows-cargo-init`, it takes a PATH, `.` by default, created when missing,
names the project after its basename unless `--name` is given, and asks nothing:

```sh
klarch init my-project              # new Rust workspace with maintenance tools
klarch init . --docs-only --component crates/check "Check records" --component tools/xtask "Run maintenance commands"
```

Supply PATH explicitly with `--component`, even for the current
directory. This prevents an old invocation ending in a project path
from silently consuming that path as a description.

- **Project prose is preserved** under `design@create@init-keeps-existing-files`.
  Existing AGENTS.md prose moves to .knowledge-architect/handbook-src/introduction.md
  for the main session. Move context and standards that workers also need
  to project.md beside it. Inspect the root page.
  Ambiguous markers require reconciliation before a retry. Harness files
  and existing record homes stay intact. A knowledge-architect manifest above PATH does not refuse
  it: a project nested in another is legal, and the run notes that the outer project walks it
  unless its `[walk] exclude` names it. A run stopped after its first write, such as by a stdout
  closed early, which exits 2 as every command does, is completed by `check --fix`.
- **Git, as `cargo init` does, with one guard**, per `design@create@init-runs-git-init`. Inside a
  git worktree no repository is created unless `--vcs git` asks for one, which the outer
  project's check then reports as a nested repository until an ignore rule or `[walk] skip-dirs`
  names it; outside every worktree a new or empty directory gets one. A directory there that already holds
  files is refused unless `--vcs git` or `--vcs none` decides, since an accidental run would leave
  its files untracked beside the project's, where `git clean` deletes both. Git is asked about
  PATH before anything is written, so a git that cannot answer, such as one refusing a repository
  owned by another user, refuses the run, and so does `GIT_INDEX_FILE` set, through which git
  would stage the new project into an index no commit of it records.
- **It ends as `check --fix` does** after writing the documents. Outside
  Git, `--vcs none` stops before generating indexes or running the checks.
- **Every project carries three anchored ignore rules** in the root
  .gitignore. Keep /.knowledge-architect/worktrees/,
  /.knowledge-architect/state/ and /.knowledge-architect/local.md.
  In a nested project also protect these paths at the repository root.
  Keep .knowledge-architect/methodology.toml visible to Git.
- **The documents start without entries.** Supply the project's goals with
  the owner. Declare shared premises and principles in the design
  subjects that explain them. Edit those subjects to update the generated
  reading copies. For the goals register, an existing directory receives
  a README.md if needed. Inspect any existing material before
  adopting it. Check that the enabled harnesses discover the root instructions.
  A CLAUDE.md keeps Claude Code from reading AGENTS.md unless it imports it,
  as migration arranges. Prefer moving its content to the handbook sources
  and removing it, as the setup reference explains. Check for
  AGENTS.override.md in Codex and verify that the introduction fits the
  configured project instruction budget.
- **New repositories** start on `main`. Inspect the files and make the
  first commit before creating a feature worktree. Existing repositories
  keep their branch names.
- **`--docs-only`** omits the Rust scaffold. Use it when a Cargo.toml
  exists at or above PATH. Integrate the maintenance tools separately.
- **The default Rust scaffold** adds a virtual workspace, the maintenance crate
  `xtask/`, pinned to this version, and the cargo aliases, declares `cargo klarch` as the command,
  uses local `main` as the gates base, and makes `.gitignore` ignore `/target` the same way, a line `/target`, `/target/`, `target` or
  `target/` deciding outside a repository. It writes no CI workflow, per `design@create@init-writes-no-ci-workflow`. Its refusals
  and their reasons are `design@create@rust-scaffold`, and a Component at or under `target`, which
  that rule would keep out of the walk, is refused as an ignored Component is, per
  `design@create@init-asks-no-confirmation`.

**`new-component DIR --description TEXT` adds a component**. It appends the directory and its purpose to
`[project] components`, keeping every other byte of the manifest, comments included, per
`design@create@component-manifest-edit`, then writes
the Component's documents and register homes, and ends as `init` does. A manifest written with
`\r\n` line breaks keeps them. It runs behind the gate of
the first three phases, so over a tree they find incomplete it refuses, writing nothing. A
register declared `opt-in` is not guessed: name the Component in its `components`, and the check
reports the home. The new component changes the project map in AGENTS.md. With staged changes,
the working tree and index can need different editions. If generation stops
after creating the component, use `generate` for the working tree or
`generate --staged` for the staged tree, then check the corresponding tree.

## `model`

Every observation the walk and the scanner produced, one per line, as `file`, `line`, `kind`,
`value`, tab-separated on stdout; the document and observation counts go to stderr, so redirecting
stdout gives a file that is only observations.

## `anchors`

Every anchor of the project, as `check` builds them: the Components and the locations the
manifest declares, then `plans` and each plan directory.
Each line gives an anchor's name, kind and path. Under each anchor
the inventory gives its register homes. A plan's named items live in
the plan's documents, so it has no separate home to list. The output is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`.

## `changelog`

**`changelog <package> --from <version> [--to <version>] [--package <name>]…`** prints the
changelogs of packages the project depends on, read from the sources cargo fetched, over the
versions above `--from`, up to `--to` included where it is given; `Next release` is never printed.
The pin move in setup guidance runs it, after the pin's edit and `cargo fetch`:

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
  `design@query@changelog-places-each-crate-by-its-own-preamble`.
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

## Independent investigations on Linux

Use a project with an enabled harness, ignored
`target/`, state and worktree directories, and a working systemd user
manager. Workers can run commands and edit their disposable checkouts.
Provide any required isolation on the host.

Preview one worker per task. For example, run

```sh
cargo klarch operation start --purpose search --worker claude \
  --summary 'Investigate the import path' --role investigator \
  --instructions 'Locate the relevant code and cite files and lines.' \
  --task 'Where are inputs validated?' --task 'What happens on interruption?'
```

Add `--launch` to authorize paid dispatch. Use the full commit IDs from
the preview to keep the revisions fixed. Each launch creates a separate
operation. After losing the response, use `operation list` or
`operation list --all` before attempting another launch.

- `operation wait ID` returns on completion, intervention or timeout.
  Add `--after REVISION` for partial progress. Leaving a wait keeps the workers running.
- `operation show ID` reads the exchanges and identifies their conversations and positions.
  Read the report and the execution diagnostics separately.
- `operation continue ID CONVERSATION POSITION --message TEXT` authorizes
  a paid follow-up. Supply `--subject` and `--base` to change the revisions.
- `operation recover ID` can dispatch paid workers still queued.
  `operation cancel ID` requests that running workers stop.
- `operation capacity N` changes the shared clone limit. Supply
  `--parallel N` on start to limit one investigation further.

MCP offers these actions under names such as `operation_start` and
`operation_show` through the embedded dispatcher. Follow `next` with
`operation_page` before requesting a different operation result.

Use `--role correctness` without `--instructions` for the committed correctness
brief at the selected subject. Project roles have names such as `project/expert`.
A review can name a subject without a comparison. Use `--base` to compare.
A changed role is supplied again when continuing at another revision.

Select a single task with `--register design` and optionally `--anchor`,
`--heading` and `--partitions` to distribute portions of the invoking tree.
The worker checks out the selected commit. It receives the inventory and
collection from the invoking tree separately. Pass the preview's digest
with `--expect` to refuse changed assignments. Use `--classify` only when
an answer per entry is useful. Workers can check a draft in scratch.
Coverage of every heading says nothing about the quality of the answer.

Use `--material FILE` on start to supply a local file. On continuation,
`--carry NAME` copies a supplement and `--carry-input NAME` keeps a
previous input. Give a self-contained request with `--replace` when a
new conversation must take over. Check `operation show` for diagnostics,
recorded gaps and leases. Do not release a slot while workers can use it.

## Local evidence and MCP

Use `journal list --kind worker` for assignments, reported gaps, exits and
report identifiers. Read the original with `journal show ID`. Use
`journal transcript --conversation` to read owner and agent exchanges.
Omit the flag for context and uncertain attributions. Select native lines
with `--from` and `--to`. Include a tool interaction with `--tool ID`.
A reviewer can request `--latest` to look beyond the dispatch boundary.
See `path@journal@README.md` for scope and historical selections.

Use the project's pinned command. Start a local stdio server with
`cargo klarch mcp` from the intended checkout if that is the project's
alias. Use the same binary and working directory for direct commands.
The server speaks MCP 2025-11-25. Initialize the session, send
`notifications/initialized`, then use the MCP methods tools/list and tools/call.
Use a new request id for every call. Keep each UTF-8 message on one
line of at most 1 MiB before the newline. Only protocol messages go to
stdout. Close stdin to end the session. A running operation can finish
after disconnection. Inspect its evidence before starting new work.

Test startup with `journal_list` before dispatch. A client
may require permission even for these reads. For example, noninteractive
Codex 0.177.4 blocked on MCP approval in a clean configuration. Configure
these tools under the client’s [per-tool approval settings](https://developers.openai.com/codex/config-reference/)
or use direct commands. No session-wide approval change is required.

Before launching workers confirm the root build directory is ignored
under the selected commit. Plain init leaves that choice to the project.
The pool requires coverage of /target/ even in a project with no Rust
scaffold. Check for project data there before adding the rule. A refusal
can leave a saved operation. Inspect its ID before recovering.

Use the version 2 envelope in structuredContent or its text fallback.
A blocked result includes the diagnostic. A successful response can
report a failed worker. Follow `next` with `journal_page` or
`operation_page` and the supplied cursor before another result of that
group replaces the saved one. A page request never launches a worker.

## `id`

**`id <id>…`** answers, for each argument in order: `free` where nothing defines it; every entity
the project defines under it, one per line, as the reference `show` takes, of every kind and every
anchor; or `not an id` where it is outside the grammar `[a-z0-9]+(-[a-z0-9]+)+`. Which collision
matters is the reader's rule: a new design entry's slug, for instance, collides only with a design
or a `rejected` entry of its Component. It refuses an incomplete model, as a writer
does, since an entity an unread file defines would read as free.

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
extracting a discussion. A gap in the header means a negative result
can be incomplete.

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
  `<session>` is a handle or a prefix of a `sessionId` that names one session. `--from` starts at a
  text the owner typed, `--from-line <n>` at the first kept line of the session's own file numbered `n` or
  above, such as the agent's line where a piece of work begins; `--to` ends after the first line the
  owner typed, after the first line printed, that holds a text, so `--from` and `--to` with the same
  words end at the next line that holds them, and `--to-line <n>` after the last kept line numbered
  `n` or below; `--subagents` adds each subagent's lines, after the session's end, `--tools` the tool calls and their
  results, and `--full` an injected or a tool text whole, which otherwise prints its first 5 lines
  beyond 40. `--conversation` leaves out what the harness or another agent inserted and ends with a
  count of each kind and of the tool lines. Lines of uncertain author stay. A plan put to the
  owner for approval, and their refusal of a tool call, are tool lines. A subagent's lines are numbered with its id, as `<id> L<n>`. `--redact` replaces the
  machine's private data, as the paragraph on `show --redact` below says.
- **`search <regex>`** prints each line whose text matches, as the line of the text where the match
  starts, with `--role` keeping one role, `tool` keeping the tool lines, `--tool <name>` one tool's
  calls and their results,
  `--tools` every tool line, and `--subagents` the subagents' lines too; `--branch` and `--since`
  keep the sessions `list` keeps with them.

**Every line is labelled by what the harness recorded of it, never by a substring of its text.** The owner's words are the lines
labelled `owner`, `owner-queued` (typed while the session was busy), `owner-answer` (an answer to a
question tool) and `owner-command` (a command such as `/clear`); `owner-interrupt` is the owner's
interrupt of a turn and `owner-shell` a shell command the owner ran with the `!` prefix; `injected`
lines are what the harness or another agent delivered, with their kind, the command's output and a
fork's inherited context included; `agent` is the session's own text, `dispatch` the text a subagent
received, `tool` a tool call or its result. A message line no field places is labelled by its text
only where the harness writes that text whole, as an interrupt's, or writes a tag first, as a shell
command's or a command's such as `/compact`; a recognised top-level SDK prompt
(`claude -p`) is `unattributed` even if it quotes such text. Other unplaced prompts
are `dispatch` in a subagent file and `unlabelled` elsewhere.

With `--json`, tool rows in `show` and `search` carry `tool_id` and
`direction` (`call` or `result`). A result's `is_error` is null when
the transcript gives no flag. A call alone leaves the outcome unknown.

**The format is the harness's own, which it documents as internal and liable to change between
versions.** The command never fails on what it does not know: its header names, before the rows,
every line type and every value it does not recognise, with its count and its first file and line,
the count of lines it could not label, every line that is no JSON, and every file a run over one
project leaves out because its first chain line holds no `cwd`. Each is a gap of this command, to
report as a finding on the checker in the retrospective. The header names omissions in the selected
sessions even when tools are hidden. It gives the location, a count of
omitted characters or the size of the original output, and any path to
the saved result. The command never opens that file. A possible cut
means the output might simply quote a marker.

**`show --redact` replaces the machine's private data in everything it prints**, the header, the
lines, the subagents and the refusal messages, in text and in `--json`, by these rows, in this
order, so that no row rewrites what an earlier one wrote, per
`design@transcript@show-redacts-private-data` and
`design@transcript@email-then-terms-then-hostname`:

| # | what | written |
| --- | --- | --- |
| 1 | the project root, main checkout and verified live linked worktrees, even with `--all-projects`, as written, resolved and encoded (each character outside ASCII letters and digits becomes `-`) | `<project>` |
| 2 | under `paths-outside-project = true` alone: every path of at least two components, opening at `/`, `~/` or a drive at the start of a token or after a quote, a backtick or an opening bracket, still there after the plain form of row 1; it applies before the encoded form of row 1, so a path into the transcript directory is written whole | `<outside the project>` |
| 3 | the home directory, `HOME`, or `USERPROFILE` on Windows where `HOME` is unset or empty, as written, resolved and encoded | `~` |
| 4 | another user's home, `/home/<x>/`, `/Users/<x>/`, `C:\Users\<x>\` | `<home>/`, `<home>\` |
| 5 | the user name, `USER`, `USERNAME` on Windows, or the home's last component, as a whole path segment alone, the last segment of a path included, never in prose | `<user>` |
| 6 | an e-mail address, its letters and digits those of any script, unless its run of characters with no whitespace holds a second `@`, as a reference `path@<anchor>@<file>` does | `<email>` |
| 7 | each term of `redact.toml`, literal, case-insensitive | `<redacted>` |
| 8 | the hostname, its full name and its first label, a whole word, case-sensitive | `<host>` |

Row 1 includes checkout aliases below an absolute `TMPDIR`, the Windows
temporary directory or Unix `/var` and `/tmp` when their resolved paths
contain the checkout. Other spellings may need explicit redaction terms.

A root or a home, and another user's home, match only where a path segment starts and ends: the
character before must not continue a segment, an ASCII letter or digit, `-`, `_` or `.`, so
`/mnt/backup/home/alice` is not rewritten as a home `/home/alice`, while `PATH=/home/bob/bin` is;
and the character after must end it, so `/home/alice` does not rewrite `/home/alicex`. Its last
line counts the replacements of each row, as
`# redacted: project <n>, outside the project <n>, home <n>, other homes <n>, user <n>, email <n>, terms <n>, host <n>`,
or the object `{"redacted": {...}}` in `--json`, so a reader sees a replacement that should not
have happened. `--from` and `--to` match the text before the redaction. A commit SHA, a token and a
credential are never replaced: read the output whole before committing it.

The user-level file `redact.toml` sits in `$XDG_CONFIG_HOME/knowledge-architect/`, or in
`~/.config/knowledge-architect/` where `XDG_CONFIG_HOME` is unset, empty or relative, on Linux and
macOS, and in `%APPDATA%\knowledge-architect\` on Windows. It is read under `--redact` alone, and a missing
file holds no terms and leaves the opt-in off. Both keys are optional:

```toml
terms = ["<a term>", "<another term>"]   # each occurrence, whatever its case, prints <redacted>
paths-outside-project = true             # every path outside the project prints <outside the project>
```

A key this version does not know is skipped, and named by a header line before the request to report
what the header does not recognise. A file that is no TOML, a key of the wrong type, and a term empty
or of whitespace alone are refused with exit 2, before anything is printed; so is a home directory
that is unset or empty, or on Windows an unset or empty `APPDATA`.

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

New working directories live under `path@agent-config@worktrees/` in the principal
checkout. Detached slots live in `slots/`, scratch directories in `scratch/` and feature
worktrees in `features/`. Slot state and take records stay under `klarch/` in Git's
common directory. Use the paths the command prints. An existing worktree can still
occupy its earlier location.

`take` leases one detached slot per agent. A slot keeps its `target/` between leases.
The project's ignore files or the clone's `.git/info/exclude` must ignore `target/`.
The command prints the take id, then each agent's slot, path, target directory to export
as `CARGO_TARGET_DIR`, scratch directory and job count to export as `CARGO_BUILD_JOBS`.
With `--json` it prints one object,
`{"take", "commit", "slots": [{"agent", "kind", "slot", "path", "target", "scratch", "jobs"}]}`.
Warnings go to stderr.

`release` ends leases and leaves scratch files in place. **Only the owner decides to
run `release --force` or `prune`.** The first can free a slot while its holder still
runs. The second can delete the only copy of a report.

`feature <branch>` creates a new branch at `--at` or HEAD. The directory name replaces
each `/` of the branch with `+`. The command prints its absolute path alone on the first
line, then `branch <branch> at commit <sha>`. See `path@worktree-pool@README.md` for
the behavior of each verb.

## `history`

The commands over the history of the git repository the working directory is in, every path named from its top level as
git names it. **`history` also runs where no manifest of the repository is found**, no manifest at or above the working
directory, or one above the top level of its git work tree, which is another repository's, as a project's manifest is
over a repository of its own nested in its directory: there, a binary built from another checkout is refused over the
work tree's top level, and the base comes from `--base` alone; where a manifest at or below the top level is found,
`history` meets the refusals every command meets. Every command refuses to run while `GIT_INDEX_FILE` is set. The range is
`merge-base(<base>, HEAD)..HEAD`, the base a revision: `--base`, or else the manifest's `[project] base`.

`list-large-paths` prints the range, then each blob the range writes at or above `--min-bytes`, 512 KiB by default, a
number of bytes or one with a K, M or G suffix for KiB, MiB or GiB: its id and size, each path it is added under, `alive`
where HEAD's tree holds a file at the path and `dead` otherwise, and under each path the commits that write it there. It
writes nothing.

`reword` replaces the message of each commit named, read byte for byte from its file, every tree kept: by
`--message-for <commit> <file>`, repeated, or by one `<commit>` with `--message-file <file>`. The file is in UTF-8: a
message that is not valid UTF-8 is refused, exit 1, as is a commit whose `encoding` header names another encoding. It admits uncommitted
changes in the index and the working tree, and touches neither. Without `--apply` it prints its plan, the base, and where
the base is a remote-tracking ref when that ref last moved, each commit of the range, each signature a rewrite drops and
each note left on an old commit, then whether `--apply` would succeed, and writes nothing. With `--apply` it writes the
new commits, verifies that each keeps its tree, author, committer and encoding and that only the named messages changed, keeps the
old head in a backup ref, `refs/klarch-history/reword/<branch>/<UTC YYYYMMDDTHHMMSSZ>`, a name that exists taking the
suffix `-<n>`, then moves the branch by compare-and-swap, and prints the backup ref and the `git update-ref` command that
undoes the move, each argument quoted for a POSIX shell.

`backups` lists every backup ref, each with its age and whether another ref holds its commits, the refs whose name, and
whose target where it is a symbolic ref, lie outside `refs/klarch-history/` and the HEAD of each worktree that is detached
or on a branch outside it and that git does not mark prunable, taken together, each commit's stored parents read whatever a grafts file says; a ref under
that prefix that is a symbolic ref, or whose object is no commit, is no backup ref: listed apart, never selected, and
refused by `--drop`. `--older-than <n>d` selects those older than n days, by the time in their
name, whose commits another ref holds; `--drop <ref>`, a full name, selects the ref it names whose commits another ref
holds, whatever its age, and refuses the whole run where the ref holds a commit no other ref holds. It drops what it
selects only with `--apply`. Deleting a backup ref that holds a commit no other ref holds is left to a hand command,
`git update-ref -d <ref>`.

`move-commits` and `squash-scattered` change trees, by the merge replay: each commit is merged onto its new parent with
`git merge-tree`, with no checkout and no hook of the project run, and they need git 2.40 or newer. `move-commits` places
the commits named right after `--after <rev>`, a commit of the range not named or the range's merge base, which puts them
first, each keeping its order in the range; `move-commits --onto <rev>` takes no commit and moves every commit of the range
onto `<rev>`, the rebase onto a moved main branch. `squash-scattered` gathers the commits named into one, which sits where
`--anchor` sat, the oldest of them by default, its message the named messages oldest first joined by one blank line,
`--message-file` or the anchor's own with `--keep-anchor-message`; `squash-scattered --fixups` folds each `fixup!`,
`amend!` and `squash!` commit of the range into its target, by git's autosquash convention. It refuses, exit 1, a
message file as `reword` does, and text that is not plain ASCII taken from a commit whose `encoding` header names another encoding
than the commit it goes into. Both refuse a dirty tree,
untracked files included, naming each path. Where a manifest of the repository is found, the generated files of each new
commit, the register indexes, the assembled changelog and every file an extension generates, are written again from the
rest of its tree, so a conflict confined to the files that commit's regeneration writes is resolved; any other conflict
stops the run. A commit the rewrite would empty is refused, and so is an ignored file at a path the new tip tracks, which
bringing the working tree along would overwrite. Each run verifies the new commits against the plan; without `--apply` it
writes objects no ref reaches and moves no ref. With `--apply` they keep the old head in a backup ref as `reword` does, move the branch, and bring the index and the working
tree to the new tip; the undo they print is two commands, the `git update-ref` that moves the branch back, then
`git read-tree -u -m <new> <old>`, which brings the index and the working tree back.

What each command does is `path@history@README.md`; the text it prints is for a reader, and may change in any release
with no changelog entry, per `design@knowledge-architect@printed-output-internal-unless-named`.

## What to respect

**An item is public only through the facade**: `path@cli@src/lib.rs`, the module `cli` and the re-exports of
the checker's library, per `design@knowledge-architect@api-facade`. Read `register@cli@design` before changing how the
command line works.
