# Creating a project and adding a component

`klarch init` creates a project, or adds our workflow to an existing one. `klarch new-component`
adds a component to a project. `klarch setup --handbook` moves an older project to the handbook. These
subjects explain what the commands take on, and what they leave to the people and agents of the project.

## What is `klarch init` for? `subject:init-command`

Agents learn our methods from files in the project. Before those files exist, nothing tells an
agent to create them. The owner asked for the command in October 2026, and said that "the main use for me was
to create the project with the installed skills myself **before** starting an agentic session, which otherwise
would not have access to the skills the standard way". They run it from a `klarch` installed for
their own user. That an agent creates another project "would rarely happen".

The handbook has replaced the skills, and the need is the same. An agent that starts in the new project
reads AGENTS.md at once. We know of one project started this way, Ventus, in November 2026.

### It writes everything the first check asks for

That is a pinned manifest, AGENTS.md with the handbook, a first README, goals and maps, the ignore rules, and the files of
`design@cli@rust-scaffold`. It ends with the generation and checks of `check --fix`, which itself creates no
README, per `design@check@safe-fix-definition`. By hand, setting up one project took 28 files the day before
the owner asked for the command.

### The checker and `init` read the same list

The required documents come from the declarations that the checker uses. With a list of its
own, `init` could create a project that fails its first check as soon as a requirement changes. The
first text of each document has to stay true once the document fills up. "No entry yet" did not.

### Someone still has to say what the project is for

`init` cannot know who uses the project or what they need. It ends by printing what to do next.
The commit comes before the gates, because one of them needs it.

A check that these files hold some text would say little about whether it describes the project well. The methods ask
about it at adoption, and again when the goals change.

- `relies-on` `design@check@safe-fix-definition`
- `relies-on` `design@methodology@root-introduction`
- `relies-on` `principle@one-computation-per-answer`

## Which habits does `init` take from `cargo init`? `subject:init-follows-cargo-init`

Our users already type `cargo init`. The owner wrote that it is "important to match usage
habits of cargo init", and "It is probably best to mimic cargo init as much as possible." In December they gave this
as an example of a reason "likely worth recording". When something about `init` is open, look at what Cargo does
first. `grounding@knowledge-architect@cargo-init-behaviour` has what we tried.

- The name `init`. The first idea was `bootstrap`.
- An optional PATH, created if missing. The project is named after its last part, unless `--name` says otherwise.
- No question before writing. See `design@cli@init-asks-no-confirmation`.
- A repository where there is none, and `--vcs` to decide.
- Missing lines appended to an existing .gitignore, below a comment that says who added them.

### When it creates a repository

The checker reads the project through Git, so a project needs a repository.

| PATH | Without `--vcs` | `--vcs git` | `--vcs none` |
| --- | --- | --- | --- |
| Inside a repository | Uses that one | Creates one in PATH, unless PATH has one | Uses that one |
| Outside, new or empty | Creates one | Creates one | Creates none |
| Outside, with files in it | Refuses | Creates one | Creates none |

A new repository starts on `main`, whatever Git is configured to do, because the gates compare with that branch.
We leave the first commit to someone who has looked at the files.

A project may sit in a subdirectory of a repository. With no repository at all, docs/principles.md and
docs/assumptions.md are not written and no check runs. `init` prints how to finish.

### Where it departs from Cargo

- **It refuses a directory that holds files and lies outside a repository.** The owner feared that "Running it accidentaly
  in a non git place would require manual cleanup, which can be quite a bit messy". Cargo goes ahead there. Its new files and
  the old ones are then all untracked, so `git clean` would delete both. We know of no such accident.
  The owner's first idea was wider: "Maybe it can just error out if ran from a place that is not a git repo root." That
  would also refuse a project in a subdirectory of a repository, which works, and a new directory, where nothing
  can be lost.
- **`--vcs` knows Git alone**, since the checker reads nothing else.
- **It refuses a Cargo.toml above PATH.** See `design@cli@rust-scaffold`.

For `init link/../x`, where `link` is a symbolic link, there is nothing to follow, since Cargo fails there. We create `x`
beside the link.

- `relies-on` `grounding@knowledge-architect@cargo-init-behaviour`

