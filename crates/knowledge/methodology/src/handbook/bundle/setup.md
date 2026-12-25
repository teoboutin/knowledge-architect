# Adopt or upgrade knowledge-architect

The committed handbook works before the project builds. Read AGENTS.md
for the project introduction and pinned command. If the command fails,
check the selected checkout, Rust toolchain, Cargo aliases, workspace
membership, dependency pins and lockfile. The tools need Git 2.43 or newer. Consult machine notes when
present. Keep the last edition readable during repair. Verify which
version produced it before relying on version-specific advice.

Keep standing project instructions in the repository. Disable autonomous
harness memory for contracts that could change unnoticed. When upgrading
from docs/plans/milestones/ or docs/plans/specs/, follow the release's
instructions for moving plans to docs/work/. Move each continuing plan
separately.

For projects with generated register listings, preview their retirement
with `{{command}} migration registers`. Update links and repeat with
`--apply` to remove clean committed listings. Check any remaining local
changes. Use `{{command}} show register@work` to list working documents and
`{{command}} list issue` to find issues.

When adopting the workflow, introduce the project in
.knowledge-architect/handbook-src/project.md. Who uses it, what
do they want to accomplish and under what conditions? Use
[the handbook author’s guide](handbook:references/handbook.md) to
choose further local knowledge. Run `{{command}} generate` and check
the opening of AGENTS.md as a newcomer would.
During adoption, setup preserves existing project prose in
handbook-src/introduction.md. Move what agents need too into
project.md beside it.

## Describe the project layout

%% See `design@knowledge@project-map`.
Give each component and location a one-line purpose that helps a
contributor distinguish it from neighbouring parts of the project.
The project introduction explains the root.

In knowledge-architect.toml, replace bare directory strings in
`[project] components` with entries like the one below. Leave lists
of component names attached to individual registers unchanged.

```toml
components = [
    { path = "io", description = "Read and write measurements" },
]

[locations.notes]
path = "notes"
description = "Track questions about measurement procedures"
registers = ["issue"]
```

For a new component use `{{command}} new-component io --description "Read and write measurements"`.
After editing the manifest by hand, run `{{command}} generate` and
inspect the map in AGENTS.md. Check whether a newcomer could tell
where to look for shared constraints and local solutions.

## Choose a starting point

For a standalone installation choose the release you intend to use.
Install its binary with `cargo install knowledge-architect --version '=X.Y.Z' --locked`
after replacing X.Y.Z. Check `klarch --version` and `klarch init --help`.
Use a version that includes the capabilities this project needs.

