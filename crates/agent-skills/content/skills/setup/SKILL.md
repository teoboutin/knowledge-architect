---
name: knowledge-architect-setup
description: MUST use when a project adopts the knowledge-architect workflow, after the first install has run, and when a project moves its pin of the checker to another version. Covers how the checker is pinned and run, the declared command, the manifest, its Components and the registers it declares, the documents and register homes each Component carries, the primer's import line, the project's rows of the knowledge table, the project's skill prefix, what knowledge-architect asks of a project and how each ask is verified, the gates convention, what happens to the documentation the project already has, and, in a Rust project, the maintenance crate, its aliases, its gates and its continuous integration.
---

# Setting up

Scope: making a project conformant to the workflow, from a manifest the first install accepted to
a tree over which `{{command}} check` passes, with the owner's goals stated. And moving the pin of
the checker to another version.

Not covered here: **stating the goals**, `skill@knowledge-architect-goal-setting`; **moving the
existing documentation into the new homes**, which is planned work of its own
(`skill@knowledge-architect-setup@existing-documentation`); **writing the project's own skills**,
`skill@knowledge-architect-agent-configuration`.

**Reaching this skill.** `klarch init [<path>]`, run by whoever creates the project, writes
what this skill starts from: the manifest below, pinned to the version of the binary that runs it,
the installed files, and every document and register home the check requires, holding no entry;
`--component <dir>` adds a Component, and `--rust` the maintenance crate of
`skill@knowledge-architect-setup@rust-project`. It overwrites no hand-written file outside the
installer's namespace. By hand, the smallest manifest the install accepts is the file
`knowledge-architect.toml` at the project's root,
where `<version>` is the version of the checker the project runs, as
`skill@knowledge-architect-setup@pin-the-checker` says:

```toml
[project]
name = "<project name>"
checker-version = "<version>"
components = []

[walk]
skip-dirs = []
skip-files = []
exclude = []
```

After the first install, `{{command}} check` lists what the project still owes, each with its
repair. That list is this skill's work list. A run reports the first phase that finds anything and
judges no later phase, so the check runs again after each repair until it passes.

**Setting up is done with the owner.** Every step that writes a durable statement on the owner's
behalf is shown to the owner first: the Components, the goals, the place of each existing document
that no row of the knowledge table settles,
and each choice below that changes the project's build or a file it already has. A run without
the owner, such as a trial, makes those choices itself, except the goals, which only the owner
states: such a run writes no goal, and leaves the root's goals home with no entry, awaiting the
owner's.

## What knowledge-architect asks of a project {{slug:asks-of-a-project}}

%% The rule of what becomes an ask is `principle@ask-by-reliance`, this list is
%% `design@agent-skills@asks-stated-in-installed-text`, and its verification by reading is
%% `principle@ask-checked-where-cheaper` and
%% `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`. The ignored `target/` is
%% `design@worktree-pool@clean-under-the-pin`, which names each tool relying on it, the gate `clean`
%% of `design@gates@the-clean-gate` among them. The git floor of the
%% first ask carries to a target project the floor of the commands the installed text runs there:
%% the fold and the rebase, `history squash-scattered` and `history move-commits`, need git 2.40,
%% per `design@git@merge-replay-needs-git-2-40`, where the checker's other commands need 2.38.
Each of these is either a condition knowledge-architect sets on the projects it serves, or a
property an installed instruction or a tool of knowledge-architect relies on with no other mode
shipped. knowledge-architect is built for a project that follows every one, and guarantees nothing
where one is not followed.

- The project is a git repository, which git finds from the project's directory. Its machines run
  `git` 2.40 or newer: that floor is a means of this ask, which a version of knowledge-architect
  may raise, its changelog saying so.
- Its agents run under the `claude` harness.
- It installs the workflow, and its tree passes `{{command}} check` at the version it pins. Every
  rule of the checker, such as the one that keeps the project's own skills out of the installer's
  prefix, `knowledge-architect-`, is a means of this ask, which a version of knowledge-architect may
  add or change.
- It carries the maintenance crate of `skill@knowledge-architect-setup@rust-project`, whose commands
  run as `cargo x <command>`, the hand mutation `cargo x mutate` among them.
- It has one gates command, whose exit code says whether every gate the project owes passes, as
  `skill@knowledge-architect-setup@setup-gates` says.
- A crate in its consumer interface, or partly in it, as its heads record it, and the crate that
  defines an item a crate of it re-exports, warns on `missing_docs`, `clippy::missing_errors_doc` and `clippy::missing_panics_doc`, as
  `skill@knowledge-architect-setup@rust-project` says, and the gates command runs clippy with
  warnings denied, which turns them into failures.