## What stops `init`, and what does a stopped run leave? `subject:init-asks-no-confirmation`

The owner first thought of a confirmation before so many files are written. An agent's shell has no
terminal. A question would block it, or every agent would learn to pass the option that skips it. Cargo asks
nothing either. So a mistake has to be caught before the first write.

### Everything that can be judged beforehand is

A refusal exits 2 and leaves the directory as it was. The reasons fall into six groups.

| `init` refuses | Because |
| --- | --- |
| A PATH that has a manifest already, or cannot hold a project | It would overwrite one, or fail half way |
| An AGENTS.md with a line that starts with `%%`, or with other syntax of our handbook sources | Its text becomes such a source, and the generator would take that line for an instruction |
| A name or a component that the manifest cannot hold | The first check would refuse it |
| A place for our files that is taken, or reached through a link or another repository | We would replace or write something that is not ours. See `design@cli@adoption-keeps-what-the-project-wrote`. |
| A file that Git ignores | See below |
| A Git that cannot answer, or a caller's `GIT_INDEX_FILE` | The files would be judged, or staged, in the wrong place |

Reviewers found most of these by constructing the case. We know of nobody who met them, apart from the
ignored directory. Keep that in mind before adding another.

### Git must not ignore what we write

The check reads Git's listing, and so does a commit. With an ignore rule for the manifest, `init` once
reported success for a project that no clone would contain. Both commands now ask Git about each file, Cargo.lock
included. They leave out the ignore file a person keeps for all their projects, as all our tools do, per
`design@git@per-user-ignore-file-left-out`. A rule there can still keep a file out of the first commit without a word.

Our own agents often met this refusal, because they tried things in a scratch directory that Git
ignored. A scratch directory of the pool is now a repository of its own, so other ignored places remain. Eleven of their sessions show it in three days of December 2026, though some may have provoked it on purpose. The message then advised
to remove the rule or go elsewhere, and neither was what they needed. We believe it led to two accidents, where the
next commands staged files in the principal checkout instead. Nothing was lost. The message now names `--vcs git`,
which gives the trial a repository of its own.

If `init` creates the repository, it can ask only afterwards. It then stops with a repository and no
files, and can be run again.

### A run that breaks off is no project

The manifest makes a directory a project, so `init` writes it once the other new files stand. Until December 2026 it came
first. A run killed half way then left a directory that `init` refused, and that `check --fix` could be brought to pass with
the Cargo files missing.

After a failed write the message says to remove the files listed as `wrote` and start again. This has to be safe for someone who
follows it to the letter. A reviewer did that with an earlier version and lost an uncommitted AGENTS.md and
.gitignore, which stood in the same list.

- Before the manifest, `init` replaces nothing of the project's. A .gitignore only gains lines and is listed as `extended`.
- An existing AGENTS.md is replaced after it. If that write fails, its text is also in handbook-src/introduction.md, and the message
  names `check --fix` instead.
- A file cut short by a full disk is removed, and empty directories do not stop the next run.

On 24 December 2026 we made each write of such a run fail in turn, and followed the message. No text was lost. Once the project
exists, `check --fix` writes the generated files that are missing. We know of nobody who met a run that broke off.

A failure after the first write exits 1, since 2 promises an untouched tree. A closed output still exits 2, per
`design@cli@exit-code-ladder`. By then everything is written, the generated files included.

## What happens to files the project already has? `subject:adoption-keeps-what-the-project-wrote`

`init` keeps existing documents because it "can serve an existing project that I would want to migrate for
example", in the owner's words. No real project has used it that way yet. How each kind of file is
treated was worked out by agents.

| What is there | What `init` does |
| --- | --- |
| README, goals, design or grounding map | Keeps it |
| AGENTS.md | Moves its text to handbook-src/introduction.md, which opens the new page. See `design@methodology@root-introduction`. |
| .gitignore | Keeps every line and appends the rules it lacks |
| A file in the handbook, its sources or a directory of our agent definitions, or docs/principles.md and docs/assumptions.md | Refuses, since generation would replace or delete it |
| CLAUDE.md, or one in a directory above | Leaves it, and says that Claude Code will not read AGENTS.md |
| Anything else under .claude/ or .codex/ | Leaves it |

