# Creating a project and adding a Component

How create is built, and why.

## `init` writes the project and a shared root introduction `subject:init-command`

Pin the creating binary's version in the manifest. Use its declared
command in a single AGENTS.md introduction per
`design@methodology@root-introduction`. Every Component gets its README
and required heading homes, plus a grounding map. File and custom subject registers need no placeholders. A scoped instruction file would give a second home to
contracts already kept with the API or design. Keep the root entry
independent of worker selection per `design@check@shared-entry`.

Point the adopter to the editable introduction and the project's
regeneration command. A new project can have empty goals, and an
existing project may already have prose to review. A nonempty file
would tell us little about whether it describes the intended use.
Ask at adoption and again when revisiting goals, when the answer
is most likely to change.

After writing the documents, run the same generation and checks as
`check --fix`. Outside Git with `--vcs none`, stop before regeneration because both generation and checking need the Git listing per
`design@git@failed-git-is-an-error`.

Write exact anchored rules for .knowledge-architect/local.md, state and
worktrees in the project root even if inherited rules already cover them.
This keeps the project portable. Where Git is available, check coverage
as well. With the Rust scaffold cover `/target` too. A nested project writes
inside its own root. Shared storage also needs protection at the root of
the principal checkout before use.

The project's `.gitignore` keeps every byte, as `design@create@init-keeps-existing-files`
keeps a hand-written document. An existing file gains missing lines under
`# Added by klarch`, per `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.
A symlink, a directory or text that is not UTF-8 refuses the run before its first write.
No directory of audit reports or of retrospective analyses, and no roadmap, is written: each is
created when first needed. For a new project this also serves `goal@accessible-adoption`.
Starting by hand would take one step for each file. In particular, without the command, every
file `klarch init` lists as `wrote` apart from the manifest is written by hand
before the first check passes.

The rival, `check --fix` creating the missing documents, is out on
`design@check@safe-fix-definition`: a README is hand-written. Derive the required
documents and register homes from the same declarations the checker
uses. A separate inventory could let a project start with a missing
document as soon as the requirements change. The initial text of a
document is a separate choice. See
`design@model@nothing-of-a-project-is-compiled-in`.

- `relies-on` `design@check@safe-fix-definition`
- `relies-on` `design@methodology@root-introduction`
- `relies-on` `design@check@shared-entry`
- `relies-on` `design@git@failed-git-is-an-error`
- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `relies-on` `principle@one-computation-per-answer`

## `init` follows `cargo init` wherever no argument departs from it `subject:init-follows-cargo-init`

`goal@rust-projects` puts projects built with Rust and Cargo first, and `cargo init` is the
command their users already type to start a project. Following `cargo init`'s usage as far as possible carries a user's habits over to `init`: a
choice about `init` that `cargo init` already makes is made the same way unless an argument departs
from it. This argument may shape later changes of `init`. The members today are the name and PATH of
`design@create@init-name-and-path`, the absence of a prompt of
`design@create@init-asks-no-confirmation`, the repository and `--vcs` of
`design@create@init-runs-git-init`, and the `.gitignore` append and the refusal of an existing
package of `design@create@rust-scaffold`. The departures, each argued in the head that makes it: the
refusal of a directory holding files outside a worktree, and `--vcs` restricted to two values, in
`design@create@init-runs-git-init`; the refusal of a `Cargo.toml` above PATH, in
`design@create@rust-scaffold`.

## `init` takes a PATH, created when missing, and names the project after its basename, as `cargo init` does `subject:init-name-and-path`

`klarch init [PATH] [--name <NAME>]`: PATH is `.` by default, and is created with its parents when
it does not exist; the name is PATH's basename unless `--name` gives one. Per
`design@create@init-follows-cargo-init`, `cargo init` is the command a Rust user already types for
this act, and `git init` uses the same word for a repository: `cargo init d` creates `d/` when it
does not exist, measured with cargo 1.98.0. `bootstrap <name>`, the rival, named the same act in a
word neither of them types for it.

- `relies-on` `design@create@init-follows-cargo-init`

## `init` declares the project's command at creation when `--command` names one `subject:init-declares-the-command`

`--command <CMD>` writes `[project] command` into the manifest `init` creates, per
`design@check@declared-command`. It serves a project whose command is neither `klarch`, the default
where none is declared, nor the `cargo klarch` that the Rust scaffold declares, such as a script the project
keeps in its own tree. The rival, no flag, leaves such a project to edit
the manifest by hand after its creation, and a command left undeclared is the default, which no
check reports, so the messages and the root introduction name a command that project does not run.

- `relies-on` `design@check@declared-command`

## Project names no longer reserve an installation prefix `subject:init-refuses-the-installer-s-prefix`

The former restriction protected local skills from a prefix-based
installer. The shared entry creates no such namespace. Accept project
names beginning with `knowledge-architect-` subject to the same spelling
and collision rules as other anchors.

## `init` asks for no confirmation, and every refusal comes before its first write `subject:init-asks-no-confirmation`

`init` reads no input. It refuses, exit 2, having written nothing, on anything at the manifest's
path, a name the manifest's parse complains of, a destination that is not a regular file or lies
under one, an ambiguous managed introduction, two destinations that overlap, a PATH that lies under a file, is a dangling symlink or lies in a `.git`
directory, a PATH or a Component git ignores, whose files the check would read as missing with no
repair but the rule, and the refusals of git, of the project's name and of the Rust scaffold; once every
file is written it prints the absolute root and one line per file. Keep authored documents and refuse ambiguous ownership before writing per
`design@methodology@root-introduction`.
The two additions to existing text preserve project bytes, as required by
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.
The checker's binaries run blind, as gates, per
`design@cli@arguments-parse-through-clap`, and an agent's shell has no terminal, so a prompt
either blocks or is answered by a flag every caller passes. `cargo init` asks nothing either,
which `design@create@init-follows-cargo-init` makes a ground:
`cargo init </dev/null` in cargo 1.98.0 prints no question and exits 0. Once files are written a
failure exits 1, not 2, which promises a run that touched nothing, as
`design@check@fix-refusal-mixed-state` keeps it for `check --fix`. The one exception is a stdout
closed early, which ends every command with 2, per `design@cli@exit-code-ladder`; `check --fix`
completes such a run.

- `relies-on` `design@create@init-follows-cargo-init`
- `relies-on` `design@methodology@root-introduction`
- `relies-on` `design@cli@arguments-parse-through-clap`

## `init` keeps a hand-written document that exists, so it serves an existing project `subject:init-keeps-existing-files`

Create the design map even for a component with no subjects. Adding its
first area should require no relocation. See
`design@check@design-layout-migration`. Leave any existing single
design file available to the contributor moving its subjects.

Create the grounding map too. Even though a missing directory can
mean an empty register, a contributor with a finding should see where
to put it. See `design@knowledge@grounding-subjects`.

Keep existing READMEs and register homes byte for byte. Keep project
prose in the editable introduction. It opens the generated page before
the shared instructions, per `design@methodology@root-introduction`.

Where a heading register's home directory already exists,
complete it as the directory shape, writing its `README.md` where missing and never the single
file, which would make a second home beside it. The goals can use either shape.

### What if an existing document occupies an output path?

Principles and assumptions live inside design subjects. A hand-written
document at the destination of a generated reading copy could hold the
only account of a project constraint. Refuse an occupied destination
before writing the manifest so the owner can relocate it and retry.

Never rewrite or remove a harness file the project already has, even
outside a Git worktree. Initialization creates our agent definitions in
directories of their own and refuses a directory that already holds
something, under `design@create@setup-ownership`.
`init` serves an existing project, which
`goal@accessible-adoption` admits beside a new one, and the owner reported an existing
project the owner would migrate; refusing whenever a destination exists would leave every such
project with the hand procedure. A manifest at PATH still refuses the run: that project exists, and
`new-component` is what extends it.

## Outside every git worktree, `init` creates a repository in a new or empty directory, and refuses one holding files unless `--vcs` decides `subject:init-runs-git-init`

When creating a repository, set the initial branch to main. Relying on
the user's Git configuration can leave the generated gates without their
base even after the initial commit. Leave that commit to the contributor
who can inspect what belongs in it. Preserve an existing repository's
choice of branch.

The rule over PATH and `--vcs <git|none>`:

| PATH | no `--vcs` | `--vcs git` | `--vcs none` |
| --- | --- | --- | --- |
| inside a worktree | no `git init` | `git init` at PATH, unless PATH holds `.git` | no `git init` |
| outside, new or empty | `git init` | `git init` | no `git init`; the agent files, no generation, no check |
| outside, holding files | refused, exit 2 | `git init` | no `git init`; the agent files, no generation, no check |

`--vcs` is `cargo init`'s flag, per `design@create@init-follows-cargo-init`, restricted to `git` and
`none` of the five values cargo 1.98.0 takes, `git`, `hg`, `pijul`, `fossil` and `none`: the
checker reads every tree through git, per `design@model@git-supplies-the-walk`, so a repository of
another system would leave a project the check cannot run in.

Git is asked about PATH before the first write, whatever `--vcs` says, since the check the run
ends with reads the tree through git: a git that cannot answer refuses the run, and so does a
failure other than "not a git repository", such as a repository refused as another user's, which
would otherwise read as outside every repository. `GIT_INDEX_FILE` set refuses it too, per
`design@git@index-file-variable-kept`, and the variables that select another repository are
removed from `init`'s invocations as from every other, per
`design@git@repository-variables-dropped`. Inside a worktree no repository is needed: a project in a subdirectory of a repository passes the
check, measured by copying a passing project into a subdirectory of another repository and running
`klarch check` there, exit 0. A repository `--vcs git` creates there is nested in the outer one,
whose check reports it in phase 2 until an ignore rule or `[walk] skip-dirs` names it, as that
finding says. Outside one, the checker cannot run without a repository, per
`design@git@failed-git-is-an-error`, and `cargo init` creates one: cargo 1.98.0 creates `.git` and
`.gitignore` in a directory outside every repository and none in a subdirectory of one. A departure
from `cargo init`, per `design@create@init-follows-cargo-init`, is the refusal of a directory
holding files, over following `cargo init` exactly: after `cargo init` in such a directory,
`git status --short` lists the files that were there as untracked beside the new ones, so the
cleanup of a mistaken run is not `git clean`, which deletes both. Whether PATH is inside a worktree
is asked through `path@git@src/repository.rs`, per
`design@knowledge-architect@checker-asks-git-through-the-crate`.

The rival that refuses `init` wherever PATH is outside a git repository, or is not its root,
refuses a legal layout, since a project in a subdirectory of a repository passes the check, and a
new or empty directory outside every repository loses nothing to `git init`. The kept rule does not
spare every mistaken run a messy cleanup: `design@create@init-asks-no-confirmation` and
`design@create@init-keeps-existing-files` answer that by keeping or refusing what a run would
overwrite, not by refusing the place.

- `relies-on` `design@create@init-follows-cargo-init`
- `relies-on` `design@model@git-supplies-the-walk`
- `relies-on` `design@git@failed-git-is-an-error`

## `new-component` adds a Component behind the writer gate, writing what the check requires of it `subject:component-command`

`klarch new-component DIR --description TEXT` runs inside a located project and behind the writer gate, so over a
model phases 1 to 3 find incomplete it refuses, exit 2, writing nothing, per
`design@check@a-writer-refuses-over-an-incomplete-model`. DIR is relative to the working directory, inside the root,
and is written relative to the root with `/` separators. A DIR in a `.git` directory, which no walk
reads, in the ignored pool, local state or machine file at the project root, is refused by `new-component`
and `init --component` alike. Compare these reserved paths without regard
to ASCII case so a new Component cannot alias storage on another platform.
Refuse the handbook, its sources and the directories of our agent definitions
in the same way. The next generation would delete the Component's documents.
Only a current declaration can authorize scaffolding. Even before `init` writes the ignore rule, it knows that the
walk would miss those files. The command writes the Component's required
documents and the home of every register it carries, through the code `init` uses, and ends as
`init` ends. A register declared `opt-in` is not guessed: the user names the Component in its
`components`, and the check reports the home. A component needs no separate
foundation files. Goals belong at the root and a component can declare
principles and assumptions in its own design subjects.
What a Component owes
beyond its files, its purpose and the record a split moves into it, belongs to the main session following Component guidance.

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`