- Every crate forbids `unsafe` code, or denies it and warns on `undocumented_unsafe_blocks`, which
  the gates command's clippy gate denying warnings turns into a failure, as
  `skill@knowledge-architect-setup@rust-project` says.
- Its ignore files, or the clone's `.git/info/exclude`, ignore the target directory, `target/`, as
  the line `/target` that `cargo new` writes into `.gitignore` does: `{{command}} worktree take`
  deletes a slot's untracked files that no such rule covers, a rule of the per-user ignore file not
  counting, and refuses to run where that rule is missing, naming the rule to add; so does
  `{{command}} worktree feature`, since `git worktree remove` refuses a worktree holding an
  untracked build; `{{command}} history move-commits` and `squash-scattered` refuse a working
  tree holding one; and the gates library's gate `clean`, behind `--merge-ready`, fails on the
  logs its run writes under `target/` where no such rule covers it, and names the rule to add.
- Its main checkout, the first worktree `git worktree list` prints, holds the main branch with no
  uncommitted change, and moves by fast-forward alone: `{{command}} worktree feature` starts a
  session's branch from its HEAD, and the exit of `primer@feature-worktrees` lands each branch
  there. The setup's own work at adoption runs in the main checkout, since no feature worktree can
  be made before the pinned command and a first commit exist: on a branch checked out there where
  the project lands its work through branches, the main checkout returning to the main branch once
  that branch has landed. The sessions after it follow `primer@feature-worktrees`.
- Sessions start at the main checkout's root so the feature worktree stays inside the
  session's working directory, as `primer@feature-worktrees` requires.
- The root `.gitignore` holds the line `/.knowledge-architect/worktrees/`. Feature worktrees,
  review slots and scratch directories share that directory in the main checkout. Without
  the rule, the commands refuse to create them.
- Its root design home holds a head recording its consumer interface, the one its goals give by
  naming its intended consumers, argued from them, as
  `skill@knowledge-architect-decision-recording@consumer-interface-record` says: the code-claims
  reviewer reads the consumer interface as its heads record it, and the development skill's status
  line cites that head, so without it neither has a record to read.

**Before the setup finishes, verify by reading each ask the check does not judge**: the version of
`git`, the harness, the maintenance crate with its `cargo x mutate`, the gates command with its
clippy gate denying warnings, the lints, the rule that ignores `target/`, and the head stating the
consumer interface; the main checkout's ask is verified once the setup's commit is on the main
branch, as `skill@knowledge-architect-setup@finish-setup` says. The check judges the rest. That head is argued from the goals, so it waits for
goals that name the intended consumers; a run
without the owner writes no goal, so it writes no such head either, and reports this ask as one the
project does not follow yet, and the documentation lints' ask with it, since it reads the crates that
head lists and the crates that define what they re-export. An ask the project does not follow yet is a change of its build or of
its files, shown to the owner first.

## Pin the checker, and decide how it runs {{slug:pin-the-checker}}

A project runs the checker at the version it chose, and moves to another version by an explicit
edit. The installed skills move with it, since one version of the checker ships one version of
them.

- **A Rust project** runs the checker from its maintenance crate, which depends on
  `knowledge-architect = "=<version>"` and serves the checker's commands through the cargo alias
  `cargo klarch`, as `skill@knowledge-architect-setup@rust-project` below shows. The `=` pins exactly; without it,
  `"<version>"` accepts every later version below the next breaking one. `Cargo.lock` records the
  exact version, and `--locked` turns any change to it into a failure. A dependency alone builds
  no executable for the project: `cargo run -p` runs only the project's own packages, which is why
  the crate serves the checker's commands itself. **Every Rust project has the maintenance crate**,
  as `skill@knowledge-architect-setup@asks-of-a-project` says. A Rust project that is one package with no workspace gains
  one, through a `[workspace]` table in its `Cargo.toml` whose `members` names the maintenance
  crate. A Rust project that runs the checker from a local install adds the crate, and drops the
  install once `cargo klarch` runs.
- **A project with an extension** runs its own binary, which registers the extension, through a
  cargo alias. It does not install that binary under the plain name `klarch`: with two binaries of
  that name on the path, the first one found runs.

%% A second value that is not a version, `"self"`, serves only a project that builds the checker
%% from its own tree, the workflow's own source.
**The manifest declares the pin**, in `[project] checker-version = "<version>"`, the version of the
checker the project runs, exactly. Every command but `init`, which writes the pin, refuses to run
when the binary is another version,
names the two versions and says which side is older, so an install or a build left behind is
caught at its first run. A value that is not a version serves a project's own tests: `"fixture"`
in a mock project that lies inside the directory of a library the binary links, such as the
project's extension crate. It is accepted only where the binary's build confirms it; anywhere else
it is refused. **A test that copies a mock project out
of its library's directory**, for instance into a temporary directory where it runs `git init`,
writes the version of the checker it links into the copy's manifest: the library's constant
`CHECKER_VERSION`. It never spells the version in the test, so the pin stays written in one place.
In an extension's crate, `CARGO_PKG_VERSION` is the extension's version, not the checker's.

