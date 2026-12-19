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
every generated index, and in the root introduction, per `design@check@declared-command`.

**The library is for a binary that registers an extension.** Its public API, and how to write and
test an extension with it, is described at <https://docs.rs/knowledge-architect>, for each
published version. The text is the crate documentation of `path@cli@src/lib.rs`.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.
The Git history commands also work without adopting the workflow.

```sh
cargo klarch guidance --activity session   project conditions and activities
cargo klarch orient                    list Work and entry points
cargo klarch migration [--staged]      inventory compatibility uses during migration
cargo klarch guidance --purpose design main-session grounding instructions
cargo klarch ground --purpose design --work proposal.md
cargo klarch inspect WORK              read saved evidence
cargo klarch resume WORK               continue after inspection
cargo klarch mcp                       serve the workflow over stdio
cargo klarch check                     every check, over one walk, in four phases
cargo klarch check --fix               apply the admitted safe fixes, list each, then every check
cargo klarch check --staged            every check, over the tree git's index would commit
cargo klarch show <kind>@<anchor>@<id> one recorded entry, and every reference to it
                  [--without-supplement]
                                       an issue entry up to its `## Supplement`
cargo klarch id <id>…                  whether each id is free, or every entity defined under it
cargo klarch issues [anchor] [--kind k] [--group g] [text …]
                                       every issue entry, one row each
cargo klarch tripwires [anchor] [--guarding <ref>] [text …]
                                       every tripwire entry, and what each guards
cargo klarch index                     regenerate every generated index in place
cargo klarch index --staged            stage the generated files the tree git's index would commit needs
cargo klarch model                     every observation the walk produced
cargo klarch anchors                   every anchor, its kind, its path and each register's home
cargo klarch changelog <package> --from <version> [--to <version>] [--package <name>]…
                                       the changelogs of the project's dependencies over a range of versions
cargo klarch commits [<range>] [--base <rev>]
                                       judge every commit in the range, or HEAD alone, message and tree, against its own tree
cargo klarch setup [--migrate] [--apply]  preview adoption or apply it explicitly
klarch init [PATH] [--name n] [--component DIR]… [--rust] [--vcs git|none] [--command c]
                                       create a project, overwriting no hand-written file
cargo klarch new-component <DIR>       add a Component: its manifest line, its documents and homes
cargo klarch worklist --out <dir> [--work <path>]… [--subject <id>]… [--seed <ref>]…
                         [--pull-in <ref>]… [--planned <path>]… [--component <name>]…
                         [--since <commit>] [--seeds-from <spec>] [--bound <words>]
                                       the work list of a search of the selection its seeds give, one directory per agent
cargo klarch worklist --titles <dir> [--seed <ref>]… [--planned <path>]… [--component <name>]…
                         [--seeds-from <spec>]
                                       the title listing the seed review reads
cargo klarch worklist --left-out <dir> the entries a search's selection did not hold
cargo klarch worklist --verify <dir>   check the reports, and write the verdicts per subject and the commit lines
cargo klarch worklist --check <dir>/agent-<n>
                                       check one agent's report alone, writing nothing
cargo klarch transcript list [--branch b] [--containing t] [--since d] [--all-projects]
                                       local Claude Code and Codex sessions in the project
