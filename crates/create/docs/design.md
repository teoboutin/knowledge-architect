# Design

How create is built, and why.

## Creating a project and adding a Component

### `init` creates a project: its manifest, the installed set, and every document and home the check requires, ending as `check --fix` ends, but under `--vcs none` outside every git worktree, where it stops after the install `##init-command`

`klarch init` writes the manifest, pinned to the version of the binary that runs it, listing each
`--component <DIR>`, DIR relative to PATH, as a Component, then every document the root Component,
each Component it lists and the plans directory owe, then ends as
`check --fix` does, through its code: once phases 1 to 3 find nothing, it installs the shipped set
and writes the indexes, and runs the check again, whose verdict is the run's. Outside every git worktree, under
`--vcs none`, it installs the shipped set and stops there, saying what comes next: the indexes and
the check read git's listing, per `design@git@failed-git-is-an-error`, and the install reads none.
Every project gets the anchored line `/.knowledge-architect/worktrees/` in its own
`.gitignore`. In a repository the rule must also take effect, so a later negation can
require appending it again. A broader rule alone would let a project omit the declaration
its check requires. Outside git, under `--vcs none`, only the exact line counts.
When PATH lies below an existing checkout, `init` writes inside PATH alone. The shared
pool still needs coverage at the principal checkout root before allocation.

Under the `claude` harness, which the manifest it writes always declares, `init` also
makes git ignore `CLAUDE.local.md` at the root, per `design@check@local-file-ignored`.
In a repository the same question as `design@check@local-file-asked-of-gitignore-files`
allows an ancestor's `.gitignore` to cover that file. Outside one, a line
`CLAUDE.local.md` or `/CLAUDE.local.md` does. Under `--rust` it also covers `/target`.

The project's `.gitignore` keeps every byte, as `design@create@init-keeps-existing-files`
keeps a hand-written document. An existing file gains missing lines under
`# Added by klarch`, per `principle@a-tool-s-writes-lose-nothing-the-project-wrote`.
A symlink, a directory or text that is not UTF-8 refuses the run before its first write.
No directory of audit reports or of retrospective analyses, and no roadmap, is written: each is
created when first needed. A project created from nothing is the target
`goal@every-target-project-can-adopt-it` puts first, and its creation is where a person
or an agent starts: without the command, every
file `klarch init` lists as `wrote` but the installed ones and the manifest is written by hand
before the first check passes.

The rival, `check --fix` creating the missing documents, is out on
`principle@safe-fix-definition`: a README is neither an installed file nor a generated one. The
list of what is written is not a second list: it is `Manifest::required_documents`, the register
homes `Anchors::of` gives, and the plans directory's README by the rule the check uses for it, so a
change of what a Component carries reaches `init` with no edit to it, per
`principle@one-question-one-command`. What each document starts with is
`principle@nothing-of-a-project-is-compiled-in`'s.

**Relies on:**

- `principle@safe-fix-definition`
- `design@check@local-file-asked-of-gitignore-files`
- `design@check@local-file-ignored`
- `design@git@failed-git-is-an-error`
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
- `principle@one-question-one-command`

### `init` follows `cargo init` wherever no argument departs from it `##init-follows-cargo-init`

Rust is the language of every project knowledge-architect serves, per
`goal@serves-one-kind-of-project`, and `cargo init` is the command its users already type to start a
project. Following `cargo init`'s usage as far as possible carries a user's habits over to `init`: a
choice about `init` that `cargo init` already makes is made the same way unless an argument departs
from it. This argument may shape later changes of `init`. The members today are the name and PATH of
`design@create@init-name-and-path`, the absence of a prompt of
`design@create@init-asks-no-confirmation`, the repository and `--vcs` of
`design@create@init-runs-git-init`, and the `.gitignore` append and the refusal of an existing
package of `design@create@rust-scaffold`. The departures, each argued in the head that makes it: the
refusal of a directory holding files outside a worktree, and `--vcs` restricted to two values, in
`design@create@init-runs-git-init`; the refusal of a `Cargo.toml` above PATH, in
`design@create@rust-scaffold`.

### `init` takes a PATH, created when missing, and names the project after its basename, as `cargo init` does `##init-name-and-path`

`klarch init [PATH] [--name <NAME>]`: PATH is `.` by default, and is created with its parents when
it does not exist; the name is PATH's basename unless `--name` gives one. Per
`design@create@init-follows-cargo-init`, `cargo init` is the command a Rust user already types for
this act, and `git init` uses the same word for a repository: `cargo init d` creates `d/` when it
does not exist, measured with cargo 1.98.0. `bootstrap <name>`, the rival, named the same act in a
word neither of them types for it.

**Relies on:**