## Declare the command {{slug:declare-the-command}}

The command the project runs is declared in the manifest, and the checker prints it in its
messages, in the header of every generated listing and in every installed file:

```toml
[project]
command = "<the command, for instance cargo klarch>"
```

When the key is absent, the command is `klarch`. After declaring it, run the install again, so the
installed files carry it.

## The Components and the locations {{slug:components-and-locations}}

A **Component** is a directory the manifest names under `[project] components`, by its path; its
name is the basename of that path, and the project's root is a Component named by
`[project] name`. Propose the Components to the owner, mapping the project's existing crates to
Components by `skill@knowledge-architect-component-creation`, which holds the criteria, the shapes
and the naming.
`{{command}} new-component <dir>` adds one: its line in `[project] components`, its documents and
its register homes.

A **location** is a directory that carries only the registers it declares, for content that belongs
to no Component, such as the agent configuration:

```toml
[locations.agent-config]
path = ".claude"
registers = ["issue"]
```

**A kind of record the built-in registers do not hold is a register the project declares**, under
`[registers.<name>]`, its name the kind its references spell. `scope = "component"` makes every
Component carry it, and `scope = "opt-in"` only the Components its `components = [...]` names and
the locations that name it. Its home sits under its carrier, under `docs/` for a Component, named
by `dir`, which defaults to the register's name; an `opt-in` register declared with `dir = "."`
has its home at the location's own directory, and that location carries it alone. How each shape
keeps its entries, and how they are cited, is `primer@checker-model`. Pick the shape from how the
project's existing records are cut, and declare it with its own keys:

- **`shape = "heading"`**, one record per slugged heading, with `level`, the heading level:

  ```toml
  [registers.note]
  scope = "opt-in"
  shape = "heading"
  level = 3
  ```

- **`shape = "file"`**, one record per file, with `sections`, the level-two headings every record
  carries, and `metadata.<key>.values`, its frontmatter keys and their values:

  ```toml
  [registers.card]
  scope = "opt-in"
  shape = "file"
  sections = ["Summary", "Details"]
  ```

- **`shape = "directory"`**, one directory per subject, with `carries`, the one `opt-in` heading or
  file register each subject carries:

  ```toml
  [registers.subject]
  scope = "opt-in"
  shape = "directory"
  carries = ["note"]
  components = ["<component>"]   # the subjects sit in <component>/docs/subject/
  ```

  A location carrying it with `dir = "."` puts the subjects directly under the location's path
  instead, and the subject as a whole is then cited under the location's name.

What the walk must not read is declared under `[walk]`, each row with its reason in a comment
beside it: `skip-dirs` and `skip-files` for paths, `exclude` for another project kept inside this
one. A row names a path git tracks, spelled as git lists it: a path the ignore rules cover is
already outside the walk, and a row naming it is a finding. `[agents] harness` is absent for the
default, the `claude` harness.

## The documents each Component carries {{slug:component-documents}}

Every Component carries the documents below, except the goals home and the principles home, which
the root alone carries.
`{{command}} check` names each one missing:

| document | holds |
| --- | --- |
| `README.md` | how a user uses the Component |
| `CLAUDE.md` | the contracts and traps a developer needs, true of the code as it stands |
| `register@goal`, one file, or a directory with a `README.md` | what the project is for, at the root alone: the checker refuses a goals home in any other Component |
| `register@principle`, one file, or a directory with a `README.md` | the rules every future design decision on their subject must follow, at the root alone: the checker refuses a principles home in any other Component; it may hold no entry yet |
| `register@*@design`, one file, or a directory with a `README.md` | how it is built and why; it may hold no entry yet |
| `register@*@rejected`, one file, or a directory with a `README.md` | the designs not kept, and why, each cited by a design head or a principle; it may hold no entry yet |
| `register@*@tripwire`, one file, or a directory with a `README.md` | evidence that would flip a decision; it may hold no entry yet |
| `register@*@issue` | one file per outstanding item, a hand-written `README.md` and an `index.md` that `{{command}} index` generates |

**The root Component also carries the plans directory**, docs/plans/, whose path the checker fixes:

| document | holds |
| --- | --- |
| `path@plans@README.md` | what the plans directory holds |
| `register@plans@spec`, with a `README.md` and an `index.md` | one file per spec; none until work is planned |
| `register@plans@milestone`, with a `README.md` and an `index.md` | one directory per milestone; none until work is planned |