cargo klarch transcript show <session> [--from t | --from-line n] [--to t | --to-line n]
                         [--subagents] [--tools] [--full] [--all-projects] [--redact]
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
| `0` | the command ran and its subject is in order | `--version`, from any directory; `check` with no findings; `show` on a reference that resolves; `id` with every argument an id nothing defines; `issues` and `tripwires` with at least one row; `index` having written every destination, or found each already current; `index --staged` having staged every generated file whose staged bytes differed, or found each already current; every `model` run; `worklist --out` having written the work list, notices included; `worklist --verify` on complete reports; `worklist --check` on a complete report; `transcript` having printed at least one row or line; `worktree take` once every agent holds its slot; `worktree release` having ended a lease; every `worktree list` run; `worktree prune` having skipped no slot; `worktree feature` having made the worktree; `history list-large-paths` having listed at least one blob; `history reword`, `history move-commits` and `history squash-scattered` without `--apply` where `--apply` would succeed, and with it having moved the branch; `history backups` having listed, with what it selects, or with `--apply` having dropped every ref it selected, or found none to drop; `anchors` with every home it prints present; `changelog` having printed with nothing it cannot hold; `commits` with no finding, an empty range included; `setup` after preview or successful application; `init` and `new-component` having written, with the final check passing, and `init` under `--vcs none` outside a worktree, where no check runs |
| `1` | the command ran and reports a negative answer | `check` with findings, `--fix` included; `check --fix` when a write failed, or the final check could not run, after another file was already written; `setup --apply` interrupted while applying changes; `show` on a reference that resolves to nothing; `id` with an argument some entity defines, or one that is no id; `issues` or `tripwires` with no row; `anchors` with a home missing; `changelog` with a line it cannot hold, reported after the layout; `index` when a write failed after another destination was already rewritten; `commits` with a finding against a judged message or a failing tree; `worklist --verify` with a finding on a report; `worklist --check` with a finding on its report; `transcript list` or `search` finding no session or no line, `transcript show` on a session it cannot name, with a `--from` text no line the owner typed holds or a `--from-line` past the last line it keeps, with a `--to` text no line the owner typed after the first line printed holds or a `--to-line` below the first line printed, or printing no line; `worktree release` ending no lease, the slots named being free already; `worktree prune` having skipped a slot, past its age or holding no slot state, which needs a hand; `history list-large-paths` listing no blob at or above the size; `history reword` without `--apply` where `--apply` would refuse, and with it refused, no ref moved: a range that holds no commit, a merge commit in the range or a commit whose parent is not the commit before it, read from the commit's own object, a detached HEAD or a HEAD that is a symbolic ref to a ref outside `refs/heads/`, a commit named that is not in the range, a new message holding a NUL byte, empty, which is no byte but ASCII whitespace, or equal to the commit's own, a commit whose `encoding` header is not UTF-8, a new commit git's own object check refuses to write, such as one whose author line names no email; `history reword --apply` when the verification of the new commits fails, no ref moved, and when git refuses to move the branch after the backup ref was created, as for a branch that moved meanwhile, the backup ref left and named; `history move-commits` and `history squash-scattered` without `--apply` where `--apply` would refuse, and with it refused, no ref moved: a HEAD on no branch, a dirty tree, untracked files included, an untracked entry, ignored, at which bringing the working tree to the new tip would write, a merge or a root commit in the range, a commit named that is not in the range, a destination among the commits named or outside the range, an order or a base that moves nothing, a `fixup!`, `amend!` or `squash!` commit whose target comes after it or that names no commit of the range, a range with no such commit for `--fixups`, a new message that is empty or that holds a NUL byte, a conflict on a path that the commit's own regeneration does not write, a commit whose generated files cannot be written again, as one whose crate changelog holds a line the parse cannot read, a commit the rewrite would empty, and a failed verification; with `--apply` when git refuses to move the branch after the backup ref was created, the backup ref left and named, and when the index and the working tree cannot be brought to the new tip after the move, naming the backup ref and the undo; `history backups` with a `--drop` naming a backup ref that holds a commit no other ref holds, nothing dropped, naming the ref and each such commit, and with `--apply` when a drop fails after another was made, naming the ref; `init` and `new-component` having written, when the final check finds anything, cannot run, or a write failed |
| `2` | the command could not run, `anchors` included | an unknown or invalid argument, `--fix` with `--staged`, `transcript show --to` with `--to-line` and a `changelog --to` not above `--from` among them, a `show` argument that is not reference-shaped, a binary built from another checkout of the tool, which names the `cargo clean` that rebuilds it, a binary of another version than `[project] checker-version` pins, or a pin it does not confirm, or a manifest with no pin, `index` or `check --fix` refusing a destination — a symlink, or a directory that is not there — or `check --fix` refusing a partial commit's mismatch, each before its first write, `check --staged` or `index --staged` over an index that holds an unmerged path or a staged tree that cannot be read, `index --staged` refused by its gate, a destination or git's index lock, having staged nothing, `commits` on a range that does not resolve, with no range in a repository that holds no commit, and, under `[commits] refuse-branch-shas`, on a base that names no commit or that has no merge base with HEAD, no project above the working directory, no `git` on the path or a project outside a worktree, `setup` refusing a declaration, redirected path or ambiguous ownership before writing, a stdout that closes before the output was written, as `\| head` does when it exits, which ends the run silently, though not a stdout already closed when the command starts, which the Rust runtime opens on the null device before the command runs, so the run exits as it would with its output discarded, an input that cannot be read, an input an extension prepares that it cannot resolve, `init` refusing, having written nothing: anything at the manifest's path, a refused name, a DIR `--component` names in a `.git` directory, in the worktree pool or in the installer's namespace, a destination that is not a regular file or lies under one, two destinations that overlap, an `index.md` already at a generated path, a non-empty directory outside every git repository with no `--vcs`, a PATH or a Component git ignores, a PATH in a `.git` directory or under a file, `GIT_INDEX_FILE` set, a git that cannot answer, a `Cargo.toml` at or above PATH, a file `--rust` writes already there, a `.gitignore` that is a symbolic link, a directory or text that is not UTF-8, or, under `--rust`, a Component at or under `target`; `new-component` refusing, having written nothing: an incomplete model, a DIR outside the project, in a `.git` directory or in the installer's namespace, or one the manifest refuses, a destination it cannot write; `init` dispatched inside a project by a binary that skips `cli::init`; `worklist --out` refusing, having written nothing: an incomplete model, a directory inside the project or not empty, a seed that names no entry, a file of the work it cannot read, a `--since` revision git cannot resolve to one commit or a failure of git asked what changed since it or for its message, with git's reason, a `--seeds-from` path that is no plan document or is a harvested slice, a path of a file of the work or of the plan document holding a line break; or a write that failed, naming the path, the files written before it left in place; `worklist --verify` over a file of the work list it cannot read or parse, `agents.txt`, `work.txt`, the snapshot, a report or one of its lines, a snapshot cut short or lacking an entry among them, or when a removal or a write failed, writing no verdict file and no generated line unless a removal fails; `worklist --check` on a path with no last component or naming an agent `agents.txt` does not, or over a file of the work list, its report or one of its lines it cannot read or parse, writing nothing; `id` over an incomplete model; `changelog` over a root with no `Cargo.toml`, when `cargo metadata --locked --offline` fails, as over a lock file that the pin's edit left stale or a missing one, naming `cargo fetch`, or with a package or a `--package` name the resolved graph does not hold; `transcript` with no transcript directory, over a file it cannot read, or with a regular expression or a `--since` date that does not parse; `transcript show --redact` with no home directory, on Windows no `APPDATA`, or a `redact.toml` it cannot read or refuses, having printed nothing; `worktree` refusing, having written nothing: `GIT_INDEX_FILE` set, a project in no repository, a directory of the pool or a lease it cannot read before its first write; `worktree take` with an agent named twice, an `--at` that names no commit, with git's reason, or a `target/` that neither the project's ignore files nor the clone's `.git/info/exclude` ignore, naming the rule to add; `worktree take` after its first write, its leases removed and nothing deleted but a worktree git made at a new slot's path before it failed, when a slot at the commit taken leaves `target/` unignored, a new slot it made is skipped, a directory of the pool cannot be read, a file of the pool cannot be written, git cannot add a slot, or its stdout cannot be written; `worktree feature` with a name that is no valid branch name or the branch `@`, `GIT_INDEX_FILE` set, a branch or a path that exists, an `--at` that names no commit, or a `target/` no rule ignores in the worktree it runs in, having written nothing, when git refuses the worktree, with git's reason, the directory made for it removed, and when git fails after its checkout, `target/` is not ignored in the new worktree or its output cannot be written, the worktree removed, and its branch while it still points at its commit, the error naming anything a removal left; `worktree release` naming a take the pool does not hold, a slot that does not exist, or, without `--force`, a slot another take leases; `worktree prune` when a lease cannot be read, a slot state, a take directory or a take record cannot be removed, or `git worktree prune` fails, each possibly after it removed slots or take directories, which stay removed; `worktree release` when a lease file cannot be removed or a file of the pool cannot be written, after the leases it ended before, which stay ended; `history` refusing, having written nothing: `GIT_INDEX_FILE` set, a working directory in no git work tree, where no manifest of the repository is found a binary built from another checkout over the work tree's top level, where one is found the refusals of every command, a manifest that cannot be read, a `reword` that names no commit, which only a program calling the history crate can pass, no `--base` and no `[project] base`, a revision that names no commit, with git's reason, no merge base of the base and HEAD, for every command but `backups`, naming two histories with no common commit and a shallow clone, and for a shallow clone `git fetch --unshallow`, a `reword` or `squash-scattered --message-file` that cannot be read, a commit named twice, `move-commits` and `squash-scattered` under a git older than 2.40, naming the floor, `move-commits --after` with no commit named and `--onto` with one, `squash-scattered` with fewer than two commits named or an `--anchor` that is none of them, a `backups --drop` that names no backup ref, a symbolic ref or a ref whose object is no commit under `refs/klarch-history/` among them, or a git that cannot answer, which for `reword --apply` includes a failure to write a new commit, whose objects no ref reaches, or to create the backup ref, and for `backups --apply` the failure of its first drop |