A kept document still has to satisfy the check. The project then exists, and the check says what to repair.

### A name does not make a file ours

A project may have adapted something we installed, or added a file with a similar name. An early installer could delete
such a file without a word, as a reviewer showed. So a directory that we generate belongs to us as a whole, and what the project wrote elsewhere
stays. Our agent definitions have directories of their own for this reason.

What version 0.12 installed under .claude/ is left where it is, and the changelog explains the cleanup by hand. An option
that recognised the old files and moved them lasted six days. Every later version would have carried it for one upgrade.
This follows an instruction of the owner of 23 December 2026, which reaches further than these files.

> Everything that is related to a potential conflict with what we shipped in v0.12 should not be handled by code or instructions in shipped methods and roles, instead it should be reached in changelogs.

They have since allowed one exception. Migration tools are "provided exceptionally for large migrations, not routinely", and "the routine is changelog
stating how to migrate". `klarch migration` is such a tool.

### A CLAUDE.md gets a note and no refusal

Claude Code reads AGENTS.md only where no CLAUDE.md counts, per `grounding@harnesses@agents-file-hidden`. The project
would look complete, and its sessions would start without the methods. Nothing else would show it, since the check
passes. We leave the removal to the person, since the file holds their text and one above the project may serve others. The project may also
import AGENTS.md on purpose, and then there is no note. The owner wants setup to "teach about potential conflicts that
could plausibly happen with different things than v.0.13, such as a Claude.md existing, which should be removed and moved to
agents.md". So the note names removal first, and the import as the other way.

### `setup --handbook` shows its changes first

It takes an existing manifest through the same steps, and also refuses if Git tracks a private path.
It prints what it would change and writes with `--apply`. Each file is read again before it
is replaced. An apply that breaks off can leave some of the files, so look at `git status` before you repeat it.

Both commands replace a file by renaming a new one over it, so another hard link to it keeps the old text.

### A power cut must not lose the project's text

The disk may take a rename before the bytes of the new file. After a power cut, such a file can be empty. So a new file is flushed before it
replaces one of the project. The sources of the handbook are flushed too, although they are new. They receive the text of the
old AGENTS.md, and the new AGENTS.md then replaces it. If they were lost, only Git would have that text, and only if it was committed.

The other new files are not flushed. A power cut can leave them empty, and nothing the project wrote is lost with them.
We used to flush every file of the handbook, about fifty for one `init`, and found no recorded reason for it. We reasoned about the
power cut and never tried one.

- `relies-on` `design@methodology@root-introduction`
- `relies-on` `grounding@harnesses@agents-file-hidden`

## What does a new Rust project start with? `subject:rust-scaffold`

A workspace with the maintenance crate `xtask`, the aliases `cargo x` and `cargo klarch`, and a list of gates. The
crate pins our tools to one exact version. So a fresh clone builds the right one, and
everyone runs the same checks.

### Rust is the default, and `--docs-only` leaves it out

Ventus was started without the option that wrote these files. Its first session needed them, created another project
to one side and copied them over. Three weeks later the owner proposed to make Rust the default, since our goals are about
"serving project that are primarily Rust". Leaving Rust out takes the explicit `--docs-only`. Otherwise someone could take a project
without gates for a complete one.

So `init` in a Python project writes a Cargo workspace unless told otherwise. The owner has said that a project without
Rust is no longer something "we officially support and cater to", and is free to use the tools "at its own risk". Setup
gives no route for it.

### Only the checker is tied to its checkout

Two checkouts that share a target directory can run each other's programs, as
`grounding@knowledge-architect@shared-target-directory` shows. That misled us with the checker. We know of no one it happened to with a
program of their own, so `init` ties `xtask` alone and .cargo/config.toml says how to tie the rest. Until 17 December 2026
our setup text asked every project to do that for each library.

### It refuses to join an existing workspace

With a Cargo.toml in PATH or above, `init` stops and names `--docs-only`. Adding a member to a
workspace that someone else wrote needs a design of its own. An older .cargo/config stops it too, because Cargo would
read that file and not our aliases, per `grounding@knowledge-architect@cargo-config-names`. Below another workspace Cargo could also find two
roots. The handbook page references/setup/tools.md has the steps by hand, and
`issue@cli@init-rust-into-an-existing-cargo-workspace` waits for a first request.