- `design@create@init-follows-cargo-init`

### `init` declares the project's command at creation when `--command` names one `##init-declares-the-command`

`--command <CMD>` writes `[project] command` into the manifest `init` creates, per
`design@check@declared-command`. It serves a project whose command is neither `klarch`, the default
where none is declared, nor the `cargo klarch` that `--rust` declares, such as a script the project
keeps in its own tree. The rival, no flag, leaves such a project to edit
the manifest by hand after its creation, and a command left undeclared is the default, which no
check reports, so the messages and the installed files name a command that project does not run.

**Relies on:**

- `design@check@declared-command`

### `init` refuses a project name that begins with the installer's prefix `##init-refuses-the-installer-s-prefix`

A name that begins with `knowledge-architect-` is refused, exit 2, before any write: a project's
own skills take its name and a hyphen as their prefix by default, per
`design@agent-skills@project-name-prefix`, and under that name the prefix is the installer's
namespace, whose files every install deletes. The name `knowledge-architect` itself is accepted,
since its prefix, `knowledge-architect-`, is the namespace only with the hyphen.

**Relies on:**

- `design@agent-skills@project-name-prefix`

### `init` asks for no confirmation, and every refusal comes before its first write `##init-asks-no-confirmation`

`init` reads no input. It refuses, exit 2, having written nothing, on anything at the manifest's
path, a name the manifest's parse complains of, a destination that is not a regular file or lies
under one, the installed set's destinations included, two destinations that overlap, an `index.md`
already at a generated path, whose text the index writer would replace without this tool having
generated it, a PATH that lies under a file, is a dangling symlink or lies in a `.git`
directory, a PATH or a Component git ignores, whose files the check would read as missing with no
repair but the rule, and the refusals of git, of the project's name and of `--rust`; once every
file is written it prints the absolute root and one line per file. Each file is created only where nothing stands, so one that appears during the run is
kept as well. A
prompt guards against a loss, and a run that refuses before any write and overwrites no
hand-written file outside the installer's namespace loses nothing an install would not, which is
the argument of `design@check@index-takes-no-dry-run`: the worst a mistaken run does is add files,
and install the shipped set as `design@check@owned-namespace-check` lets every install do. The checker's binaries run blind, as gates, per
`design@cli@arguments-parse-through-clap`, and an agent's shell has no terminal, so a prompt
either blocks or is answered by a flag every caller passes. `cargo init` asks nothing either,
which `design@create@init-follows-cargo-init` makes a ground:
`cargo init </dev/null` in cargo 1.98.0 prints no question and exits 0. Once files are written a
failure exits 1, not 2, which promises a run that touched nothing, as
`design@check@fix-refusal-mixed-state` keeps it for `check --fix`. The one exception is a stdout
closed early, which ends every command with 2, per `principle@exit-code-ladder`; `check --fix`
completes such a run.

**Relies on:**

- `design@create@init-follows-cargo-init`
- `design@check@owned-namespace-check`
- `design@cli@arguments-parse-through-clap`
- `design@check@index-takes-no-dry-run`

### `init` keeps a hand-written document that exists, so it serves an existing project `##init-keeps-existing-files`

A README.md, a CLAUDE.md or a register home that exists, in either shape of its register, is kept
byte for byte and listed as `kept`; the check then reports what it lacks, such as the primer's
import line. The installed set is the install's, and the install writes and deletes there, per
`design@check@owned-namespace-check`: inside a worktree as `check --fix` repairs it, from git's
listing, and outside one as `install-agent-skills` does. `init` serves an existing project, which
`goal@every-target-project-can-adopt-it` admits beside a new one, and the owner reported an existing
project the owner would migrate; refusing whenever a destination exists would leave every such
project with the hand procedure. A manifest at PATH still refuses the run: that project exists, and
`new-component` is what extends it.

### Outside every git worktree, `init` creates a repository in a new or empty directory, and refuses one holding files unless `--vcs` decides `##init-runs-git-init`

The rule over PATH and `--vcs <git|none>`:

| PATH | no `--vcs` | `--vcs git` | `--vcs none` |
| --- | --- | --- | --- |
| inside a worktree | no `git init` | `git init` at PATH, unless PATH holds `.git` | no `git init` |
| outside, new or empty | `git init` | `git init` | no `git init`; the agent files, no index, no check |
| outside, holding files | refused, exit 2 | `git init` | no `git init`; the agent files, no index, no check |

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

The designs this decision did not keep: `rejected@create@init-git-init-anywhere-outside-a-worktree`
and `rejected@create@init-refused-outside-a-repository-root`.

**Relies on:**