**A caller scripting against a run reads the exit code; a person reads the last line.** Arguments
are refused before the project is located, so `--help` answers from anywhere and a mistyped
invocation costs no walk.

## `show`, `issues` and `tripwires`

The three commands that print what is recorded, given a reference or an anchor. All three read the
entity table, so what they print is what `check` resolves against.

**`show <kind>@<anchor>@<id>`** prints one entry and then every reference to it, as `file:line`:

- a file register's entry is printed **whole**, frontmatter included, and a directory register's
  entry as its `README.md`, whole;
- a heading register's entry is printed as **its section** — the heading through to the next
  heading at the same level or shallower;
- `path@<anchor>@<path>` prints the walked document's text, or says the path is outside the walk;
  its inbound list includes the `planned` citations of the same path.
- `planned@<anchor>@<path>` says whether the tree's listing holds the target yet, and lists the
  plans that cite it, with or without the trailing slash; one the check refuses resolves to nothing.
- `register@<anchor>@<register>` prints the home the tree holds, the file or the directory, with
  the register's shape, for each Component under `*`; one the check refuses resolves to nothing.

**`show --without-supplement <ref>`** prints an issue entry up to its `## Supplement`, then one line
in its place: the words it omits, every reference they hold, and the command that prints the entry
whole. An entry with no supplement, and an entry reached by its path, print whole.

**The two failures are different questions**: an argument that is not reference-shaped is exit 2
with the grammar named, and a reference the grammar accepts that names nothing is exit 1.

**`issues [anchor] [--kind k] [--group g] [text …]`** prints one row per issue entry — kind,
anchor, id, title, last change — sorted by kind then id. **`tripwires [anchor] [--guarding <ref>]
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

## `index`

Regenerates every generated file in place, from one walk: each file a registered extension
generates, one `index.md` per file-register instance whose directory is there, and the assembled
changelog where the manifest's `[changelog]` assembles one. It takes no
dry-run flag and **writes only where the bytes differ**, naming each file it rewrote:

```
$ cargo klarch index
docs/open-issues/index.md                rewritten
crates/check/docs/open-issues/index.md    already current
```

**A file-register index is a fixed shape**, per `design@model@a-file-register-index-is-rows`, **and
`check` compares its text, line endings apart**, per
`design@check@generated-text-compared-without-line-endings`:

```markdown
**Generated — do not edit.** `<command> index`

2 entries

| kind | title |
| --- | --- |
| defect | [A thing that is broken](a-thing-that-is-broken.md) |

## a-group

