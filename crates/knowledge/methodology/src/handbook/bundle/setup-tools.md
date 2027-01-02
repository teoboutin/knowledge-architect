# Install the tools and arrange what they need

[Setup](handbook:methods/setup.md) says what to settle with the owner, and how to upgrade. This page has the technical part.

## A project command does not start

The committed handbook can be read before anything builds. If the shell does not find `klarch`, install the version that
`checker-version` names in knowledge-architect.toml. Otherwise check the selected checkout, the Rust toolchain, the Cargo aliases,
the workspace members, the pinned versions and the lockfile. Read .knowledge-architect/local.md if there is one. Then go through
[what a project has to arrange](#what-does-a-project-have-to-arrange).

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
project a repository of its own there. Below a Cargo.toml, `init` works only with `--docs-only`.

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
changes instead, for example through pull requests, read [how to replace that
procedure](handbook:references/handbook.md#replace-a-contribution-procedure)
and put yours in its place.

## If the project already has an AGENTS.md or a CLAUDE.md

`klarch init` keeps the text of an earlier AGENTS.md in .knowledge-architect/handbook-src/introduction.md, where it directs the main
session. `{{command}} setup --handbook` does the same in a project that has a knowledge-architect.toml and no handbook yet. Try it without
`--apply` first. The generator owns AGENTS.md from then on.

Move what every agent needs into project.md beside it, and look for headings that now appear twice. Then
[compare what remains with our methods](handbook:methods/setup.md#compare-the-projects-instructions-with-ours). If AGENTS.md is a symlink, save what its
target holds before you replace it with a regular file. If the project has a CLAUDE.md, read
[whether agents can work in this environment](handbook:references/setup/harnesses.md#can-agents-work-in-this-environment).

## Decide where contributions meet

Use local main for integration only when all concurrent work shares
one principal checkout and its linked worktrees. Independent clones
can each accept a change without seeing what the other has accepted,
even on one machine. For concurrent development from several clones,
agree on a shared branch of a remote and set `base` to it before starting.

If a host merges for you, do this before anyone follows the handbook, since the default procedure moves local main first.
Check too where the next task starts. After a merge on the host your local main is behind, and a worktree made from it
lacks what was merged. Say in the procedure how to refresh it.

## Check the contribution procedures

Read the generated AGENTS.md and [Contribute](handbook:methods/contribute.md).
Try the worktree command after the first commit. It requires Git to
ignore the target/ directory of the project, in any language. `init`
adds the line /target to .gitignore. A project adopted another way
adds it by hand.

A documentation-only installation provides neither the maintenance
crate nor its gates. Check the actual verification command in a feature
worktree. If the project uses different procedures, read [how to replace the relevant
instructions](handbook:references/handbook.md#replace-a-contribution-procedure), and do so before you rely on them.

## Choose the project command

The handbook names the command that `command` under `[project]` in
knowledge-architect.toml gives, or `klarch` without that line. If the
project runs the tools another way, such as through a script of its own,
change the line and run `generate` with that command.

For a custom maintenance binary, pass its linked library inventory
and extensions to `cli::Embedding::dispatch`. For any gates invoking the
checker, give `Checker` the binary's package and the arguments that come
before a checker command, such as `klarch`. A project can
configure the gates library independently. Keep checkout-sensitive builds
separate or arrange for Cargo to rebuild when the checkout changes.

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

### Where does the record begin?

Keep the empty register homes that `init` writes, ready for discoveries.
Goals are in docs/goals.md. Declare shared principles and assumptions
inside the design subjects that explain them. `{{command}} generate` collects
them into docs/principles.md and docs/assumptions.md for reading.

## What does a project have to arrange?

%% The one list an adopter sees. See `design@knowledge-architect@ask-a-project-only-what-we-rely-on`.
`klarch init` arranges most of this for a new project. Go through it when you
adopt in an existing one, and again when a changelog names a new requirement.

| Arrange | What needs it | Without it |
| --- | --- | --- |
| Git 2.43 or newer | Every command | An older Git can fail with a message of its own |
| A first commit | `worktree`, `commits`, `history` and the gates | They refuse or fail |
| knowledge-architect.toml, with `checker-version` equal to the version you run | Every command except `init` and `mutate`. `history` and `transcript` also work where there is no such file. | They refuse and say how to move the pin |
| `base` under `[project]`, the branch your work merges into, such as `main`. Choose `origin/main` when several clones share it. If a host merges for you, also replace the integration procedure. | `history`, the gates, the commands printed in AGENTS.md and Contribute, and `commits`, which refuses the hash of a commit of your own branch, since a rebase replaces it | The gates and the printed commands compare with `main`, `history` asks for `--base`, and `commits` says that it did not look for such hashes |
| The same name for that remote in every clone | The same | The base is not found in the clone that differs |
| Git ignores `target/`, also in a project without Cargo | `worktree`, the gate `clean`, rewriting history | They refuse. Add `/target` to .gitignore. |
| Git ignores the worktrees/ directory under .knowledge-architect/ | `worktree`, `check` | They refuse or report it. If the project is in a subdirectory of its repository, add the rule at the top too, since the worktrees go there. |
| One version for `knowledge-architect`, `knowledge-architect-gates` and, if you use it, `knowledge-architect-mutate` in xtask/Cargo.toml | The gates and mutation testing | `check` reports it, if Cargo.lock is in the project and Git does not ignore it. Otherwise nothing tells you, and an older gates library can lack a gate and still pass. To keep another version on purpose, list Cargo.lock under `skip-files` in `[walk]`. `check` then compares none of them, and your extensions do not receive that file. |
| Commits with one parent on your branch | Rewriting history | It refuses |
| Linux, for the development workflow | The advice in the methods | The tools build and the gates run on Windows and macOS too. Some advice, such as how to find a process left behind, works on Linux alone. |
| A harness that delivers AGENTS.md and lets agents write to their scratch directory | Every method | See [Can agents work in this environment?](handbook:references/setup/harnesses.md#can-agents-work-in-this-environment) |

Some projects check out in CI with little history. The gates then need the
base as well, and enough history to find where the branch left it.

## How far should a development build be optimised?

Optimise the dependencies in any case, with `opt-level = 1` under `[profile.dev.package."*"]` in the root
Cargo.toml, as `klarch init` does. An edit of your own does not rebuild them. Your own crates are worth optimising
if the tests do heavy work in Rust code, and not if they mostly start other programs. If the tests feel slow, or have changed much,
you can compare the two. Edit inside a function, then time the build of the tests and one run of them, with
`CARGO_PROFILE_DEV_OPT_LEVEL=1` in the environment and without it, each with a target directory of
its own. If CI builds your crates from nothing each time, look at its time too.