- `design@create@init-follows-cargo-init`
- `design@model@git-supplies-the-walk`
- `design@git@failed-git-is-an-error`

### `new-component` adds a Component behind the writer gate, writing what the check requires of it `##component-command`

`klarch new-component <DIR>` runs inside a located project and behind the writer gate, so over a
model phases 1 to 3 find incomplete it refuses, exit 2, writing nothing, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`. DIR is relative to the working directory, inside the root,
and is written relative to the root with `/` separators. A DIR in a `.git` directory, which no walk
reads, in the ignored `.knowledge-architect/worktrees/` at the project root, or in the
installer's namespace, whose files every install deletes, is refused by `new-component`
and `init --component` alike. Even before `init` writes the ignore rule, it knows that the
walk would miss those files. The command writes the Component's required
documents and the home of every register it carries, through the code `init` uses, and ends as
`init` ends. A register declared `opt-in` is not guessed: the user names the Component in its
`components`, and the check reports the home. It writes no goals home, since the root alone
carries the register `goal`, per `design@model@goal-register-carried-by-the-root-alone`. What a Component owes
beyond its files, its purpose and the record a split moves into it, is no command's to write:
`skill@knowledge-architect-component-creation` states it.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`

### The manifest is edited with a format-preserving editor, and parsed before it is written `##component-manifest-edit`

`new-component` appends DIR to `[project] components` with `toml_edit`, which keeps every byte it
does not change, comments included, then parses the edited text with `Manifest::parse` and refuses
with its first complaint, such as a DIR named like the project, which names two anchors, before
writing anything. A manifest written with `\r\n` line breaks keeps them. The manifest is
hand-written and carries the reasons beside its rows, and the
`toml` crate, which `model` reads it with, holds no comment in a value it writes back: its `Table`
is a map of values, as its source under the cargo registry shows. Printing the line for the user to
add was the rival: the command could then not finish in one run.

### `init --rust` writes the setup skill's maintenance crate, workspace and aliases `##rust-scaffold`

`--rust` refuses a `Cargo.toml` at or above PATH, above PATH a departure argued here under
`design@create@init-follows-cargo-init`, since adding the maintenance crate to an
existing workspace or package is a design of its own, as `cargo init` refuses an existing package,
exit 101 in cargo 1.98.0, and cargo reads a `Cargo.toml` above PATH as
an enclosing workspace, which a `members` glob covering PATH would break with two workspace roots.
It refuses as well any of the files it writes that already exists: kept, an older cargo
configuration would leave the declared `cargo klarch` undefined. Otherwise it writes the snippets of
`design@agent-skills@rust-templates-one-home`: a virtual workspace, `xtask/` pinned to this version,
and the cargo aliases with the project's checkout variable; it lists `xtask` as a Component and
declares `cargo klarch` as the command unless `--command` gives one. It makes `.gitignore` ignore
`/target`, keeping every line of an existing one and appending under `# Added by klarch`, as
`design@create@init-follows-cargo-init` asks and `cargo init` appends `/target` under
`# Added by cargo`, measured with cargo 1.98.0 over a `.gitignore` holding `mine`; or it leaves the file as it is where `target/` is already ignored. In a
repository git decides whether the repository's `.gitignore` files cover `target/`, a negation or a
leading space included, as `design@create@init-command` asks it of the local instruction file;
outside one, under `--vcs none`, a line `target`, `target/`, `/target` or `/target/` does. This is the
shape of `design@agent-skills@xtask-pins-checker`, and it gives a new project the gates of the list
`design@gates@recommended-gate-list` recommends, a gate being a tool whose generic part
`goal@generic-tools-and-procedures-are-shipped` has shipped so that it serves each target project that carries out its activity.

**Relies on:**

- `design@create@init-follows-cargo-init`
- `design@agent-skills@xtask-pins-checker`
- `design@agent-skills@rust-templates-one-home`

### `init --rust` writes no CI workflow `##init-writes-no-ci-workflow`

The setup skill's block for a CI workflow is the one snippet of
`design@agent-skills@rust-templates-one-home` that `init --rust` does not write: a workflow file
assumes a host, and the setup skill's block stays the route to one.

### `init` takes no contribution from an extension `##init-has-no-extension-hook`

An extension binary that dispatches `cli::init` writes a manifest holding none of the extension's
tables, and its first check reports each, with its repair, per
`design@model@an-extension-claims-its-manifest-tables`. The owner reported that a project with an
extension would not need to run `klarch init`, so a hook would serve no adoption the owner expects.

The design this decision did not keep: `rejected@create@init-extension-hook`.

**Relies on:**

- `design@model@an-extension-claims-its-manifest-tables`

### Preview adoption and retain verified legacy files for recovery `##setup-ownership`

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