| kind | title |
| --- | --- |
| todo | [Work left undone](a-group/work-left-undone.md) |
```

The columns are the register's declared metadata keys ordered by name, then the title as a link
relative to the index's own directory. Ungrouped entries come first, under no heading; rows sort by
the first metadata key and then by id. No summary and no date: a row changes on create, delete,
retitle, regroup and a metadata change, and on nothing else.

**Every generated file is outside the walk by construction** — the tool derives the set, each file
an extension generates, one index per file-register instance and the assembled changelog where one is assembled, from the manifest, so no `[walk] skip-files` row names one
and none can be created inside the walk.

Running it to look therefore costs nothing, not even an mtime. **Whether a generated file is
current is not this command's question** — that is `cargo klarch check`, whose `generated` check
is a gate and names the first line at which the committed file and the regenerated one disagree; a
file that differs by its line endings alone is current there, and `index` rewrites it.
The two halves are `design@check@index-takes-no-dry-run` and `design@check@a-generated-file-s-currency-is-the-check-s-question`.

**`index --staged` writes into git's index instead, for a commit of part of the working tree**,
per `design@check@index-staged-write`.
It generates each file from the tree git's index would commit, which is HEAD's tree with the
staged changes, and sets the staged entry of each one whose bytes differ. No working-tree file
changes: after it, `check --staged` passes on what will be committed, and the working tree keeps
the rows of the working tree for a later commit. Each generated file whose working copy is out of
date for the working tree is named, with `index`, which rewrites it; one that differs by its line
endings alone is not out of date.

```
$ cargo klarch index --staged
docs/plans/index.md                already current
docs/open-issues/index.md                staged
docs/open-issues/index.md                the working copy is out of date for the working tree: `cargo klarch index` rewrites it
```

It refuses with exit 2, having staged nothing, when phases 1 to 3 of the staged tree find
anything, when a generated path is staged as a symlink, a gitlink or a directory, or its directory
is not in the staged tree, when the index holds an unmerged path, and when git cannot take its index lock.

## Project adoption

Run the project's pinned command with `setup` to preview a managed introduction
in AGENTS.md and selective ignore rules. Use `setup --apply` to write. An empty
worker selection still uses the same entry point.

To leave the installed workflow, preview `setup --migrate` in an exclusive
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
The tools watch a worker's process group where the platform supports it.
A detached process can outlive it, and adoption cannot establish how long
later commands run. Check both on the host directly.

A released pool slot holds no durable work. The next take or an
age-eligible prune discards its edits, staging, detached commits, mutation
records and untracked or ignored files, keeping only its target directory
as a build cache. Keep findings in reports or the take's scratch and project
work on a branch. Before upgrading to a binary that reclaims slots this way,
move valuable slot work to a branch and warn every user of the clone,
including callers of older binaries. A lease from an older binary protects
its slot only until it ends.

```toml
[agents]
harness = ["claude"]   # the default when the table is absent
# harness = ["codex"]  # Codex workers only, no Claude files required
# harness = ["claude", "codex"]  # either client or both
# harness = []         # no independent worker launches
```

Every selection needs the same root instructions. The empty list disables
worker execution. For new projects use init below. For an existing pinned
binary, run `guidance --activity setup` for the adoption procedure.

### Finish a migration

1. Preserve access to the prior checkout and its pinned command. Save local
   edits independently before changing the pin. Use the same command spelling
   during migration that rendered the old files. Update project binaries for
   MCP as described above and rebuild.
2. Run the preview and apply as described above. Inspect the recovery directory.
   Compare remaining harness files with their sources. Keep unrelated files.
   Move unique scoped rules into design records, API documentation or comments.
   Replace references to installed sections with activity directions, local
   arguments or checked references to project decisions as appropriate. Remove
   obsolete paths from walk exclusions and citation-free declarations.
3. Put shared project additions in .knowledge-architect/methodology.toml.
   Follow the format in `path@methodology@README.md`. Check each affected
   role's delivered guidance. Keep machine facts in the ignored local file only.
4. Regenerate indexes, run `check`, inspect the diff and stage the reviewed
   files. Run `check --staged`. Verify `orient` and session guidance from a clean
   checkout in each selected client. Keep recovery material until the owner
   has reconciled any remaining differences.

## `init` and `new-component`

**`init` creates a project before the first agent session.** Install the
binary with `cargo install --locked knowledge-architect` and use the version
it pins in the new manifest. Like `cargo init`, per `design@create@init-follows-cargo-init`, it takes a PATH, `.` by default, created when missing,
names the project after its basename unless `--name` is given, and asks nothing:

```sh
klarch init my-project              # the manifest, root introduction and record homes
klarch init . --component crates/check --component tools/xtask
klarch init my-project --rust       # also the maintenance crate, its workspace and aliases
```

- **Project prose is preserved** under `design@create@init-keeps-existing-files`.
  An existing root AGENTS.md gains the introduction before its own text.
  Ambiguous markers require reconciliation before a retry. Harness files
  and existing record homes stay intact. A manifest above PATH does not refuse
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
  the owner. The root assumptions home, docs/assumptions.md, starts empty.
  Record premises shared by several decisions there. For any heading
  register, an existing home directory takes priority over creating a
  new single file. Where neither a README.md nor the single file exists,
  the directory gains its README.md. Inspect any existing material before
  adopting it. Check that the enabled harnesses discover the root instructions.
  If Claude loads a separate CLAUDE.md, import AGENTS.md from it. Check for
  AGENTS.override.md in Codex and verify that the introduction fits the
  configured project instruction budget.
- **`--rust`** adds a virtual workspace, the maintenance crate
  `xtask/`, pinned to this version, and the cargo aliases, declares `cargo klarch` as the command,
  and makes `.gitignore` ignore `/target` the same way, a line `/target`, `/target/`, `target` or
  `target/` deciding outside a repository. It writes no CI workflow, per `design@create@init-writes-no-ci-workflow`. Its refusals
  and their reasons are `design@create@rust-scaffold`, and a Component at or under `target`, which
  that rule would keep out of the walk, is refused as an ignored Component is, per
  `design@create@init-asks-no-confirmation`.

**`new-component <DIR>` adds a Component to an existing project**: it appends DIR to
`[project] components`, keeping every other byte of the manifest, comments included, per
`design@create@component-manifest-edit`, then writes
the Component's documents and register homes, and ends as `init` does. A manifest written with
`\r\n` line breaks keeps them. It runs behind the gate of
the first three phases, so over a tree they find incomplete it refuses, writing nothing. A
register declared `opt-in` is not guessed: name the Component in its `components`, and the check
reports the home. Where git's index holds staged changes over a staged tree the refusal of
`check --fix` compares, the run stops before the indexes of the new Component's registers, as that
refusal does over a partial commit, exit 1, and says so: `index` writes them.

## `model`

Every observation the walk and the scanner produced, one per line, as `file`, `line`, `kind`,
`value`, tab-separated on stdout; the document and observation counts go to stderr, so redirecting
stdout gives a file that is only observations.

## `anchors`

Every anchor of the project, as `check` builds them: the Components and the locations the
manifest declares, then `plans`, each entry of a Directory register, a milestone included, and
each spec. One line per anchor gives its name, its kind and its path; an entry's kind is the
register it is an entry of. Under every anchor but a plan's, one line per register it carries
gives the home the tree holds: the file, the directory, both where both exist, or `missing`, which
`check` reports with its repair. A plan's items live in the plan's own documents, so a milestone
and a spec list no register. The output is internal, per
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

The implementation branch offers `operation` alongside the existing
workflow commands. Use a project with an enabled harness, ignored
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

## Workflow commands and MCP

Use the project's pinned command. Start a local stdio server with
`cargo klarch mcp` from the intended checkout if that is the project's
alias. Use the same binary and working directory for direct commands.
The server speaks MCP 2025-11-25. Initialize the session, send
`notifications/initialized`, then use the MCP methods tools/list and tools/call.
Use a new request id for every call. Keep each UTF-8 message on one
line of at most 1 MiB before the newline. Only protocol messages go to
stdout. Close stdin to end the session. A running operation can finish
after disconnection. Inspect its evidence before starting new work.

Test startup with orient, guidance and inspect before dispatch. A client
may require permission even for these reads. For example, noninteractive
Codex 0.177.4 blocked on MCP approval in a clean configuration. Configure
these tools under the client’s [per-tool approval settings](https://developers.openai.com/codex/config-reference/)
or use direct commands. No session-wide approval change is required.

Before launching workers confirm the root build directory is ignored
under the selected commit. Plain init leaves that choice to the project.
The pool requires coverage of /target/ even in a project with no Rust
scaffold. Check for project data there before adding the rule. A refusal
can leave queued Work. Inspect its id before resuming.

For a shell-only session, run `cargo klarch --help` and each command's
`--help`. Use `--json` on any of these commands to receive the same
version 1 object as an MCP tool's structured result. The MCP text block
also contains the object as JSON. Read either copy in full. Avoid piping
through filters that can discard instructions.

| Command and tool name | Required MCP fields | Optional MCP fields |
| --- | --- | --- |
| `orient` | none | cursor |
| `guidance` | activity or purpose | observed, topics, cursor |
| `inspect` | id | subject or source, cursor |
| `ground` | purpose, work | seeds, pull_ins, planned, components, subjects, bound, since, seeds_from, worker, seed_worker, model, seed_model |
| `review`, `audit` | scope | preview, cursor, worker, model |
| `record` | id or start, reason, respondent, evidence | none |
| `verify` | id | none |
| `resolve` | id, concerns, disposition, reason, respondent, evidence | none |
| `resume` | id | question, respondent, decision, drop_seeds, add_seeds, pull_ins |

Omit absent inputs. Fields are strings except for boolean `preview`, array of nonnegative integer indices `concerns`, positive integer
`bound` and arrays of strings `work`, `seeds`, `pull_ins`, `planned`,
`components`, `subjects`, `drop_seeds` and `add_seeds`. For a search supply at least
one work file. Paths are relative to the launching directory or absolute.
For search guidance use purpose `design`, `audit` or `intake`. For other
guidance use an activity from `orient`, starting with
`guidance --activity session`. Choose `design` for deciding scope,
`bounded` for a small settled change, or `review` to prepare a review.
For relevant conditions repeat `--observed` with `input-changed`,
`decision-pending` or `report-rejected`. Request a project addition
explicitly with `--topic project/NAME`. Both MCP fields `observed` and
`topics` are arrays of strings. Keep the query when following a cursor. For an answer give question, respondent and
decision together. Only a selection ruling can revise seeds. Example
tool arguments for a new search are
`{"purpose":"design","work":["proposal.md"],"worker":"codex"}`.

| Result field | Meaning |
| --- | --- |
| version | Integer 1. Ignore additional fields. |
| check_passed | Boolean verdict for a delivered working check, otherwise null |
| status | `ok` for a delivered view, `question` for Work with a pending question, `blocked` for an operational error |
| work | Work id string when created or loaded, otherwise null |
| text | Bounded page or diagnostic. Wording and storage formats are internal. |
| cursor, next | String positions for this and the following page. Null if unavailable. |
| build | SHA-256 of the running executable as lowercase hexadecimal |
| warnings | Array of diagnostic strings. Follow up on retained leases and omissions. |

A delivered view does not certify the work. Compare both page markers.
Repeat the same view at `cursor` if truncated. Continue at `next` until
null. For any Work result use `inspect` with its Work id to
fetch pages. On a stale cursor start reading the current view again.
If the initial reply is lost use `orient` first. Never repeat `ground`, `review` or `audit`
to retrieve a missing page. A different project, branch, detached HEAD,
manifest or executable requires a fresh server. Rebuild edited sources
before relying on them. Stop the server first if the host locks the binary.

Malformed requests and startup failures can precede the envelope.
CLI errors exit 2. A delivered question exits 0. MCP returns protocol
errors for invalid requests and marks a blocked tool result with
`isError`. Diagnostics can be shortened with an explicit marker. Review
worker receipts and pool state for additional warnings. Treat results
as local project data. They can include paths, original discussion,
decisions and worker reports.

## `record` and `verify`

Run `record --start PURPOSE --reason TEXT --respondent SESSION --evidence FILE`
to create Work for a substantive obligation outside a search or review.
Use `record ID` with the same evidence options for an existing Work.
The file is kept as UTF-8 with its stated source. Record only material
suitable for the local journal. A repeated start creates independent Work.
Recover an uncertain reply with `orient` and `inspect`. An identical
concern on existing Work can be retried until its first disposition.
Use `resolve` for later changes.

Run `verify ID` on a clean committed checkout at the repository root.
It runs the configured working checker, preserving findings and the
identities of the commit and executable. An identical result adds no
duplicate obligations. Check the actual verdict. A check with findings
exits 1 and sets MCP `isError`. The delivered envelope's `status` describes
delivery and pending questions. The boolean `check_passed` gives the
verdict. A blocked request exits 2 and provides no verdict. Past results
cover only the inputs named. A new check leaves earlier findings open
for explicit disposition. Run project tests and other gates separately.

## `review`, `audit` and `resolve`

Use a clean committed checkout at the repository root. Start with
`cargo klarch review --scope target/review.json --preview` or
`cargo klarch audit --scope target/audit.json --preview`. Inspect the
assignment count and coverage. Omit `--preview` to dispatch paid workers.
Use `--worker claude` or `--worker codex` and optionally `--model`.
The same provider serves the pass. The default is Claude Code if enabled,
otherwise Codex. Each attempt can incur a charge. Workers run shell
commands in their leased slot, which release discards. Read the actual
reports, including every outside note and missing check.

The scope is a UTF-8 JSON file. Keep the file and attachments unchanged.
Give a neutral task and tracked, checkout-relative standards. Workers
need the actual standards. Exclude intended answers from these shared
inputs. The following example asks for a checkpoint.

```json
{
  "task": "Check the change to the input grammar.",
  "standards": ["README.md"],
  "baseline": "main",
  "basis": {
    "moment": "checkpoint",
    "changes": ["code"],
    "rationale": "Internal parser change with no new public interface.",
    "boundaries": ["Quoted values crossing a line break"]
  }
}
```

Use a full commit id or unambiguous ref. Give the moment `planning`,
`checkpoint` or `merge` and identify every applicable change. Supported
values are `specification`, `relocation`, `durable-statement`, `agent-text`,
`goals`, `decision`, `tripwire`, `plan`, `transcript-assembly`, `code-claims`,
`interface`, `code`, `grounding` and `external-specification`. Supply
`basis.additional` as a map from extra axis names to instructions where
needed. For informed readers give `grounding`, an array of file paths
relative to the scope file containing the original work, specification
and search evidence. The journal keeps these inputs.
For an external-specification checkpoint also supply `specifications`,
an array of file paths relative to the scope file holding the original
standards alone. The independent case reader receives those standards
without the patch, discussion or search results.

For merge and transcript assembly include `sessions`, an array of objects
like `{"handle":"codex:SESSION-ID","opening":"First words of the owner message"}`.
Use the exact listed handle. Optional `from_line` and `through_line` bound
the selection. Check the opening, continuations and forks. A closing
reader sees the pinned excerpts plus earlier assessments and dispositions.
Check for subsequent exchanges outside those ranges before integration.
Repeat with updated evidence if needed. Review excerpts before sharing.
Redaction is incomplete. Tool events and local instructions go to worker
scratch and can remain there after release. Workers can quote their inputs
in recorded reports.

An audit instead takes `task`, `standards` and an `axis` of `design-record`,
`tripwire` or `agentic-workflow`. Optional `exclusions` maps subject ids to
reasons. Use `history` for paths relative to the scope file containing past
reports and rulings. For workflow audits add other tracked instruction
paths in `corpus`. Where the principal checkout has ignored
.knowledge-architect/local.md,
review its contents before choosing `include_local: true` or excluding
that path with grounds. For a separate record or watch repair check
supply `history` and an `application` object with a `baseline` and arrays
of `changed` and `deleted` subject ids. Check those lists against the diff.
Then run the full audit again.

Inspect the returned Work. Answer questions using `resume`. Account for
each finding with `resolve ID --concern 0 --disposition resolved --reason
TEXT --respondent SESSION --evidence FILE`. Repeat `--concern` for a
shared disposition. Use `retired` for a finding that no longer applies or
`reopened` to revisit a closed finding. Evidence is retained as UTF-8.
Respondent attribution cannot grant owner approval. After editing, commit
the repair and start a new pass. Old Work remains available for inspection.

## `orient`, `ground`, `inspect` and `resume`

Grounding uses independently launched Claude Code or Codex workers. Run it from
a Git checkout with a commit, the worktree pool's ignore rules and
/.knowledge-architect/state/ ignored in the principal checkout.
Use `orient` to find previous Work without initializing storage.
Each new `ground` starts a separate search and may incur provider usage.
Supply only evidence appropriate to share with workers. Preserve the
work files until verification. Run commands directly and check both
page markers.

```sh
klarch orient
klarch ground --purpose design --work discussion.txt --planned src/lib.rs
klarch inspect WORK
klarch inspect WORK --source DIGEST
klarch resume WORK --question QUESTION --respondent SESSION --decision "Retain the seed because the proposal changes it"
klarch inspect WORK --subject whole-work
```

Use `--worker codex --seed-worker claude` on `ground` for a Claude Code seed
review followed by Codex search. With both enabled the default is Claude
Code for both roles. With one enabled both use that provider. The reviewer
follows `--worker` unless overridden. Choose models independently through
`--seed-model` and `--model`. Each defaults to that client's model. Ensure
the selected clients are on PATH and signed in for the intended use.
Every operation that launches a worker needs permission to create Git
worktrees, including writes to the common Git directory for registrations,
reservations and leases. A writable project directory alone can be
insufficient. For example, a Codex workspace-write trial allowed Work
creation but blocked the pool metadata. Use an execution environment
authorized for these writes. After a blockage inspect the reported Work
or find it through `orient`. Check for a queued or uncertain launch before
continuing the same operation.

A failed `claude auth status` or `codex login status` blocks that launch.
Restore access and resume the same Work. A disabled or missing worker
never causes automatic substitution. History remains readable separately.

Workers start in their scratch directory with the materials it lists and
run project commands in their leased slot, with `CARGO_TARGET_DIR` and
`CARGO_BUILD_JOBS` set from the take. Their shell can reach any file the
process can read, so independence from other evidence relies on the brief
and the reader's conduct. Use an isolated environment when other data must
remain inaccessible.

Use the Work id and question id from the overview. Read the source
of a pending question before answering. A selection ruling can include
`--add-seed`, `--drop-seed` for explicit seeds and `--pull-in` for an
entry alone. Repeat a lost answer exactly or continue with `resume WORK`.
An unresolved launch requires investigation before a new search.
A worker reply naming unfinished work, a timeout, a cancellation or a
surviving process keeps the lease and shows the take, slot and scratch.
Do not release a slot until the worker and any descendants are accounted
for. Then run `worktree release` with that take and start a fresh operation.
Never repeat a launch to recover a report. Route irreversible decisions to
the owner.

For a page marked `CONTINUE`, take the digest after `BEGIN` and the
position after `CONTINUE`. Use `--cursor DIGEST:UNIT@BYTE` with the same
`inspect` view or `orient`. Continue ground and resume through `inspect WORK`.
Restart at the first page if the revision changed. Coverage refers to
saved inputs. Check the original reports and closing sections before
drawing conclusions. The overview keeps links to those sources and
open obligations even when a subject view omits a verdict.

## `worklist`

The work list of a record search, for independent searchers, over the
**selection** of the record that the search's seeds give:

- the seeds, every entry that cites a seed and every entry a seed cites, one hop in both
  directions, but a goal, a principle or an assumption, which neither a hop nor a
  `**Relies on:**` list selects. A goal, a principle or an assumption seed is selected alone;
- the `rejected` entries a head of those cites, and the issues and tripwires that cite one, of any
  search unit;
- each pull-in, alone: nothing it cites or that cites it, and nothing attached through it;
- every entry of a declared register whose `search-whole-for` names a Component the work touches,
  each alone, as a pull-in is;
- every goal, and every principle and assumption whose `**Applies to:**` list names `*` or a
  Component the work touches, or that is a seed or a pull-in;
- every principle and assumption whose applicability cannot be read, such as one with no list, a
  misspelled or retired label, an empty list, an unknown Component or `*` beside another item. It is
  selected whatever the Components touched, and the run prints a notice for it.

A planned file touches the deepest Component holding it and every Component enclosing that one, the
root included; a Component named by `--component` touches itself alone.

Every Component and every location the manifest declares is a **search unit**, and every entry of
every register but the plan registers belongs to the search unit that holds it, or, for an anchor
the tool constructs, the search unit that holds its home. Inside a search unit, the entries are
grouped into **clusters**: each is rooted at a unit of `design` or of a declared register, cut by
the headings or the groups of its home, as a design home is cut at its level-two subjects, and
holds the `rejected` entries its entries cite and the issues and tripwires that cite them, each of
the same search unit. The rule for each shape of register is the design head
`design@query@cluster-rooted-at-a-subject`. The entries no cluster holds, goals, principles and
assumptions apart, are the search unit's **remainder**. Its goals are grouped by goals file, its
principles by principles file and its assumptions by assumptions file. The selection keeps these groups: a cluster keeps its selected entries where one of them is a
head or an entry of a declared register, and the selected entries of a cluster that keeps none go
to its search unit's remainder.

An agent that grades a cluster's entries is also given, read only, its **context entries**, each
head, `rejected` entry or entry of a declared register that an entry it grades cites and another
agent grades, or, for a head no agent grades, that an issue or a tripwire the selection attached
cites; the **title lines** of the other entries its graded entries cite, a principle, an
assumption or an entry no agent grades; and the title lines of the goals, which the root alone carries.
Goals use level-three headings with slugs. Level-two headings can group related goals.
For goals, principles and assumptions, the worklist includes the file introduction and
each relevant section introduction before its first selected entry.
Goal agents grade the goals, each goals file after its introduction and, where the
goals home is a directory, after the home's `README.md`, given once per agent. Foundations agents
grade the principles and assumptions selected, packed as the goals are, both kinds in one family of
agents, each file under its own `Principles` or `Assumptions` heading. Where a principles or an
assumptions home is a directory, its `README.md` is given once per agent and counted in its load,
even when both homes hold the same text. A search unit
whose load, its entries, context entries and title lines in words, exceeds half the bound left gets
agents of its own, its groups spread under the bound where it does not fit one; the others are
packed together whole, into the fewest agents, the load spread evenly.

**`worklist --out <dir> [--bound <words>] [--seed <ref>]… [--pull-in <ref>]… [--planned <path>]…
[--component <name>]… [--work <path>]… [--subject <id>]… [--since <commit>] [--seeds-from <spec>]`**
writes into `<dir>`, a new or empty directory outside the project:

- `agents.txt`: one line per agent and entry, `<agent> <role> <reference>`, the role `goal`,
  `principle` or `assumption` for a foundational entry, with `seed` or
  `cites-seed` after an entry that is or cites a seed, then `changed-since` after an entry whose
  file changed since the `--since` commit;
- `work.txt`: a line `work <absolute path>` per file of the work, a line `subject <id>` per subject, then,
  with `--seeds-from`, a line `spec <citation> <path>`, and, with `--since`, a line
  `since <subject>`, the commit named by its subject;
- per agent, `agent-<n>/entries.md`, every entry it grades, whole but an issue entry, given as
  `show --without-supplement` prints it, cluster by cluster, a goal
  agent's goals each under its goals file's heading as the paragraph above says, then its context
  entries and its title lines, and `agent-<n>/report.md`, the skeleton it fills, one line per
  entry it grades, listing the verdicts the entry's register admits;
- `shown.md`, the **snapshot**: a line `planned <path>` per planned file, `component <name>` per
  Component named, `seed <reference>` per seed, `pull-in <reference>` per pull-in and
  `selected <reference>` per entry an agent grades, then every entry of the record as `show` prints
  it, its own text and its inbound list as two fenced blocks after a line `=== <reference>`; no
  agent is given it.

The options:

- `--bound`: the words one agent is given at most, 40,000 by default; the words of the work come
  out of it;
- `--seed <ref>`: an entry the work names, selected with its neighbours; the report line of an
  entry that is or cites it names it, and such an entry is never given `unrelated`;
- `--pull-in <ref>`: an entry read alone, such as one the seed review names, selected alone;
- `--planned <path>`: a file the work will change or create, existing or not, inside the project,
  the project's root itself written `.` in the snapshot;
- `--component <name>`: a Component the work touches, given at an intake, which plans no file;
- `--work <path>`: a file of the work, listed in `work.txt` for the agents; a file given twice, in
  any spelling, counts once;
- `--subject <id>`: a subject of the work, an id in the grammar `[a-z0-9]+(-[a-z0-9]+)+`; with
  none, the one subject is `whole-work`;
- `--since <commit>`: a revision naming one commit; every entry whose file differs between it and
  the work tree, an untracked file included, is marked `changed-since`, a mark, not a filter;
- `--seeds-from <document>` selects an authored Markdown file in a plan. A directory selects
  its README. References to design entries and declared-register entries throughout that
  document become seeds alongside any `--seed`. Choose a narrower document for a focused
  investigation. Files under the plan's material/ directory cannot supply seeds.

It prints one line per agent with its load and the items it was packed as, each with its own
load; the bound the work leaves, wherever a work is given; the selection's size against the whole
record's, in entries and in words; the Components the work touches; the number of seeds
`--seeds-from` took, and of entries changed since the `--since` commit; and a **notice** for each
subject whose own entries exceed the bound the work leaves, weighed over the whole subject wherever
the selection holds one of its heads, and for each other group above that bound, which goes to an
agent alone: a subject named so is split into subjects read apart. It also prints one line per
principle or assumption whose applicability cannot be read, opening with `uncertain applicability:`,
then its reference, its site, each problem with its line, and `selected conservatively`. The run
still writes the work list and exits 0. Repair the list as `check` reports it. It refuses, writing nothing,
with exit 2: a tree that stops before the last phase of `check`, a directory inside the project or
not empty, a seed or a pull-in that names no entry, a Component named that is none, a planned file
outside the project, a file of the work it cannot read, a `--since` revision git cannot resolve to one commit or a
failure of git asked what changed since it or for its message, with git's reason, a `--seeds-from`
path that is no plan document, and a path of a planned file, of a file of the work or of the plan
document holding a line break. A write that fails stops it with exit 2, naming the path, the files
written before it left in place.

**`worklist --titles <dir> [--seed <ref>]… [--planned <path>]… [--component <name>]…
[--seeds-from <spec>]`** writes into `<dir>`, a new or empty directory outside the project, the
title listing the seed review reads, `titles.md`, under the planned files and the Components they
touch:

- the seeds, numbered, those of `--seeds-from` included, each with its reference and its title;
- the entries `--out` selects from the same four options, by search unit, each with its title and,
  in brackets, the numbers of the seeds that select it, and `in scope` where the search reads it
  whatever the seeds: a goal, a principle or an assumption whose `**Applies to:**` list names `*`
  or a Component the work touches or cannot be read, or an entry of a register read whole for a
  touched Component;
- every other entry, by search unit, each with its title and, indented below it, an issue's
  `Trigger:`, from its `### Trigger` subsection, and its `Re-entry point:`, from a `### Re-entry` or
  `### Re-entry point` subsection, in any case, or else from the first paragraph that opens with
  `Re-entry point:` or `The re-entry point:`, bold or not, in any case, its label dropped, or the
  paragraph after it where the label stands alone, or else from the first paragraph that names a
  re-entry point, in any case, and a tripwire's `Fires when:`, up to the entry's next bold label.