`{{command}} index` writes each `index.md`. A roadmap, docs/roadmap.md at the root, is optional:
it is written when the owner wants known work ordered, under `skill@knowledge-architect-planning`.

Each document opens with a short introduction saying what it holds and what it does not. An empty
register home says it holds no entry yet. **The project states its goals in the root's goals
home**: run `skill@knowledge-architect-goal-setting` with the owner. Each Component's purpose is
the statement of the design head that argues its existence, in the root's design home, and no
goal is written for it, per step 3 of
`skill@knowledge-architect-component-creation@creation-procedure`.

## The root CLAUDE.md {{slug:root-claude-md}}

The project's root `CLAUDE.md` holds, besides what the project already keeps there:

%% The import line is filled by a delivery substitution of the build, since the checker reads its
%% span as a malformed reference; the reason is the comment of its row in
%% `path@agent-skills@build.rs`. Why the first line, exactly: `design@check@import-on-first-line`
%% and `design@check@import-line-exact-bytes`.
- **the primer's import line**, as the file's first line, with no space before or after it:
  `{{primer-import}}`. The install never writes it, because the root
  `CLAUDE.md` belongs to the project; the check reports it until it is there;
- **the project's rows of the knowledge table**, under a heading of their own: each kind of
  statement the project keeps somewhere the primer's table does not name, such as its changelog, a
  register it declares, a directory with a convention of its own. The plans directory and the
  roadmap are the primer's rows, not the project's;
- **the project's skill prefix**: its name and a hyphen, which names everything of the project's
  own in the directories the install writes into. A name that begins with `knowledge-architect-`
  there is the installer's: the install deletes it. A project whose name gives that prefix takes
  another.

How the project's rows are written is
`skill@knowledge-architect-agent-configuration@project-knowledge-rows`; the prefix and a project
skill are `skill@knowledge-architect-agent-configuration@shaping-a-skill`.

**Every level-two heading of the root `CLAUDE.md`, and of each project skill and agent, ends with a
slug**: two hashes and the id in backticks, the id naming the section's subject. The check reports a
heading without one. A skill's directory and an agent's file are named in two or more lower-case
words joined by hyphens, and a frontmatter `name`, where one is set, equals that name. The slug is what a reference to the section
cites: `instructions@<slug>` for the root `CLAUDE.md`, `skill@<name>@<slug>` for a skill and
`agent@<name>@<slug>` for an agent.

## The shell of the `claude` harness {{slug:harness-shell}}

%% The decision: `design@agent-skills@harness-shell-fails-on-a-pipe`.
In a project that serves the `claude` harness, write into its checked-in harness settings, the
file `settings.json` of its `.claude` directory, the entry `"env": {"SHELLOPTS": "pipefail"}`, merged with what the file already holds. Every shell
the harness starts then runs with `pipefail`, so a command chained after a pipeline does not run
when any command of the pipeline failed, a check whose output was filtered included. Two statuses
then come from the option, not from a failure of the command they follow: a producer cut short by
`head` exits 141, and a `grep` that matches nothing fails its pipeline. The primer's rule against
chaining on a piped verdict stays, for every other shell and for `;`.

## The gates {{slug:setup-gates}}

The project has one command that runs every check it owes before a merge (formatting, the
document check, the commit messages, the linters, the tests), runs them all even when one fails,
and exits non-zero when any fails: `skill@knowledge-architect-development` runs it before each
commit. A verdict is then one exit code, and nothing is read from output filtered through a pipe.
Recommend its shape: in a Rust project, the shape is the maintenance crate of
`skill@knowledge-architect-setup@rust-project` below, run through the cargo alias `cargo x gates`, whose gates command hands the project's gate
list to the published library knowledge-architect-gates.

%% The two shapes were first two goals of the maintenance tool, ruled on the owner's word for this
%% repository's own tool. A Component states no goal, per
%% `design@agent-skills@goals-home-at-the-root-only`, so they are recommended as decisions a project
%% records as design heads. The second one's scope is mechanical work local to the project and not a
%% task the installed text asks of every project, since a goal with such an ambiguous reading should
%% not be recommended, and the shape recommended as a design head carries that reason.
A maintenance tool of that kind is a Component of its own, which serves the project rather than its
consumers. Propose two shapes for it to the owner. A project that adopts one records it as a design
head, argued like any decision, under `skill@knowledge-architect-decision-recording`:

- **The one command of the paragraph above gives the one verdict on a merge.** Its list holds the
  checks only a merge needs too, such as the rebase check, where the project requires a branch to
  contain the main branch before it merges, and the clean tree, and runs them only when asked. Run
  with them, its exit code is the one verdict, on the working tree and the branch's commits, on whether the gates let the branch merge:
  wherever that verdict is taken, it is taken from this command, never from another list of gates.