## The manifest is edited with a format-preserving editor, and parsed before it is written `subject:component-manifest-edit`

`new-component` appends the directory and description to `[project] components` with `toml_edit`, which keeps every byte it
does not change, comments included, then parses the edited text with `Manifest::parse` and refuses
with its first complaint, such as a DIR named like the project, which names two anchors, before
writing anything. A manifest written with `\r\n` line breaks keeps them. The manifest is
hand-written and carries the reasons beside its rows, and the
`toml` crate, which `model` reads it with, holds no comment in a value it writes back: its `Table`
is a map of values, as its source under the cargo registry shows. Printing the line for the user to
add was the rival: the command could then not finish in one run.

## `init` writes a pinned maintenance crate, workspace and aliases `subject:rust-scaffold`

### What should a new project get without choosing options?

A new Rust project should be able to use the common development workflow
without first designing how to install the tools. Give it a pinned
command and verification suite by default, following `goal@rust-projects`
and `goal@common-development-workflow`. An existing workspace may already
supply both. Let the contributor request `--docs-only` explicitly so a
failed attempt to install tools cannot look like successful setup.

### Which branch should the gates check against?

Contributors can share local main through feature worktrees before
there is a remote or CI. Even after publication, another session may
have advanced main locally. Checking against origin/main could accept a
branch missing that contribution. Use local main for the commit range
and the ancestry check. A project integrating on a host should establish
the host's actual base in CI or configure its gates accordingly.