### The gates compare with local `main`

A new project often has no remote. Ventus could not pass its first gates because they compared with `origin/main`, and
another project had already set `main` by hand. Sessions that share a checkout also merge into local `main` first. A
project that integrates on a host changes `base` in its manifest.

In an existing repository `init` takes the default branch that a clone knows from `origin`, or else `main` or `master`, here or on `origin`, or else the current branch, and says so if it is not `main`.
A clone of a feature branch may record no default. Its own branch would then be the base, and the gates that compare with `main` would always pass. With `main`
everywhere the first gates failed in a repository on `master`. The manifest declares the branch as `base`, which the
gates, the history commands and the handbook all follow.

### The build output is ignored in every project

`klarch worktree` refuses a project that does not ignore `target/`, per
`design@worktree-pool@build-output-is-ignored`. A project created with `--docs-only` was told to use that command and could
not. `init` now writes the rule for all, even where nothing is built. Asking for it only in Cargo projects
would give the pool two behaviours, and a project can add Rust later. A component under `target/` is refused,
since the check could not see it.

### No CI is set up

The owner declined in October 2026 to have `init` write a CI workflow. A workflow assumes a host. In December they gave "setting up CI from the start is
bothersome" as a reason for merging locally by default, which fits here as well. They do want CI explained in a reference, parked for now, in `issue@methodology@explain-ci-setup-and-tradeoffs`.
`path@cli@src/create/scaffold/ci.yml` is a tested example for it. No command writes it, and no
page we ship points to it yet.

### A test creates one and builds it

The files are templates beside the code that writes them. The gates here do not look inside them. A line that
`cargo fmt` would change reached us that way, and every new project would have failed its first gate. `path@testing@tests/scaffold.rs`
formats, builds and checks a new project. It does not run all the gates, to stay below the time limit in
`design@testing@new-project-built-by-a-test`. We ran them by hand on 24 December 2026. An existing workspace that had received these files passed all of them after its commit, and
so did a new project in a repository on `master`.

- `relies-on` `design@worktree-pool@build-output-is-ignored`

## What does `new-component` decide, and what is left to people? `subject:component-command`

It adds a line to the manifest and writes the documents that the check requires of a component. That is "just basic
structure", in the owner's words. What a component is for and what belongs in it are another matter, see
`design@methodology@component-cut-grounds`. Five components of this repository were created with it.

The documents come from the same declarations as for `init`, and the same check follows. The new line also changes the
project map in AGENTS.md.

### The rest of the manifest stays as it was

People write the manifest and put their reasons beside its rows. The crate that reads it drops comments when it writes. The one
that keeps them changes line endings. So only the text of the list is replaced, and the result is read again before it is
saved. See `grounding@knowledge-architect@editing-toml`. A list written as separate `[[project.components]]` tables is refused.

### Where it refuses

- **The first three phases of the check have findings.** The new documents would be judged on an incomplete reading,
  per `design@check@a-writer-refuses-over-an-incomplete-model`. Nobody has weighed whether this command needs it, and nobody
  has complained.
- **The directory is ours or private.** Generation would delete a component inside the handbook or our agent definitions.
  Names are compared without case, because some disks do.
- **Git ignores the directory.**
- **The name is taken.** A component is named after the last part of its path, so `io` and `other/io` cannot both be
  components.

A component directly in .claude/agents/ is accepted. Claude Code looks there for agents and knows one by a `name` field at
the top of a file, per `grounding@harnesses@native-agent-definitions`. A README has none, and we have not tried it.

### `init` has no options for the rest of the manifest

It takes components, since a project may know them at the start. For anything else, edit the manifest. An
option for the project's command, which the handbook shows in its instructions, went in December 2026. In two months we found
about five uses, all in trials. Setting `command` in the manifest and running `generate` does the same.

A program with its own extensions offers `init` too, and nothing adds the extension's tables. The first check then
fails and names them. The owner said that a project with an extension would not need to run it anyway. Thaum's program is such a case.

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `grounding@knowledge-architect@editing-toml`