A goal is listed as a seed alone. It prints the selection's size, the Components the work touches
and the seeds `--seeds-from` took, as `--out` does, then the file with its words, and refuses what
`--out` refuses of the options it takes.

**`worklist --left-out <dir>`** prints, from the snapshot of the work list `--out` wrote into
`<dir>`, every entry of the record the selection did not hold, one reference per line in the
snapshot's order, then their count against the record's. A pull-in was graded, whatever its
verdict, so it is never left out. It reads the snapshot alone and writes nothing; a snapshot it
cannot read or parse stops it with exit 2, and so does one that opens with no account of the search,
which an earlier version of `--out` wrote.

**`worklist --verify <dir>`** first removes every `verdicts-*.md`, `generated-lines.md`, `gaps.md`,
`fit-lines.md` and `closing-sections.md` of `<dir>`, then reads `work.txt`, `agents.txt`, the
snapshot and every report. Each line of a report is

```text
- <reference> | verdict: <verdict> | against: <subjects or -> | action: <action> | owner-question: <text> | quote: <text> | reason: <text>
```

with ` | is a seed` or ` | cites seed: <references>` after the reference where the entry is or cites
a seed; a line `- <reference> | graded above` names an entry the agent grades under an earlier
cluster. It reports each entry given a verdict nowhere or twice, a reference the report's own agent
was not given, a
verdict outside those the entry's register admits, an action outside those its verdict admits,
such as `conflicts` on a goal with an action other than `goal-setting`, or on a design entry, a
principle or an assumption with one other than `check-reversal`, an
empty `against`, one naming a subject `work.txt` does not list, or `-` other than on `unrelated` and on
`constrains` with the action `none`, a quotation that is not a run of at least eight whole words of
the entry's own text below its first line, or all of a shorter one, a missing reason, an entry that
is or cites a seed given `unrelated`, and a report missing `## Decided` or `## Met outside the
task`. It reads no model, so it judges the reports against what the agents were given.