### When can the workspace be installed intact?

The Rust scaffold refuses a `Cargo.toml` at or above PATH, above PATH a departure argued here under
`design@create@init-follows-cargo-init`, since adding the maintenance crate to an
existing workspace or package is a design of its own, as `cargo init` refuses an existing package,
exit 101 in cargo 1.98.0, and cargo reads a `Cargo.toml` above PATH as
an enclosing workspace, which a `members` glob covering PATH would break with two workspace roots.
It refuses as well any of the files it writes that already exists: kept, an older cargo
configuration would leave the declared `cargo klarch` undefined. Otherwise it writes a virtual workspace, `xtask/` pinned to this version,
and the cargo aliases with the project's checkout variable; it lists `xtask` as a Component and
declares `cargo klarch` as the command unless `--command` gives one. It makes `.gitignore` ignore
`/target`, keeping every line of an existing one and appending under `# Added by klarch`, as
`design@create@init-follows-cargo-init` asks and `cargo init` appends `/target` under
`# Added by cargo`, measured with cargo 1.98.0 over a `.gitignore` holding `mine`; or it leaves the file as it is where `target/` is already ignored. In a
repository git decides whether the repository's `.gitignore` files cover `target/`, a negation or a
leading space included, as `design@create@init-command` asks it of the local instruction file;
outside one, under `--vcs none`, a line `target`, `target/`, `/target` or `/target/` does. This gives a new project the gates of the list
`design@gates@recommended-gate-list` recommends. The project can customise the list in xtask.