- **The local part of a mechanical task the project's own instructions require repeatedly is a
  command of the tool**, so it runs the same way each time. Such a task needs no judgement and
  takes several steps; is local to the project, one its own instructions require, or the procedure
  they fix for one the installed text requires; and comes at a recurring moment, such as each
  commit, each reword or each merge. A task the installed text requires of every project that
  adopts the workflow, with no procedure of the project's own, is the workflow's to automate, not
  the tool's. The part of a task's procedure that the workflow ships is not local once the
  project's pin holds it; until then the local command stays, as
  `skill@knowledge-architect-development@local-tool-improvement` says of a shipped tool.

## Finish {{slug:finish-setup}}

- `{{command}} check --fix` until it passes: once the first three phases of the check find nothing,
  it writes the installed files and the generated `index.md` files the check reports, then runs
  every check again.
- Verify by reading each ask the check does not judge, as
  `skill@knowledge-architect-setup@asks-of-a-project` says.
- Commit the manifest, the documents, the installed files, the root `CLAUDE.md` and, for the
  `claude` harness, the harness settings of `.claude` together,
  ordered on the branch as `primer@branch-commits` says, read whole.
- Once that commit is on the main branch, verify the main checkout's ask: `git status` there shows
  the main branch and no uncommitted change.

## Existing documentation {{slug:existing-documentation}}

A project that already has documentation keeps it until its move is planned:

1. **Inventory** every document that records decisions, goals, open work or conventions: design
   documents, decision records, notes, an issue tracker, a `CLAUDE.md` or another agent's
   configuration.
2. **Propose a destination for each**, by the primer's knowledge table: a goal, a design entry, a
   rejected design, an issue, a tripwire, a scoped `CLAUDE.md`, a skill, a comment at the code
   for a decision that earns no design entry, or nothing, for history that records no current
   decision. Say what is uncertain: which recorded decisions still hold, and
   which describe a design the code has left.
%% The `Q` label, here and for the findings below: `design@agent-skills@ruled-items-labelled`.
3. **A destination a row of the knowledge table fits is the session's**, reported with its row, per
   `primer@question-authority`. **The owner rules** on a document no row fits, as the table's last
   row asks, each by a label, `Q<n>`, given to it in the
   proposal. The issue below names each document by its path, not by the label.
4. **Open one `todo` issue for the move**, in the root Component, holding the inventory and the
   rulings. The move is then planned work: when the owner schedules it, it starts under
   `skill@knowledge-architect-design` as a requested change, with the issue as its grounding, and
   its full path hands it to `skill@knowledge-architect-planning`. Until then, the
   old documents and the new homes both exist, and the issue is what records that. The move's
   work ends by running the design-record axis of
   `skill@knowledge-architect-project-audit@design-record-axis` over its whole corpus, which then
   holds what the move wrote.

**A finding the check reports in an existing file is the owner's to rule**, since the setup does
not move or rewrite that file. Show the owner the finding and its repair, each finding under a
label, `Q<n>`, when there are several, such as a bare path
rewritten as a reference. The owner rules between that repair and a
`[walk] skip-files` row, with its reason beside it, that keeps the file out of the walk until its
move. A file at the path of a register home, such as `register@*@design`, and the root
`CLAUDE.md`, whose import of the primer the check reads, have no such row: the check refuses a walk
row over either, so their findings are repaired.

Setting up stops at a conformant structure, the goals, and that issue.

## Moving the pin {{slug:moving-the-pin}}

%% Step 2 lists the sections a Migration entry names, and step 5 holds them until the owner
%% schedules them, per `design@agent-skills@audit-triggers` and
%% `design@agent-skills@owed-audit-waits-for-the-owner-s-schedule`.
To move to another version:

1. Edit the pin: the three versions in the maintenance crate's `Cargo.toml`, the checker's, the
   gates library's and the mutation library's, which move together, and `[project]
   checker-version` in the manifest, which moves with them. Nothing compares the two libraries'
   versions, so they are edited in the same change.
%% Step 2 reads the changelogs as `design@knowledge-architect@changelog-the-pin-reads` decides.
2. Read the changelog of every version crossed. Any version but a patch may make a check
   stricter, a version may make one looser, and either changes what a test that pins findings
   sees; a major version may ask for a change to the project's layout. Each published crate ships
   its CHANGELOG.md. Fetch the new version first, with `cargo fetch` after editing the pin. Then
   run `{{command}} changelog knowledge-architect --from <old pin>` and read what it prints: the
   entries of every version above the old pin, from the changelog of every crate the project
   depends on from the checker's repository, the gates and mutation libraries among them, read in
   the sources cargo fetched, each version's Migration entries under one heading. The Migration
   entries name what a project must change in its own files when its pin crosses that version.
   List each Migration entry that names, by its title, an axis's section of
   `skill@knowledge-architect-project-audit`, such as "The tripwire axis", or the section
   "Reviewing the whole goal set" of `skill@knowledge-architect-goal-setting`, for step 5.