When every report passes, it writes from the snapshot:

- `verdicts-<subject>.md` per subject of `work.txt`: every verdict other than `unrelated` whose
  `against` names the subject, in two parts. Under `## Act verdicts`, every verdict that is neither
  `constrains` nor `touches`, or whose action is neither `respect` nor `none`, or that holds an
  owner-question, each entry's verdict line above its text and its inbound list; under
  `## Light verdicts`, every other verdict, as its verdict line alone, its quotation and its reason
  included;
- `generated-lines.md`: one line per entry given a verdict other than `unrelated`,
  ``- `<reference>`: <verdict>, <action>.``, for a commit message, the reference of a seed followed
  by ` (seed)` and that of a pull-in by ` (pull-in)`, as the snapshot lists them;
- at a design audit, a work list `--out` wrote with `--seeds-from`, in place of
  `generated-lines.md`: `gaps.md`, every verdict other than `constrains` and `unrelated` with its
  entry's text, and `fit-lines.md`, the same lines as `generated-lines.md` under the plan document's
  citation and, where `--since` was given, the subject of its commit;
- `closing-sections.md`, at every occasion: each agent of `agents.txt`, in its order, under a line
  `=== agent-<n>`, with its report's closing sections, from the first of them to the report's end,
  fenced; an agent whose sections are empty is listed with them empty.