| The project | Where to start |
| --- | --- |
| New, in Rust | [Start a new Rust workspace](#start-a-new-rust-workspace) |
| Already has a Cargo.toml | [Adopt in an existing Cargo workspace](#adopt-in-an-existing-cargo-workspace) |

We do not support projects without Rust. You can try the tools there with
`klarch init --docs-only`, at your own risk.

`klarch init` refuses a directory that Git ignores, such as one for
trials inside another project. Pass `--vcs git` to give the new
project a repository of its own there.

If `init` stops part way, follow its last message. Remove only files it
lists as `wrote`. It lists a file of yours as `kept` or `extended`.
If the run was killed and printed no list, look at each file before you remove it.
Your AGENTS.md and .gitignore are still in place.

### Start a new Rust workspace

Run `klarch init PATH` outside existing Cargo workspaces. This supplies
an unpublished maintenance crate, pinned dependencies and Cargo aliases.
When it creates a repository, it starts on main and leaves the first
commit to you.

Run `cargo klarch check` in the new workspace. Inspect the files and
include Cargo.lock in the initial commit. Then run `cargo x gates`.
Both the gates and feature worktrees need a commit to start from. The
generated gates compare a contribution with the branch that `base`
names under `[project]` in knowledge-architect.toml. It is local main in a
new project. In an existing repository without a main branch, `init`
chooses another and says which.

### Adopt in an existing Cargo workspace

Run `klarch init --docs-only PATH` to add the handbook and records.
This leaves the Rust workspace and its tooling to you. To try the
default tools, create a separate example outside your workspace with
`klarch init`. To bring them into the project,

1. Copy the example's xtask/ directory and list it as a workspace
   member. Reconcile any existing maintenance commands. If the project
   is a single package, add a `[workspace]` table with that member to
   its Cargo.toml.
2. Merge the example's .cargo/config.toml, both `[alias]` and `[env]`.
   The variable in `[env]` lets Cargo rebuild xtask when two checkouts
   share one target directory. Without it the tools can refuse to run,
   saying they were built from another checkout. Rename the variable
   after your project there and in xtask/src/main.rs.
3. In knowledge-architect.toml set `command = "cargo klarch"` under
   `[project]` and checker-version to the release pinned by xtask.
4. Run `cargo klarch new-component xtask --description "Run the project's tools"`
   to put xtask on the project map. It keeps the README you copied.
5. Run `cargo klarch generate` and `cargo klarch check` from the workspace.
   Inspect generated changes and commit them with the workspace
   lockfile. Then run `cargo x gates`.

Check which branch actually receives contributions. If it is not main,
change `base` under `[project]` in knowledge-architect.toml and run
`cargo klarch generate`. A CI checkout must have that base available
when running the gates.

With a base such as `origin/main`, contributions meet on the remote, and
Contribute explains how to push them there. If a host integrates your
changes instead, for example through pull requests, [replace that
procedure](handbook:references/handbook.md#replace-a-contribution-procedure)
with yours.

### Decide where contributions meet

Use local main for integration only when all concurrent work shares
one principal checkout and its linked worktrees. Independent clones
can each accept a change without seeing what the other has accepted,
even on one machine. For concurrent development from several clones,
agree on a shared branch of a remote and set `base` to it before starting.

### Check the contribution procedures

Read the generated AGENTS.md and [Contribute](handbook:methods/contribute.md).
Try the worktree command after the first commit. It requires Git to
ignore the target/ directory of the project, in any language. `init`
adds the line /target to .gitignore. A project adopted another way
adds it by hand.

A documentation-only installation provides neither the maintenance
crate nor its gates. Check the actual verification command in a feature
worktree. If the project uses different procedures, [replace the relevant
instructions](handbook:references/handbook.md) before relying on them.

### Choose the project command and authority

The handbook names the command that `command` under `[project]` in
knowledge-architect.toml gives, or `klarch` without that line. If the
project runs the tools another way, such as through a script of its own,
change the line and run `generate` with that command. Inspect existing
paths and preserve local work before adopting. Establish who can decide on
publication, services billed separately, pushes and merges. Put what the owner reserves, and what they permit
for good, such as merging without asking, in the project introduction. Resolve uncertain ownership with
the owner before an irreversible change.

For a custom maintenance binary, pass its linked library inventory
and extensions to `cli::Embedding::dispatch`. For any gates invoking the
checker, give `Checker` the binary's package and the arguments that come
before a checker command, such as `klarch`. A project can
configure the gates library independently. Keep checkout-sensitive builds
separate or arrange for Cargo to rebuild when the checkout changes.

%% See `design@methodology@session-reports`.
### Do you want to follow how the work goes?

After substantial work an agent can leave a
[short report](handbook:references/retrospective.md#leave-a-short-report) on how it went. The owner can browse
them and notice trends over time. Agents write them once a directory is named. Ask the owner whether they want that, and where. A directory outside the repository
keeps the reports private. Name it in the project introduction. If it exists only on one machine, name it in
.knowledge-architect/local.md, or let the owner put it in their personal instructions. Those of one harness do not reach another.

%% The one list an adopter sees. See `design@knowledge-architect@ask-by-reliance`.
## What does a project have to arrange?

`klarch init` arranges most of this for a new project. Go through it when you
adopt in an existing one, and again when a changelog names a new requirement.

| Arrange | What needs it | Without it |
| --- | --- | --- |
| Git 2.43 or newer | Every command | An older Git can fail with a message of its own |
| A first commit | `worktree`, `commits`, `history` and the gates | They refuse or fail |
| knowledge-architect.toml, with `checker-version` equal to the version you run | Every command except `init` and `mutate`. `history` and `transcript` also work where there is no such file. | They refuse and say how to move the pin |
| `base` under `[project]`, the branch your work merges into, such as `main`. Choose `origin/main` when several clones share it. If a host merges for you, also replace the integration procedure. | `history`, the gates, `commits` with `refuse-branch-shas`, and the commands printed in AGENTS.md and Contribute | They compare with `main`, and `history` asks for `--base` |
| The same name for that remote in every clone | The same | The base is not found in the clone that differs |
| Git ignores `target/`, also in a project without Cargo | `worktree`, the gate `clean`, rewriting history | They refuse. Add `/target` to .gitignore. |
| Git ignores the worktrees/ directory under .knowledge-architect/ | `worktree`, `check` | They refuse or report it. If the project is in a subdirectory of its repository, add the rule at the top too, since the worktrees go there. |
| One version for `knowledge-architect`, `knowledge-architect-gates` and, if you use it, `knowledge-architect-mutate` in xtask/Cargo.toml | The gates and mutation testing | `check` reports it, if Cargo.lock is in the project and Git does not ignore it. Otherwise nothing tells you, and an older gates library can lack a gate and still pass. To keep another version on purpose, list Cargo.lock under `skip-files` in `[walk]`. `check` then compares none of them, and your extensions do not receive that file. |
| Commits with one parent on your branch | Rewriting history | It refuses |
| Linux, for the development workflow | The advice in the methods | The tools build and the gates run on Windows and macOS too. Some advice, such as how to find a process left behind, works on Linux alone. |
| A harness that delivers AGENTS.md and lets agents write to their scratch directory | Every method | See [Can agents work in this environment?](#can-agents-work-in-this-environment) |

Some projects check out in CI with little history. The gates then need the
base as well, and enough history to find where the branch left it.

## How far should a development build be optimised?

Optimise the dependencies in any case, with `opt-level = 1` under `[profile.dev.package."*"]` in the root
Cargo.toml, as `klarch init` does. An edit of your own does not rebuild them. Your own crates are worth optimising
if the tests do heavy work in Rust code, and not if they mostly start other programs. If the tests feel slow, or have changed much,
you can compare the two. Edit inside a function, then time the build of the tests and one run of them, with
`CARGO_PROFILE_DEV_OPT_LEVEL=1` in the environment and without it, each with a target directory of
its own. If CI builds your crates from nothing each time, look at its time too.

## Can the harness see a failed check?

Try `false | cat` in a shell launched by the harness. Inspect the
pipeline's exit status. A zero means the successful last command
can hide an earlier failure. Where the shell supports it, configure
the harness to enable `set -o pipefail` in each shell. Try the same
example in a fresh invocation and check for a nonzero status.

For example, for a harness starting Bash, try passing the environment
variable `SHELLOPTS=pipefail` to the new shell. In a Claude Code project
using .claude/settings.json, the corresponding setting is
`{"env": {"SHELLOPTS": "pipefail"}}`. Merge it with existing settings.
Setting it in front of a single command does not work. Bash refuses the
assignment and runs the command without it.
Try the example from an agent the harness launches too.

A filter such as `head` can exit early, causing the producer to receive
a broken pipe. With pipefail this can look like a failed check. So can a
`grep` that finds nothing.

A tool may still refuse a pipe, and a filter can hide diagnostics.
To inspect a long report, redirect output to a regular file, check
the command's status, then read the file.

## Make the first contribution possible

Discuss enough [foundations](handbook:references/foundations.md) to guide
initial work. Keep empty register homes ready for discoveries.
Write goals in docs/goals.md. Declare shared principles and assumptions
inside the design subjects that explain them. `{{command}} generate` collects
them into docs/principles.md and docs/assumptions.md for reading.

For an
existing project locate earlier material, investigate callers and behaviour
and ask the owner about consequential gaps. The owner chooses how much
older knowledge to recover. An empty record provides little evidence
that no constraints exist.

Put project guidance in the [editable sources](handbook:references/handbook.md).
Record machine-specific information in the ignored local file named in
AGENTS.md. Keep credentials outside project guidance.

List in knowledge-architect.toml the harnesses contributors use, for example

```toml
[agents]
harness = ["claude", "codex"]
```

Without this table the project uses Claude Code alone. `{{command}} generate`
publishes an agent for each worker role in .claude/agents/knowledge-architect/
and .codex/agents/knowledge-architect/ to match. Commit them, and keep both
directories out of the ignore rules.

Git cannot look inside an ignored directory. If the project ignores
.claude/, ignore its contents instead and add an exception.

```gitignore
.claude/*
!.claude/agents/
```

The generator owns everything in both directories of agents. Put the
project's own agents beside them. Agents get the permissions of the session
that launches them, and the project is responsible for suitable isolation.
Verify the setup from a fresh checkout by reading the introduction,
following links to local additions and running the pinned check.

%% See `design@knowledge-architect@supported-clients`.
### Can agents work in this environment?

Verify each harness actually delivers AGENTS.md at startup.

- **An existing CLAUDE.md** or CLAUDE.local.md, in the project or in a
  directory above it, keeps Claude Code from reading AGENTS.md unless it
  imports the file with `@AGENTS.md`. Prefer a single source. Move
  what every contributor needs into handbook-src/project.md and what
  concerns the main session into handbook-src/introduction.md. Run
  `{{command}} generate`, check AGENTS.md and remove CLAUDE.md. Personal
  notes about one machine go into the ignored .knowledge-architect/local.md.
  A file above the project may serve other projects. Leave it in place and
  ask its owner how to make AGENTS.md reach this one.
- **A long AGENTS.md** can lose its end in Codex, which stops at 32 KiB by
  default. The lists of methods and references come last. Shorten
  the project's own introduction or raise `project_doc_max_bytes`.
- **Codex needs to trust the project** before it uses the agents defined
  there. Otherwise it reports an unknown agent type, as it does when the
  table above leaves out `codex`.
- **An agent has to be able to write** to its scratch directory and to the
  checkout it is assigned. `{{command}} worktree take` prints both. They
  lie outside a feature worktree. In Codex an agent gets
  the sandbox of the session that launches it, and a definition cannot
  widen it. With `workspace-write`, a session started in a feature worktree
  could write to neither directory in our trial. One started in the
  principal checkout could write to both. The project decides how to
  allow this.
- **Agents share the memory of the session.** On a Linux desktop with systemd,
  one process that exhausts it can end the terminal and the main session with
  it. If agents build in parallel, consider running heavy builds in a scope
  with a limit, for example
  `systemd-run --user --scope --expand-environment=no -p MemoryMax=8G -- <command>`.
  The Codex sandbox refuses this.

Once agents can write there, try it. Launch an investigator on a small question from a feature
worktree. Check that it has its role and the project map, and that its
report arrives.

## Upgrade deliberately

Compare the generated checkout and integration procedures with the
project's actual workflow. If a host receives changes, replace local
integration before anyone follows the new edition. Check what starting
revision a fresh task will see after a merge on the host.

Read intervening migration notes. Once the pin is edited and `cargo fetch` has
run, `{{command}} changelog knowledge-architect --from <old version>` prints
them. If the project's own tools no longer compile, read CHANGELOG.md in the
source of each package, which `cargo fetch` put under `registry/src` in Cargo's
home directory. Check which consumers, generated files and old data are affected. Align the executable, project pin, maintenance
dependencies and lockfile. Finish active operations before an incompatible
state change. Run `{{command}} setup --handbook` to preview adoption of
the committed edition. Inspect the proposed ownership and additions.
Repeat with `--apply` when ready. The generator owns the root entry, the
handbook directory and the two directories of agent definitions. Edit the sources instead. If AGENTS.md is a
symlink, inspect its target and preserve any shared content before
replacing the link with a regular file. Review the imported introduction
for duplicate headings and stale instructions.

Distinguish mechanical conversion from judgement. For instance, inventory
old rejected alternatives and references, then ask which tradeoffs explain
a current choice. `{{command}} check` names each old home until it is
gone. Read what it holds before you delete it. See
[whether the record itself could have been invented](handbook:references/knowledge/recovery.md#could-the-record-itself-have-been-invented)
before you judge any entry. Inspect converted
material and repair references. Run `{{command}} generate`, inspect differences and run
`{{command}} check`. Verify affected behaviour from the consumer's side.
Reread the generated introduction and changed methods you are using.
A session already in progress may still be following the previous
edition. Widen the investigation when consequences are pervasive or
hard to bound.

### What does the generator leave to you?

- **Instructions of your own that still teach the old edition.** `{{command}} check` does not notice
  a command or a term that is gone, nor a link to a heading or a page named in plain words that is. Take the names that the migration notes
  retire and search for them in your additions and introduction, in
  the other files of .knowledge-architect/, and in scripts and CI. Look at .knowledge-architect/local.md in the principal
  checkout. Git ignores it, so your worktree has no copy and Git cannot restore it. Tell the owner what you change there. The
  owner's personal instructions can hold old names too. Tell the owner about those and
  leave the edit to them.
- **The review.** An upgrade can rewrite thousands of generated lines, and a reviewer who starts
  there may have no attention left for your own text. Leave the diff of the handbook directory and of the two directories of agent
  definitions out. `check` compares them with the edition you installed. Keep AGENTS.md in,
  since it holds your introduction. Ask whether your additions still agree with the new page they are added to.
- **What waits until after the merge**, such as reading old designs again. Open an issue for
  it and tell the owner at the merge. Nobody goes back to a commit message to find work, and an issue reminds nobody.