3. Run `{{command}} install-agent-skills`, then follow
   `skill@knowledge-architect-agent-configuration` for what an upgrade owes the project's own
   configuration.
%% The re-check is `design@agent-skills@workspace-opt-recheck`, the rule it applies `design@agent-skills@workspace-opt-level-measured`.
4. In a Rust project, first re-take the measurements that
   `skill@knowledge-architect-setup@rust-project` defines, with the workspace's own crates at
   opt-level 0 and at 1, and keep under `[profile.dev]` the level its rule gives: where the suite
   spends its time moves as the project's code and tests grow. Then run the project's
   gates command of `skill@knowledge-architect-setup@setup-gates`, and commit the pin, the installed files and the repairs together, ordered on
   the branch as `primer@branch-commits` says. A new version can change what a command prints,
   which only the tests see.
5. For each axis that step 2 listed, and for the review of the whole goal set, the pin move's branch
   opens one `todo` issue, in the root Component, which the commit of that audit or review closes,
   so the owed audit or review is held by a register until it runs. It runs when the owner schedules
   it, an axis under `skill@knowledge-architect-project-audit` and the review under
   `skill@knowledge-architect-goal-setting`, each in a branch of its own started from the main
   branch once the pin move has merged into it, so that the audit's range holds the audit's work
   alone: until then the project's record keeps working under the installed text, since the pin move
   makes every other change its Migration entries name. An axis whose whole corpus is empty when the
   pin moves, such as the tripwire axis in a project that holds no tripwire, is neither run nor
   opened as an issue: the pin move's commit message names it, with the listing that shows its
   corpus empty. The session that merges the pin move asks the owner, in the message that reports
   the merge, whether to run each owed audit or review next, naming its issue, and offers no
   default. Such a Migration entry changes the rules the project's existing record must meet, and
   the audit brings that record to them.

## In a Rust project {{slug:rust-project}}

%% The section is for Rust because every target project is a Rust project, per
%% `goal@serves-one-kind-of-project`, and Rust is the language whose comments the
%% checker reads. The maintenance crate is `design@agent-skills@xtask-pins-checker`, the profile of its
%% alias `x` `design@agent-skills@release-maintenance-build`, and its gates
%% command `design@agent-skills@gates-convention`: with them a project that runs the recommended
%% gates command gets the generic part of its gates, as `goal@generic-tools-and-procedures-are-shipped` asks of
%% a part taken in.
A Rust project gets its gates and its pinned checker from one maintenance crate, a package named
`xtask` in a directory of its own, `<xtask-dir>/`, such as `xtask/` at the root, a member of its
workspace that is never
published. The shapes below are illustrations, to adapt. `klarch init --rust` writes each of them
but the continuous integration workflow into a project with no `Cargo.toml`, with `xtask/` as the
directory and `cargo klarch` as the declared command; it refuses a project that has one, which
writes them by hand.

%% The dev profile's table is `design@agent-skills@shipped-dev-profile`.
**The workspace.** A project with no `Cargo.toml` gets a virtual workspace at its root, whose
members name the crate. Its dev profile builds the dependencies at opt-level 1: an edit rebuilds
no dependency, so the build after an edit stays as fast, and a run of the test suite spends less
time in dependency code; the cost is a longer clean build.

```toml
{{snippet:workspace-cargo.toml}}
```

%% The step is `design@agent-skills@workspace-opt-level-measured`, and its re-check `design@agent-skills@workspace-opt-recheck`.
Where the test suite spends its time in the project's own Rust code, also set `opt-level = 1` under
`[profile.dev]`, for the workspace's own crates, and keep it where one development iteration is
shorter with it than without. The iteration is an edit inside a function body, the build of the
tests and one run of the suite, each level in a target directory of its own and set by
`CARGO_PROFILE_DEV_OPT_LEVEL`: a cargo that a test starts inherits that variable, and does not see
a `--config` given to the outer cargo, so the suite would measure a mixed build. The workspace's
crates at 1 lengthen the build after each edit, and a continuous integration that rebuilds them on
every run pays that on each run. So if the project uses automatic CI runs, measure there too: a
run of its gates at each level, the level set by the same variable in the job's environment, and,
where its CI caches the build, each level with a cache of its own and a second run for a warm
sample. Where the iteration and the CI run
point to different levels, the choice is the owner's.

**The crate.** It depends on the checker, the gates library and the mutation library, all three
pinned exactly to the version the project uses, and on clap:

```toml
{{snippet:xtask-cargo.toml}}
```