A run that fails or stops leaves none of these files, unless a removal of one of them fails. These stop it with exit 2, before any report
is judged where they are in `agents.txt`, `work.txt` or the snapshot: a file of the work list it
cannot read or parse, `agents.txt`; `work.txt`, with a line other than `work`, `subject`, `spec` and
`since` lines, a subject that is no id or one listed twice, a `spec` line that is not a citation then
a path, or a `spec` or `since` line given twice; the snapshot, cut short, an entry lacking one of its
two blocks, a line of its account of the search of another shape, or lacking an entry `agents.txt`
lists; a report, or a report line it cannot parse; and a
removal or a write that failed.

**`worklist --check <dir>/agent-<n>`** judges the report of that one agent, by the rules and with
the findings of `--verify`, against the `agents.txt`, `work.txt` and snapshot of `<dir>`. It writes
and removes no file, the outputs of an earlier `--verify` included, and judges no other report, so
an agent runs it on its own report while the other agents still fill theirs; `--verify` stays the
check that writes the outputs. It ends with `PASSED: the report of agent-<n> gives every entry it
was given one verdict`, exit 0, or `FAILED: <n> findings above`, exit 1. A path with no last
component, an agent `agents.txt` does not name, and what stops `--verify` on reading those three
files or that report, stop it with exit 2.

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
- **`list`** prints one row per session, oldest first: its handle, its first and last time, its git
  branches, its count of lines the owner typed, of compactions and of subagents, and its first
  message from the owner. `--branch` keeps the sessions that worked on a branch, by a line that
  carries it or a line whose `cwd` lies in its feature worktree. Both the current path and
  the earlier path under Git’s common directory count, even after removal. If Git cannot
  answer the path query, `list` and `search` report the failure. `--containing` keeps the
  sessions holding a text the owner typed, and `--since <YYYY-MM-DD>` those whose last line is on or
  after the date, in UTC. In the text `--containing`, `--from` and `--to` take, a space matches any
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
  beyond 40. A subagent's lines are numbered with its id, as `<id> L<n>`. `--redact` replaces the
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
`--message-for <commit> <file>`, repeated, or by one `<commit>` with `--message-file <file>`. It admits uncommitted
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
`amend!` and `squash!` commit of the range into its target, by git's autosquash convention. Both refuse a dirty tree,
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