Keep the templates in `path@create@src/scaffold/` with the writer. Both
CLI and MCP use the same pinned binary. Dispatch the server before ordinary
project discovery so it owns its connection and reserves stdout. Compile
the exact maintenance source as an example and exercise the generated
aliases against the workspace crates to catch integration errors while
the corresponding versions are still unpublished.

- `relies-on` `design@create@init-follows-cargo-init`
- `relies-on` `design@create@init-command`

## `init` writes no CI workflow `subject:init-writes-no-ci-workflow`

A workflow assumes a host. Keep a tested example at
`path@create@src/scaffold/ci.yml` for projects using that host. Projects
choose whether to run CI and how to integrate it.

## `init` takes no contribution from an extension `subject:init-has-no-extension-hook`

An extension binary that dispatches `cli::init` writes a manifest holding none of the extension's
tables, and its first check reports each, with its repair, per
`design@model@an-extension-claims-its-manifest-tables`. The owner reported that a project with an
extension would not need to run `klarch init`, so a hook would serve no adoption the owner expects.

The rival, a hook through which an extension contributes its manifest tables to `init`, would add
to the extension interface for a case the check already reports with its repair.

- `relies-on` `design@model@an-extension-claims-its-manifest-tables`

## Preview adoption and retain verified legacy files for recovery `subject:setup-ownership`

A name in an old installer namespace is insufficient evidence of ownership.
The project may have adapted an instruction or added a sibling file. For
`setup --migrate`, examine only known paths, independently of the current
worker set. Reconstruct the template digest from installed bytes with LF
endings. For each substitution, hash the recorded number of literal bytes,
require the exact rendered command, then hash the original placeholder.
Hash the entire remainder. This distinguishes literal mentions of the
command even when the command also occurs in the text. Match against the
frozen SHA-256 digests of the 0.12.0 and final development templates. Those
are migration evidence only. Historical lookup still reads the tree itself.

Directories we create for ourselves are different. Everything in the
handbook and in the directories of our agent definitions is generated.
Refuse adoption when one already holds something, since the next generation
would delete it.

Move matching files intact into a fresh recovery directory under ignored
state. Leave all other paths alone. Inspect changed files and unfamiliar
installs in the main session. Only the owner can decide to discard unique
work. Replace an exact primer import with a pointer to AGENTS.md so that
project instructions remain usable under Claude. Preserve the rest of the
file. Follow `design@methodology@root-introduction` for the shared entry.

For a migration at the principal checkout root, move the ignored machine
file there only if its destination is free. A linked checkout cannot decide
what to do with another checkout's machine information. Refuse indexed
private destinations, nested Git repositories along the paths being
changed, redirected paths and nested ignore negations before writing.
Confirm effective coverage before moving private bytes.

Preview and apply each compute the proposed edits from the current tree.
Require exclusive use during apply. Recheck originals and replace ordinary
text through temporary files. Setup makes no transaction across files.
An interrupted apply can leave earlier edits and a partial recovery
directory. Inspect both before repeating it.

## Edit existing inputs by replacing the project name alone `subject:replace-input`

Use the setup writer for the root ignore file and Component list too.
A regular file can have another name outside the project. An in-place
write changed the second name in an initialization trial even though
the command never opened it. Replace the checked name after verifying
the contents again. Keep its file permissions. Check destination parents
from the project root down so a link, reparse point or nested repository
stops creation before a descendant is opened. Exclusive use still applies.

The writer syncs the temporary file and not its directory, which suits files
Git can restore. If something else will refer to a new file, sync the
directory too and save the reference last. A file nobody refers to is
harmless. A reference to lost bytes cannot be repaired.