**The aliases**, in `<workspace-root>/.cargo/config.toml`: `cargo x` runs the crate's own commands, and
`cargo klarch` runs the checker it pins, both in release mode. Declare `cargo klarch` as the project's
command (`skill@knowledge-architect-setup@declare-the-command`).

```toml
{{snippet:cargo-config.toml}}
```

%% The argument for the tie, and the observations of cargo it rests on, are this repository's own
%% adoption of it, `design@knowledge-architect@a-build-is-tied-to-its-checkout`.
**Tie every build to its checkout**, with the `[env]` entry above. Two checkouts of the project
that build into one target directory otherwise run each other's build: cargo keys a workspace
member's build by its path relative to the workspace root, judges it fresh by modification times,
and does not track `CARGO_MANIFEST_DIR`. It does track the value of a variable a crate reads, and
`relative = true` gives each checkout its own root as the value. So:

- every library root of the workspace reads it, `const _: Option<&str> = option_env!("<PROJECT>_CHECKOUT");`;
- a target of a package with no library, such as the crate's main and its integration tests,
  reads it itself;
- every build script prints `cargo:rerun-if-env-changed=<PROJECT>_CHECKOUT`, since its run is
  cached apart from the crate it builds, and a tied crate otherwise compiles over the output of a
  run made in the other checkout.

`force = true` is required: `cargo run` exports the entry to the program it starts, and a cargo
that program starts from inside another checkout, such as a copy of the tree, otherwise inherits
the outer checkout's value.
Cargo reads the entry from the directory it is started in, not from the manifest it builds, so
the tie holds for a cargo started inside the checkout it builds: one started elsewhere with
`--manifest-path` takes the other checkout's value, or none. `option_env!` rather than `env!` keeps
such a build compiling. The cost is
a rebuild at each switch between checkouts that share a target directory, and nothing in a single
checkout. The refusal in the main below stays, and detects a binary built before the tie.

**Its main**: a `gates` command over the recommended list of the gates library, a `klarch`
command carrying the checker's own commands, and a `mutate` command carrying the mutation library's
two modes, which apply one mutation, run a command against it and restore the file, as
`cargo x mutate`. The `mutate` command is asked, whatever shape the rest of the main takes:
`skill@knowledge-architect-development` and `agent@knowledge-architect-adversarial-reviewer` run
each mutation with `cargo x mutate run`. **Every binary that dispatches a command of the
checker calls `cli::refuse_another_version` before it dispatches any command but `init`**, which
it hands to `cli::init` before it locates a project, and `history` where
`cli::history_without_manifest` answers `true` for what `cli::locate_typed` found, which it hands
to `cli::history`: no manifest or one above the git work tree's top level, another repository's,
since no pin of the repository exists there to enforce, and a working directory in no work tree or
a `GIT_INDEX_FILE` set, which `cli::history` refuses with its reason, as the
`klarch` arm below does; without the call, that binary enforces no pin. Where the `cargo klarch` alias runs an extension's
binary instead, that binary calls it, and a maintenance crate that dispatches no command of the
checker, using the library only for `MANIFEST_NAME`, does not.

```rust
{{snippet:xtask-main.rs}}
```

%% The list is `design@gates@recommended-gate-list`; the clean tree is `design@gates@the-clean-gate`,
%% and `--merge-ready` with the `--locked` it implies is `design@gates@merge-checks-behind-one-flag`.
**The gates.** `rust_project` gives, in cost order: `rebased` and `clean`, the tree holding only
what HEAD holds, over the whole worktree, which fails while `GIT_INDEX_FILE` is set and on a file only
the per-user ignore file ignores, both behind `--merge-ready`, which also passes `--locked` and is run as
`cargo --locked x gates --merge-ready`, `fmt`,
`check`, `commits` over the branch's own commits, `clippy` with warnings denied, `doc`, the
documentation build with rustdoc's warnings denied, and `test`. Add
a gate the project owes by pushing a `Gate` to that list, with the distiller that shows its failure;
remove one only on the owner's word, and never `clippy` while a crate needs it for the documentation lints or `undocumented_unsafe_blocks`. Pass the main branch as git names it, such as `origin/main`.
The tool writes every gate's complete output under `target/gates/`, refuses to write its report
into a pipe outside GitHub Actions, and exits non-zero when any gate fails: read a run in the terminal, or redirect it to
a file under the ignored `target/` or outside the working tree, which the gate `clean` does not
count.

%% The three lints are `design@agent-skills@documentation-presence-is-linted`: that a public item
%% is documented is a lint's, and what its documentation says is the code-claims axis's. The crates
%% they are asked of are `design@agent-skills@documentation-lints-asked-where-the-review-relies`.
%% On another published crate they are recommended and not asked, per `principle@ask-by-reliance`: the
%% rival, a setup silent there, serves `goal@the-workflow-leads-to-better-code` less, since the lints
%% keep each public item documented at no reader's cost and the setup is where a project meets them.
%% The gate that fails on them is `design@agent-skills@documentation-lints-fail-through-the-clippy-gate`. A crate's
%% own lint keys beside `[lints] workspace = true` are refused by cargo, measured for this
%% repository's `design@knowledge-architect@doc-lints-table`.
**A crate in the project's consumer interface, or partly in it, as its heads record it, warns on
three lints**, which the clippy gate, denying warnings, turns into failures: `missing_docs` in the
`rust` table of the lints the crate takes, and `missing_errors_doc` and `missing_panics_doc` in its
`clippy` table, each at `"warn"`. The code-claims reviewer reads what the documentation of an item
of the consumer interface states, and relies on these lints for whether it exists. A crate that
defines an item a crate of the consumer interface re-exports warns on them too, whatever its status
line says: the item is in the consumer interface at the re-exporting path, and a lint reports an
undocumented item in the crate that defines it, never in a crate that re-exports it. On any other crate the project publishes, the same lints are
recommended, not asked: no reviewer reads its documentation for what it leaves out, so nothing
relies on them there. A crate that
takes the workspace's lints, with `[lints] workspace = true`, takes them from the workspace's
`[workspace.lints.rust]` and `[workspace.lints.clippy]`, since cargo refuses a crate's own lint keys
beside that line, and the lints then reach every crate that takes the table, those neither asked
nor recommended included; a crate that does not take that table, and takes the lints, declares
them in its own `[lints.rust]` and `[lints.clippy]`. They apply to every
target of the crate: a binary, an example or an integration test then needs its own crate-level
documentation too.

%% Per `design@agent-skills@no-security-axis`: `unsafe` code is the lint gate's to refuse, not a
%% reviewer's to judge.
**Every crate of the project forbids `unsafe` code**, with `unsafe_code = "forbid"` in the `rust`
table of the lints it takes, so the clippy gate refuses it. A crate that needs `unsafe` sets the
lint to `"deny"` instead, in lint tables of its own, since a crate that takes the workspace's
cannot change one of its lints, allows it at each site with a `// SAFETY:` comment stating why the
block is sound, and warns on `undocumented_unsafe_blocks` in its `[lints.clippy]` table, which
refuses a block with no such comment.

**A project with an extension** depends on the crate that holds its extension instead of the
checker alone, and its `klarch` command registers the extension, as that crate's documentation
shows. Its gates' `Checker` names the same package and prefix. The extension's tests add
`knowledge-architect-testing` to their dev-dependencies, at the same exact version. Before writing them, read the
section "Testing an extension" of that crate's documentation: it says which findings a mock plants, and what a test pins.

%% The workflow shown is one job on Linux, whatever systems this repository runs: which systems a
%% project serves, and how it releases, are the project's own. Its cost: a project that delivers on
%% Windows or macOS is told by no gate of this workflow that it fails there. This repository's
%% split, Linux blocking a merge and Windows and macOS not, rests on its own release gate,
%% `design@knowledge-architect@release-platform-check`, and `design@knowledge-architect@blocking-jobs`
%% says nothing of which systems another project's merge waits for. `--ci` is
%% argued by `design@gates@ci-flag-for-ci-only-requirements`, and costs a project whose tests read
%% no variable nothing.
**Continuous integration** runs the same command on every pull request, with a history deep
enough for the range and the rebase check:

```yaml
{{snippet:ci.yml}}
```

`cargo --locked x` keeps cargo from rewriting a drifted `Cargo.lock` before the tool starts, and
the tool's own `--locked` reaches every gate that resolves dependencies. The head commit is checked
out rather than a merge commit, so the range the commits gate judges is the branch's own. Whoever
merges checks that the job passed on the pull request's current head. A project that opens draft
pull requests gets CI on each push to them. A hung job stops at its time limit rather than the
default of six hours.

**A crate the project publishes** keeps its `README.md` for the project's own readers, with the
references the checker resolves, and gets a separate, short `CRATES-IO.md` as its crates.io page,
named by `readme = "CRATES-IO.md"` in its `Cargo.toml`; cargo packages that file even when
`include` does not name it. Propose this to the owner. The page says what the crate is and how to
install or use it, and links, as absolute URLs, to the README in the repository and to docs.rs. It
restates no contract, so the two texts cannot drift, and it holds no backticked reference, which
crates.io renders as dead code. Propose with it the declaration that has the check refuse one: a
glob matching each page under `all` in the manifest's `[walk.citation-free]`, such as
`all = ["crates/*/CRATES-IO.md"]`, under which every reference in the page is a finding, whether
or not it resolves.
