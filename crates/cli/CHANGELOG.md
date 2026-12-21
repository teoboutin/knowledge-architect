# Changelog of knowledge-architect

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: Give searches the review journal helper with
  `operation start --journal` or `journal: true` on MCP operation_start.
  Previews describe worker resources and bind the journal choice.

- Migration, major: Replace custom `shape = "directory"` declarations
  and their `carries` lists by hand. For a collection of explanations,
  declare one `shape = "subject"` register and turn the entry directories
  into areas. List children in each README.md and give each level-two
  subject a unique identifier and an internal heading. Update citations
  to use the collection's anchor. Where names need separate namespaces,
  declare locations and attach the relevant opt-in register to each.
  Check references after moving the files and review their meaning.
  Built-in plans keep their own anchors.
  In the version bump message, describe retired entries in prose and
  cite the new entries. The checker cannot resolve citations against
  a parent tree that uses the retired shape.

- New features, minor: Add a discovery table to a custom register declaration
  to include its question and lookup in the generated AGENTS.md.

- Migration, major: Grounding is now built in. Rename conflicting custom
  registers or citation kinds (`grounding` and `grounding-area`). For
  existing docs/grounding/ directories, add a README.md with a title
  and a bullet naming each immediate area in reading order. Give area
  files level-two subjects with trailing identifiers such as
  `subject:missing-samples` and an internal heading each. Move raw
  material under material/. See the recording method for an example.
  Absent directories count as empty. Setup creates the map.
  Reserve bullets starting with `relies-on` for declared premises.
  Use them in grounding subjects, outside custom registers and maps.

- Migration, minor: Move heading definitions out of raw HTML and metadata
  blocks. Review affected records for missing entries and references
  that now resolve differently. A line must open a Markdown section
  to define a heading entry. At the start of a file, paired dash or
  plus delimiters can open metadata. Within the body, a dash underline
  can now expose an unsupported heading. Insert a blank line before a
  thematic break or use a hash-prefixed heading.

- Migration, major: Remove `--rust` from `klarch init` commands. Rust is
  now the default. Add `--docs-only` to keep creating just the handbook
  and records, including inside existing Cargo projects. New repositories
  start on `main` without a commit. Newly generated gates use local
  `main` as their base. Existing maintenance crates stay unchanged.

- Migration, major: Give each component a one-line purpose. In
  `[project] components` replace each path string with an inline table
  such as `{ path = "io", description = "Read and write measurements" }`.
  Add a description to each location too. Keep register attachment lists
  unchanged. Run `klarch generate` and inspect the map in AGENTS.md.
  Give an explicit project path with `init --component DIR DESCRIPTION`.
  The Rust field `InitArgs.path` now takes an option.
  Use `new-component DIR --description TEXT`. Rust callers supply
  alternating strings in `InitArgs.components` and the new
  `NewComponentArgs.description` field.

- Migration, major: replace `klarch index` with `klarch generate` including
  for `--staged`. Update scripts and Rust callers of `Command::Index`
  to use `Command::Generate` and `GenerateArgs`. Retire register indexes
  with `klarch migration registers --apply` before editing the entries.
  Update links to those listings. File, directory and plan registers need
  no introduction or placeholder directory while empty. Individual plans
  and directory entries still require their README.

- Migration, major: Repair invalid or ambiguous design subject identifiers
  before dispatch. Preview the selected subjects and their shared introductions
  with `klarch partition design --bodies`.
- Migration, major: Handle `MigrationAction::Design`. Preview with
  `klarch migration design` on committed records, then repeat with
  `--apply`. Review incoming links and stage the moved files together.
  Each design register now requires a directory, typed area map, named
  groups where present and at least one internal heading per subject.
  Start exactly one bullet per area with its typed citation. Repair
  invalid file stems and directory segments by hand using lowercase
  hyphen-separated words and update incoming links. Check links to
  headings when adding group identifiers because rendered anchors may
  change. Preserve fragment destinations manually. Keep a single opening
  title per area and place tags last on headings inside subjects.
  Set `[project] legacy-records = true` to write the headings over time.
  Use `klarch migration` to find outstanding work. Remove the flag and
  run `klarch check` to verify completion.
- New features, minor: Declare a custom `subject` register for nested areas with checked citations, shared introductions and supporting files.
- New features, minor: Use `klarch show register@<component>@design` for the
  outline. Open an area with `design-area@<component>@<relative-name>` or a
  group with `design-group@<component>@<slug>`. Design lookups include
  enclosing area and group introductions and the map location.
- New features, minor: preview retirement of generated register indexes with
  `klarch migration registers`. Repeat with `--apply` to remove clean
  committed listings. Inspect any files with local changes.
  The command leaves the Git index untouched and exits with status 1 when
  files need attention.

- Migration, major: migrate plans in the first upgrade commit even with
  `legacy-records = true`. The old layout and item kinds have retired.
  1. Inventory continuing plans and references to them, including audit inputs.
  2. Create docs/plans/<id>/ for each. Move the old directory intact into
     material/previous/ there. Remove obsolete specs and milestones homes.
  3. Give each plan a README.md with a level-one title, purpose, progress,
     remaining work and links to the old evidence. Keep current instructions
     in authored Markdown outside material/. Assign unique slugs to headings
     that other plan documents need to cite.
  4. Update callers to `plan@plans@<id>` or, from plans, `item@<plan>@<slug>`.
     Check extension inputs
     for old paths.

- Migration, major: introduce each issue in prose immediately after its title.
  Move the old Summary text there and keep useful further sections. Keep
  any Supplement last. With `legacy-records = true` both formats work.
  The defaults are `defect`, `observation`, `question`, `opportunity` and `task`.
  Reconsider old `todo`, `deferred` and `design` entries individually. Reserve
  `task` for intended work and retain timing constraints in prose. Explicit
  kind lists continue to replace the defaults.
- Migration, major: in the first upgrade commit, set `legacy-records = true`
  under `[project]` if old records remain. Earlier binaries reject this key.
  Move useful rejected alternatives and tripwire conditions into the
  decisions they inform. Update callers and location declarations as homes
  disappear. Replace historical instruction pointers, which the flag accepts
  without resolving. Run `klarch migration` during the transition to locate
  remaining uses by register, issue and instruction target. Use `--staged`
  to inspect the index alone. Resolve reported gaps before relying on the
  list. Remove the flag and run `check` to verify the transition.
  In the first commit also change principle scope labels to `**Applies to:**`
  and create the root assumptions home as described below.
- Migration, major: move each goal heading from level two to level three
  in every project, including test fixtures. Keep the slug. Move any
  headings within each goal one level deeper. Level two is available for
  optional groups. Check the complete set of goals after migration.

- Migration, major: before upgrading, coordinate all users of the clone.
  Move any valuable slot contents to a feature branch or save them outside
  the pool. Releasing a slot makes all experiments disposable, including
  detached commits, staged files, ignored files and mutation recovery data.
  This applies immediately to existing free slots. The next take keeps only
  the assigned build cache. Pruning can discard that too.
- Migration, major: managed Claude and Codex workers can run commands and
  edit their assigned checkouts. Provide the isolation you need before
  dispatch. End ongoing commands before releasing a retained slot.
  Inspect unfinished work from the previous launch contract before
  starting a fresh search or review. If you used a development snapshot
  with Work, use that binary to inspect its data.
- Migration, major: preview `setup --handbook --migrate` in place of
  `install-agent-skills`. Review the ownership transfer, then add `--apply`.
  Commit AGENTS.md, .knowledge-architect/handbook-src/ and the generated
  .knowledge-architect/handbook/ directory. Edit the sources and run
  `generate` to regenerate. The generator retires unlisted handbook files.
  Replace checked citations to native agent instructions. Keep local
  information and operation state ignored. Verify startup in each harness.
- Migration, major: retire `worklist`, its arguments and `search-whole-for`.
  Remove that key from register declarations. Document any conditions for
  investigating a whole register in the project's investigation method.
  Use `partition REGISTER` to inspect a selection without dispatching workers.
- New features, minor: use `show` on a register reference to list its entries or on a wildcard register reference for counts by component.
- New features, minor: use `klarch mutate run` and `klarch mutate restore`
  without a documentation manifest. Paths and commands start at the Git worktree root.
- New features, minor: on Linux, preview and launch independent investigations
  with `operation` or the matching MCP tools. Paid dispatch needs a running
  systemd user manager. Inspect, continue or cancel by operation ID.
- New features, minor: use `cli::Embedding::dispatch` in a project binary
  to share project discovery, startup checks and command handling with
  klarch. Supply the executable's argument prefix, such as `&["klarch"]`
  for the generated maintenance binary.
- New features, minor: a direct premise may be cited solely in the final
  `**Relies on:**` list. Keep any explanation a reader needs in the argument.
- New features, minor: inspect local evidence with `journal list`,
  `journal show`, `journal search` and `journal transcript`. Leave a
  tentative lead with `journal note`. Prepare a selected historical
  excerpt with `journal export` and review it before committing.
- New features, minor: query local Claude Code and Codex transcripts together with provider-qualified session ids.
- Migration, major: add /.knowledge-architect/worktrees/ to the root `.gitignore` of
  every project, including test fixtures and projects with no agent harness. Keep the
  directory ignored after all rules apply. For a nested project add the line at the
  repository root too. New slots, scratch directories and feature worktrees live under
  that directory in the principal checkout. Use the paths printed by `klarch worktree`
  in scripts that assumed a path under Git's common directory.
- Migration, major: the base of the history commands moves from `[history] base` to
  `[project] base`, and a manifest that declares `base` in `[history]` is refused: move the key to
  `[project]`, keeping its value. `[history]` holds no key. The library reads it as
  `Manifest::base` in place of `Manifest::history_base`.
- Migration, minor: under `[commits] refuse-branch-shas = true`, `commits` refuses a citation by
  SHA of any commit of the branch of the newest commit it judges, `merge-base(<base>, <tip>)..<tip>`,
  whatever range it judges, where it refused only the commits of that range, and the option with
  no `[project] base` is a finding of the manifest: a project with the option on declares
  `base = "origin/main"` in `[project]`, the remote-tracking ref of the branch it merges into,
  named alike in every clone. A base that is empty, opens with `-` or holds whitespace is a
  finding of the manifest too.
- Migration, minor: under `[commits] refuse-branch-shas = true`, a base that names no commit, or
  that shares no history with the tip, refuses the run, exit 2, where it judged a shortened range
  and could pass: a CI job that runs `commits` with the option on fetches the whole history of the
  base and the branch, as `fetch-depth: 0` of `actions/checkout` does.
- New features, minor: `commits` with no range judges HEAD alone, the commit just made, and
  `commits --base <rev>` overrides `[project] base` for the branch whose SHAs it refuses.
- New features, minor: `show --without-supplement <ref>` prints an issue entry up to its
  `## Supplement`, then one line giving the words it omits, every reference they hold and the
  command that prints the entry whole.
- Migration, minor: an issue entry whose level-two `## Supplement` is followed by a heading of
  level two or one is a finding of `check`. Rename any unrelated heading of that name
  written before this version, such as to `## Supplement notes`, so the entry reads as it did.
- Migration, major: `cli::ShowArgs` gains the field `without_supplement`: a binary that builds it
  by a literal adds `without_supplement: false`.
- Migration, major: `check` reads the scope of a principle from an `**Applies to:**` list and
  reports the retired `**Constrains:**` label, or a near spelling of it, wherever it stands. Replace
  each `**Constrains:**` label with `**Applies to:**` alone on its line and keep its items. A list
  that repeats `*` or puts `*` beside a Component name is a finding. Such a list selected every
  Component before this version. Check the other names, resolve any problem they show,
  then replace the whole list with the single item `*` to keep that scope.
- Migration, major: `assumption` is a built-in register of the root. An assumption is cited
  `assumption@<id>`, and the assumptions home by a `register` reference that names the register
  `assumption` and no anchor. Before upgrading, rename a register the manifest declares as
  `assumption`, and an anchor, Component or location of that name, and repair every reference to
  it. Move any prose already at docs/assumptions.md or under docs/assumptions/ elsewhere unless it
  is meant as the home. Then add the empty home at the root, either docs/assumptions.md holding a
  level-one `# Assumptions` title and an introduction, or a docs/assumptions/ directory whose
  README.md holds them and links each subject file. Run `generate`, then `check`.
- Migration, major: `commits` judges every commit of its range with the current checker, so a commit
  that still spells `**Constrains:**` or lacks the assumptions home is a finding. Put the version
  pin, the relabelled lists and the new home in the first commit of the branch that upgrades, and
  run `check --staged` before committing it.
- New features, minor: record assumptions as level-three entries of the root assumptions home, each
  with one `**Applies to:**` list naming Components or `*` alone. `init` writes the empty home
  docs/assumptions.md and describes principles as defeasible guidance. For every heading register,
  an existing directory now receives a missing README.md when there is no single file, avoiding
  creation of a second home.
- New features, minor: a design head, a principle or an assumption may list a design head, a
  principle or an assumption in its `**Relies on:**` list, and a citation from an assumption
  supports a `rejected` entry.

## 0.12.0

- Migration, major: a finding is an enum, `knowledge_architect::Finding`, whose variant `Custom`
  is the one an extension builds, and phases 1 to 3 return a `ModelFinding`, its variant `Custom`
  likewise. An extension builds a finding as `Custom::at(CHECK, NAME, file, line, what, action)`,
  `Custom::in_file(CHECK, NAME, file, what, action)` or `Custom::new(CHECK, NAME, source, what,
  action)`, then `.into()`, `CHECK` its check's name and `NAME` its kind of finding, in place of
  `Finding::at`, `Finding::in_file` or a struct literal, which are gone. It reads a finding through
  `path()`, `line()`, `fix()`, `custom()` and `texts(&Default::default())` in place of the fields
  `file`, `line`, `what` and `action`, which are gone. `Manifest::complaints`,
  `Manifest::pin_complaint`, `Resolution.complaints`, `normalise_list` and `normalise_one` hold or
  take `ModelFinding` in place of `Finding`; `ExtensionReport.findings` and the return of
  `Prepared::check_message` keep the name `Finding` and hold the enum.
- Migration, major: `document::Trouble` is an enum of the causes a document cannot be parsed, with
  `texts()` in place of the fields `what` and `action`, and no `new` and no `Default`.
  `Model::push_unreadable` takes a `Trouble`, and `Model::push_not_utf8` is gone: call
  `push_unreadable(rel, Trouble::NotUtf8)`. The reason of `CargoTrouble::Unreadable` and the row of
  `CargoTrouble::KeptOut`, reached through `Model::changelog_crates`, are typed values: call
  `to_string()` where a `String` was read.
- Migration, major: the text of a finding, what `texts` returns and what the binary prints of it,
  is internal: it changes in any release with no entry. An extension's tests compare findings by
  their variant, their source and, for an extension's own, the `check` and `name` of its `Custom`,
  never by their text. Of what `klarch` prints, the exit codes and the last line of `check` and of
  `commits`, `PASSED: …` or `FAILED: …`, are the interface; every other printed form is internal. A
  script that reads one of them reads it at its own risk, or calls the library.
- Migration, major: `check --fix` writes only after a full check, from the fixes its findings
  carry. Over a tree whose phases 1 to 3 find anything it writes nothing, the installed files
  included, and exits 1: run `install-agent-skills` to repair the installed set there. A refusal of
  `--fix`, an extension whose preparation fails among them, exits 2 having written nothing.
- Migration, major: `index` and `check --fix` refuse, exit 2 and writing nothing, a generated file
  one of whose directories is a symbolic link, where `index` wrote through it: replace the link by
  the directory.
- New features, minor: the types of a finding's parts are at `knowledge_architect::`: `Custom`,
  `ModelFinding`, `Source`, `Region`, `Position`, `CommitId` and `Fix`, with `Finding::source`,
  `Finding::check`, `Finding::fix` and `Finding::rendered`. A `Custom` given a `Fix::Write` of a
  file the extension lists as generated, by `Custom::with_fix`, is written by `check --fix` where
  its text is the one the extension's generator computed; a fix of any other file, or of other
  bytes, makes `--fix` refuse, exit 2, writing nothing.
- New features, minor: `CargoTrouble::repair` in `knowledge-architect-model`, reached through
  `Model::changelog_crates`: the repair of a changelog crate's `Cargo.toml` that the changelog
  checks cannot use, by its kind, which the `changelog` check's finding and the writers' refusal
  both state.
- New features, minor: `CargoTrouble::file`, the `Cargo.toml` a trouble reached through
  `Model::changelog_crates` is about; and `Hash` on `document::SlugSite`, on `CargoTrouble`, on the
  `ChangelogTable` that `Manifest::changelog` returns and on the citation-free `Level` that
  `Manifest::citation_free` gives, so each can be collected in a set.
- New features, minor: `transcript list --branch` and `transcript search --branch` also keep a
  session one of whose lines has its directory in the branch's feature worktree, so a session that
  moved there with `cd`, whose lines can name another branch or `HEAD`, is found.
- Migration, patch: a command that could not run exits 2 where its stderr is a pipe whose reader
  has closed, where it panicked with exit 101, and no message of a command to stderr panics there.
  The example of a binary that registers an extension, in the crate documentation, writes its
  message with `writeln!` on `std::io::stderr()`, its error ignored: a binary whose main copied the
  example's `eprintln!` changes that line likewise, with `use std::io::Write as _;`.
- Migration, major: `init` without `--rust` refuses, exit 2 and writing nothing, a `.gitignore` at
  PATH that is a symbolic link, a directory or text that is not UTF-8, as `--rust` already did:
  make it a regular file of UTF-8 text before running `init`.
- Migration, major: `worklist --out` reads the selection of the record its seeds give, not the
  whole record: the seeds, every entry that cites a seed and every entry a seed cites but a goal
  or a principle, the `rejected` entries their heads cite and the issues and tripwires citing those heads, each
  `--pull-in` alone, every entry of a declared register whose `search-whole-for` names a Component
  the work touches, every goal, and every principle whose `**Constrains:**` list names `*` or a
  Component the work touches, or that is a seed or a pull-in. A run with no seed and no pull-in
  grades the goals, those principles and the entries of the registers a `search-whole-for` rule
  selects alone; a run that needs every entry graded gives each as a `--pull-in`. `--verify` and
  `--left-out` refuse a work list whose
  snapshot opens with no account of the search, one an earlier version wrote: run `--out` again.
- Migration, major: `WorklistArgs` gains the fields `titles`, `left_out`, `pull_ins`, `planned` and
  `components`, and `Command::Worklist` holds it boxed, `Command::Worklist(Box<WorklistArgs>)`; a
  program that builds the value names the fields and boxes it.
- New features, minor: `worklist --out` takes `--pull-in <ref>`, an entry selected alone,
  `--planned <path>`, a file the work will change or create, which touches its Component and every
  Component enclosing it, the project's root given as `.`, and `--component <name>`, a Component the
  work touches at an intake; a seed and a pull-in are read with the backticks and the whitespace
  around them dropped; the principles in scope are graded by principle agents, and an entry cited
  outside the selection is given by its title line; it prints the selection's size against the
  whole record's, and its snapshot
  lists the planned files, the Components named, the seeds, the pull-ins and the selection.
  `worklist --titles <dir>` writes the title listing a seed review reads, in one file whatever its
  size, with the entries `--out` would select from the same options, and `worklist --left-out <dir>` prints the entries a
  search's selection did not hold. `worklist --verify` marks the line of a seed `(seed)` and that of
  a pull-in `(pull-in)` in `generated-lines.md` and `fit-lines.md`.
- New features, minor: `init` writes the principles home of the root, docs/principles.md, with a
  title and no entry.
- New features, minor: `worktree feature <branch> [--at <commit>]` makes a feature worktree, where
  a session carries its branch: a linked worktree at `<common>/klarch/features/<name>`, each `/` of
  the branch written `+`, on a new branch at `--at` or HEAD. It prints the worktree's absolute path
  alone on its first line, then `branch <branch> at commit <sha>`; no other verb of `worktree` lists,
  prunes or leases it. It refuses, exit 2 and writing nothing, where no ignore rule covers the
  project's `target/`, since `git worktree remove` then refuses the worktree. The library gains
  `WorktreeVerb::Feature` and its arguments, `WorktreeFeatureArgs`, in `cli`.
- New features, minor: the workspace's Cargo.toml that `init --rust` writes builds the dependencies
  at opt-level 1 in the dev profile, `opt-level = 1` under `[profile.dev.package."*"]`, the
  workspace's own crates staying at 0, as the setup skill's section "In a Rust project" says.
- New features, minor: under the `claude` harness, which the manifest it writes declares, `init`
  makes `.gitignore` ignore `CLAUDE.local.md`, appending the line under `# Added by klarch` to an
  existing file, after `/target` under `--rust`, so the project it creates passes the check. Inside
  a repository, whether a rule, this one or `/target`, is already there is asked of the
  repository's `.gitignore` files alone, as the check asks it, whether or not a `.gitignore` stands
  at PATH: a rule they cover is not written, and a line of the clone's `.git/info/exclude` covers
  nothing. Outside one, a line spelling the rule in the existing file covers it.
- New features, minor: the command `worktree` keeps a pool of permanent detached worktrees per
  clone, under git's common directory: `worktree take --agent <name>[=<kind>]… [--at <commit>]
  [--json]` leases one slot per agent at one commit and prints the take id, then each agent's slot,
  its path, its target directory, its scratch directory and its build job count, or one JSON
  object; `worktree release <take id> [<slot>…]` ends that take's leases; `worktree list [--json]`
  shows the slots and the take directories; `release --force <slot>…` and
  `prune --unused-for <days>` are the owner's. The library gains `Command::Worktree` and the types
  of its arguments, `WorktreeArgs`, `WorktreeVerb`, `WorktreeTakeArgs`, `WorktreeReleaseArgs`,
  `WorktreeListArgs` and `WorktreePruneArgs`, in `cli`.
- New features, minor: the command `history list-large-paths [--min-bytes <size>] [--base <rev>]`,
  the blobs the branch adds at or above a size, 512 KiB by default, each with its paths, the commits
  that add it and whether HEAD holds a file at each path, the base `--base` or else the manifest's
  `[history] base`; the command `history reword --message-for <commit> <file>...` or
  `history reword <commit> --message-file <file>`, each with `[--base <rev>] [--apply]`, the
  messages of commits of the branch replaced, every tree kept, uncommitted changes admitted, the plan
  alone without `--apply`, and with it the old head kept in a backup ref under
  `refs/klarch-history/` and the branch moved by compare-and-swap; the command
  `history backups [--older-than <n>d] [--drop <ref>...] [--apply]`, the backup refs listed and
  dropped only where another ref holds their commits; the command
  `history move-commits <commit>... --after <rev>` or `history move-commits --onto <rev>`, named
  commits moved right after a destination, or every commit of the branch moved onto a new base;
  the command `history squash-scattered <commit>... [--anchor oldest|newest|<commit>]
  [--message-file <file> | --keep-anchor-message]` or `history squash-scattered --fixups`, named
  commits gathered into one, or each `fixup!`, `amend!` and `squash!` commit folded into its
  target; both with `[--base <rev>] [--apply]`, merging each commit onto its new parent with
  `git merge-tree`, which needs git 2.40 or newer, refusing a dirty tree, writing again the
  generated files of each new commit where a manifest of the repository is found, so a conflict
  confined to the files that commit's regeneration writes is resolved, and with `--apply` bringing the index and the working tree to the
  new tip; `history` also runs in a git repository
  where no manifest of the repository is found, none at or above the working directory or one above
  the top level of its work tree, where it refuses a binary built from another checkout and meets no
  version refusal. A binary hands it to `cli::history` where `cli::history_without_manifest` answers
  `true` for what `cli::locate_typed` found, as the setup skill's snippet shows; `Command::History`,
  `HistoryArgs`, `HistoryVerb`, `HistoryListLargePathsArgs`, `HistoryRewordArgs`,
  `HistoryBackupsArgs`, `HistoryMoveCommitsArgs`, `HistorySquashScatteredArgs`, `cli::history`,
  `cli::history_without_manifest`, `cli::locate_typed`, and `FindError` re-exported at the crate's
  root. `Manifest::find`, re-exported at the crate's root, now stops at a directory's
  entry for the manifest that cannot be read for a reason other than its absence, such as a
  directory that cannot be searched, where it walked past it, and walks up from the absolute form
  of a relative start, where it stopped at the start's first component.
- Migration, major: `[history]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that registers a top-level table `history`
  no longer receives it: every run reports "[history] is missing, and an extension this binary
  registers reads it", and a `[history]` holding a key other than `base` fails the parse of the
  manifest. Rename the extension's table.
- Migration, major: `check` reports a `[changelog] assembled` path and a `[changelog]
  assembled-url` holding a line break, findings of the manifest in its first phase that stop the
  run: write the value on one line, in the project and in every project the consumer's tests build.
- Migration, minor: under the `claude` harness, `check` reports, in its last phase and on the path
  `CLAUDE.local.md`, a project whose `.gitignore` files do not cover `CLAUDE.local.md` at its root,
  the machine-local instruction file the harness loads: add the line `CLAUDE.local.md` to
  `.gitignore`, in the project and in every project serving `claude` that the consumer's tests
  build. A line of the clone's `.git/info/exclude` or of the per-user excludes file covers
  nothing, nor a line in another case than the name's, whatever case folding the clone declares.
  `commits` reports it on each commit it judges while the working tree's `.gitignore` files do not
  cover the file, and reports each judged commit whose tree holds the file.
- Migration, major: every project carries the home of the built-in register `principle` at its
  root, docs/principles.md or a docs/principles/ directory behind a `README.md` that links
  every subdocument, a heading register whose entries are level-three headings; a project creates
  it, with a title and no entry, and so does every project the consumer's tests build, mock projects
  included. An existing docs/principles.md or docs/principles/ at the root becomes that home and is
  judged as one: each level-three heading in it is a principle and owes its slug and a
  `**Constrains:**` list. The same file or directory in another Component is refused, a finding of
  phase 2 that stops the run. A location that names `principle` in its `registers` is refused, and
  so is a register the manifest declares under the name `principle` with a storage of its own.
- Migration, patch: a `rejected` entry cited by a principle is no longer reported as cited by no
  design entry, and the finding on one cited by neither reads "is cited by no design entry and no
  principle". A consumer whose tests pin that finding's text changes them.
- New features, minor: a principle is cited `principle@<id>`, and the principles home by a
  `register` reference that names the register `principle` and no anchor; either reference written
  with an anchor is malformed.
  The check `lists` reports a principle whose body carries no `**Constrains:**` list or two, a
  list with no item, and an item that is not one Component's name or `*`, in backticks. A design
  head or a principle may end with a `**Relies on:**` bullet list naming the design heads and
  principles it stands on, and `lists` reports an item that is not one reference to a design head
  or a principle, an item the entry's body above the label does not cite, an item naming the entry
  itself or named a second time, a list with no item, a list that is not the entry's last block,
  and a list on an entry of any other register; and a `**Constrains:**` list on an entry of any
  register but `principle`. For both labels, `lists` reports a list outside
  every entry of every register, and a line a reader takes for the label that the parse reads as
  none, such as `**Relies on**:`, a label in a block quote, or a label with text after it on its
  line.
- New features, minor: a declared register takes the manifest key `search-whole-for`, a list of
  Component names: the record search selects every entry of
  the register where the work touches a Component it names. An empty list, a name that is no
  Component, and the key on a built-in register are each a finding on the manifest.
- New features, minor: on types re-exported by this crate, `Manifest::find_typed`, the walk up to
  the nearest manifest with its error typed as `FindError`, `FindError::NotFound` where no
  directory at or above the start holds one and `FindError::Unreadable` where one found cannot be
  loaded or a directory's entry for it cannot be read for a reason other than its absence, its text
  the text `Manifest::find` gives; `Manifest::history_base`, the revision
  `[history] base` names; and `Manifest::components`, every Component, the root first, each with its
  name and its path, whose `owning` gives the deepest Component holding a project-relative path,
  whether or not the tree holds it.
- Migration, patch: the check of relative markdown links reads a bare link target with balanced
  parentheses, three levels deep, the least CommonMark asks of a reader, so `[a](a(b).rs)` links to
  `a(b).rs` and no longer gives a finding that `a(b` does not exist; a bare target nested deeper,
  or with an unbalanced `(`, is still read up to its first `)`. A test that pins such a finding of
  that check changes it.
- Migration, patch: `install-agent-skills` exits 1, not 2, when a write or a removal fails after
  another one was made, and lists what it wrote and removed before the failure; it exits 2 only
  when it wrote and removed nothing. A script that handles exit 2 of it by repairing the path its
  error names and running it again does the same on exit 1.
- New features, minor: where the goals home is a directory, `worklist --out` gives the agent that
  grades goals the home's `README.md` once, under its first goals file's heading, so the definitions
  the goals share reach the goal agents, and counts it in that agent's load.

## 0.11.0

- Migration, patch: this file holds the entries of the package `knowledge-architect` alone, where
  it held a copy of the changelog of the whole project: each published crate of knowledge-architect
  now ships a changelog of its own, holding the entries its consumers meet, so the Migration entries
  of this release are in the changelogs of several crates. A project moving its pin across this
  version fetches the new version, with `cargo fetch` after editing the pin, then runs `<command> changelog knowledge-architect --from <old pin>`, by the
  project's declared command, and reads what it prints, the entries of every crate it depends on from the checker's repository over the versions
  crossed, in place of this file alone, whatever the installed setup skill it runs says.
- Migration, major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- Migration, patch: `id` refuses an argument holding `@`, a whole reference given for the id, with the
  repair after the grammar:
  ``not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+; give the id alone, the part after the last `@` ``.
  The line of a malformed id without `@`, and the exit code 1, are unchanged. A consumer whose tests pin that line for such an argument
  changes them.
- Migration, patch: the refusal of a binary newer than the version the manifest pins names, as the
  move of the pin, the order of the setup skill's pin move: set `[project] checker-version` and
  the maintenance crate's versions of the checker's crates, run `cargo fetch`, then run
  `<command> changelog knowledge-architect --from <pinned>`, by the project's declared command, and
  read what it prints. It said to read the changelog of each version, then set the pin. A consumer
  whose tests pin that text changes them.
- Migration, patch: the refusal of `index`, `index --staged` and `check --fix` over a generated file
  whose directory the tree does not hold names, as its repair, giving the file a path in a
  directory the tree holds, by the configuration of the extension that generates it or by
  `[changelog] assembled`, where it named configuring the extension alone; and the refusal of
  `check --fix` whose staged generated files cannot be computed adds the line
  `→ where the working tree already holds the repair: stage it, and run again`. A consumer whose
  tests pin those texts changes them.
- Migration, major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- Migration, major: `cli::TranscriptShowArgs` gains the public fields `to`, `to_line` and
  `redact`, so a program that builds it by a literal adds them, `None`, `None` and `false` for the
  run it made before.
- New features, minor: `worklist --seeds-from` takes a plan document's directory or its `README.md`, and
  seeds from that `README.md`'s section "What is already decided"; it refuses a harvested slice.
- New features, minor: `changelog <package> --from <version> [--to <version>] [--package <name>]…` prints
  the changelogs of the packages a Cargo project depends on, over the versions above `--from`, up
  to `--to` included where given, `Next release` never, in the layout of an assembled changelog
  with no generated header, the named package first under each category, then the others by
  package name. It reads the resolved graph by `cargo metadata --format-version 1 --manifest-path
  <root>/Cargo.toml --locked --offline` at the project's root, so it writes no file and reaches no
  network, and each package's `CHANGELOG.md` beside its `Cargo.toml`, in its newest version, each
  package's entries placed by the categories and the unclassed versions its own preamble states.
  It reads every package whose `repository` equals the named package's, the named package alone
  where it sets none, or, with `--package`, exactly the named set. A package with no readable
  `CHANGELOG.md`, naming the file, every line of a preamble of no shape the read takes and every
  line the parse could not read, whatever its section, and, in a section of the range, an entry of
  a category its preamble does not list or with no tag in a classed version, each naming the file
  and the line, are reported after the layout, exit 1. A root with no `Cargo.toml` is exit 2, since
  it holds no Cargo project for the command to read; Cargo's failure, as over a lock file that a
  pin's edit left stale, is exit 2 with Cargo's message and the repair of `cargo fetch`, and so is a
  name the graph does not hold; a value of `--from` or `--to` that is no version, and a `--to` not
  above `--from`, are refused while parsing, exit 2.
- New features, minor: a passing `worklist --verify` writes `closing-sections.md`, every report's
  `## Decided` and `## Met outside the task` in the order of `agents.txt`, at every occasion. Each
  verdict file holds its act verdicts whole under `## Act verdicts`, then its light verdicts,
  `constrains` or `touches` with the action `respect` or `none` and an empty `owner-question`, as
  their lines under `## Light verdicts`, with no entry text; the line `--verify` prints per subject
  counts its act verdicts.
- New features, minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- New features, minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- New features, minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- New features, minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.
- New features, minor: `changelog`, `ChangelogRequest` and `VersionRange` in
  `knowledge-architect-query`, the logic of the command `changelog`, and `cli::ChangelogArgs` with
  the variant `cli::Command::Changelog` in `knowledge-architect`, a binary that flattens
  `cli::Command` offering the command with no change.
- New features, minor: `transcript show --to <text>` and `--to-line <n>` end the output at a
  message, and `transcript show --redact` replaces the machine's private data in everything it
  prints, reading the owner's terms and an opt-in from the user-level file `redact.toml`, and
  prints the counts of the replacements last. The file sits under
  `$XDG_CONFIG_HOME/knowledge-architect` where that variable holds an absolute path, else under
  `~/.config/knowledge-architect`, and under `%APPDATA%\knowledge-architect` on Windows.

## 0.10.0

- Migration, patch: the findings on the installed agent files, one missing, differing or unshipped, a
  deletion of one not staged, and a root CLAUDE.md that does not import the primer, no longer stop a
  run in phase 2: the last phase reports them, beside every other finding, in a check named `agents`
  on the `checked:` line, and a reference to what a missing file defined is reported beside them.
  `index`, `index --staged`, `id`, `worklist`, `new-component`, `check --fix`'s generated files and
  an extension's `prepare` no longer wait for them. A consumer's test that pins a stop in phase 2 on
  such a file changes.
- Migration, minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- Migration, major: `show` refuses a goal or the root's goals home written with an anchor, exit 2, as
  malformed; `id`, `show` and `worklist` print a goal as `goal@<id>`; and `worklist` gives every
  agent the root's goals as title lines, and no other.
- Migration, major: `worklist --verify` judges reports whose lines give each entry a verdict, an
  `against`, an action, an `owner-question`, a quotation of the entry's text and a reason, after the
  seed field, with `## Decided` and `## Met outside the task` closing each report, and refuses a
  report filled with a grade and a relation; it writes `verdicts-<subject>.md` per subject of the
  work and `generated-lines.md`, or `gaps.md` and `fit-lines.md` at a design audit, and no longer
  writes `bears.md` and `may-bear.md`. A project whose own skill, agent or script names those two
  files, or the grades `bears` and `may-bear`, rewrites it to the verdict files and the verdicts, as
  the record searcher agent describes them.
- Migration, major: `transcript list` and `transcript search` refuse a `--since` date that is no day of the
  calendar, such as `2026-13-45` or `2026-02-30`, exit 2, where they took it as text and answered. A
  script that passes such a date passes a real one.
- Migration, major: `cli::run` refuses a value of `cli::CheckArgs` that sets both `fix` and `staged`, and a
  value of `cli::WorklistArgs` that sets a bound or a seed beside `verify`, as the command line does. Before, a
  value built by hand with both of the first ran as `fix`. A binary that builds no such value changes nothing.
- Migration, major: the module `knowledge_architect::testing` leaves. An extension's tests add the package
  `knowledge-architect-testing` to their dev-dependencies, at the exact version of `knowledge-architect`, and import
  `foundation`, `run_with`, `Phase`, `Report`, `Stop`, `Structure` and `CHECKS` from `knowledge_architect_testing`.
- Migration, major: `cli::WorklistArgs` gains the public fields `work`, `subjects`, `since`,
  `seeds_from` and `check`, and `cli::run` refuses a value that sets any of the first four beside
  `verify` or `check`, or `check` beside `out` or `verify`. A program that builds the struct by a
  literal adds them, empty or `None` for the run it made before.
- Migration, major: `cli::TranscriptShowArgs` gains the public field `from_line`, the flag
  `--from-line`, so a program that builds the struct by a literal adds it, `None` for the run it
  made before.
- Migration, major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- Migration, major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.
- New features, patch: the refusals name the repair of each cause: a commit's tree that does not load
  under `commits`, by a range reaching before the manifest, a git read or an extension; a manifest
  the staged tree or a commit holds as a symbolic link or a submodule, replaced by the file; the
  staged tree's under `check --staged`, `index --staged` and `check --fix`, on the line under the
  reason; a range that does not resolve, fetching or correcting each revision it names; a citation
  of a range commit by SHA, writing enough digits; a binary of another version, or one refused a
  `"fixture"` or `"self"` pin; a missing or symlinked destination of a generated file; a staging of
  the generated files git refuses; an extension that cannot prepare, under `check`, `index` and
  `check --fix` too; the note on untracked files names the findings' own repairs.
- New features, patch: `init` outside every git worktree names each file of the installer's namespace it removes, as
  `fixed: removed <path> (installed)`, since no git holds a copy of it.
- New features, patch: the `checker source:` line of `check` and the `cargo clean` of the refusal of a foreign build name `query`,
  `transcript` and `create`.
- New features, minor: `transcript` labels a shell command the owner ran with the `!` prefix `owner-shell`, a role `--role`
  takes, and its output `injected shell-output`; it labels an interrupt that carries no `interruptedMessageId`
  `owner-interrupt` by its whole text, shows the first line of a forked subagent's file as `injected fork-context`,
  naming the parent's line up to which the fork inherits its context, in place of the copy of the parent's dispatching
  call the fork's file holds, and labels the message lines of a file with no field `unlabelled`, where it labelled
  them by a leading tag.
- New features, minor: `worklist --out` takes `--work <path>` for each file of the work, whose words leave
  the bound, `--subject <id>` for each subject of the work, `--since <commit>`, which marks the entries
  whose file changed since the commit, and `--seeds-from <plan>`, which takes as seeds the design and
  declared-register entries a plan document's section "What is already decided" cites; it writes
  `work.txt`. It packs by search unit, each Component and declared location, a search unit above half
  the bound getting agents of its own, gives an agent the heads, the entries of declared registers
  and the `rejected` entries its entries cite and another agent grades, read only, and the goals as title lines, the goals graded by goal agents,
  under a default bound of 40,000 words, where it was 25,000.
- New features, minor: `worklist --check <dir>/agent-<n>` judges one agent's report by the rules of
  `--verify`, with the same findings, and writes and removes no file, so a record searcher checks
  its own report while the other agents still fill theirs.
- New features, minor: `transcript show --from-line <n>` starts at the first kept line numbered `n` or above, such as the
  agent's line where a piece of work begins; it excludes `--from`.
- New features, minor: the header of every `transcript` verb names each text the harness cut before writing it, with its
  file and line, the count of characters left out, and the file the harness names as holding it whole; the output
  of a command the owner ran is read for none.
- New features, patch: `transcript search --role tool` keeps the tool lines, where it kept none; two `sessionId`s
  sharing their first 8 characters take two handles, `#2` on the later, where they took one and `show` named the
  first; `transcript show` prints the header before a session it cannot name; the header names, as a gap, each file a run over one project leaves out because its first
  chain line holds no `cwd`.
- New features, patch: `transcript` labels a command the harness writes with no `commandRun`, as `/compact` and `/restart` do,
  `owner-command`, named by its `<command-name>` tag, and its output `injected command-output`, where it labelled the
  `user` lines `unlabelled` and reported the `local_command` lines as a gap.
- New features, minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

## 0.9.0

- Migration, major: every command asks git about the repository the project's directory lies in, and
  no longer honours `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` or
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`. A project whose repository git finds only through these
  variables, with no `.git` at or above its directory, now gets exit 2, "not a git repository", from
  every command. Give it a `.git` that git finds from its directory, such as a `.git` file naming
  the git directory, `gitdir: <path>`.
- Migration, minor: a binary that dispatches the core's command enum, as the setup skill's
  maintenance crate and the crate documentation's extension example do, hands `Command::Init` to
  `cli::init` before `cli::locate`, with the libraries and packages it gives
  `cli::refuse_a_foreign_build`. Without that arm the binary still compiles, and its `init`
  refuses inside a project and cannot run outside one. The setup skill's main and the crate
  documentation show the arm.
- New features, minor: `klarch init [PATH]` creates a project: its manifest, pinned to the binary that
  runs it, the installed agent files, and every document and register home the check requires,
  then the indexes and the check. It overwrites no hand-written file outside the installer's
  namespace and asks nothing; `--component` adds Components, `--command` declares the command,
  `--vcs` decides whether `git init` runs, and `--rust` adds the maintenance crate, its workspace
  and its cargo aliases. The core's README says
  what it refuses.
- New features, patch: `check --staged` run as a pre-commit hook judges the tree the commit records also in
  a linked worktree whose project lies in a subdirectory of its repository, `git commit -a`
  included, and a stray `GIT_DIR` no longer points the walk at another repository. `init` refuses
  `GIT_INDEX_FILE` alone.
- New features, minor: `klarch index --staged` names each generated file whose working copy is out of
  date for the working tree, with `index` as the command that rewrites it.
- New features, minor: `klarch commits` names, for a generated file two or more commits of the range
  fail on, the repair that reaches each: regenerate it at each and fold each regeneration into its
  commit.
- New features, minor: `klarch new-component <DIR>` adds a Component to a project: its line in
  `[project] components`, keeping every other byte of the manifest, and its documents and homes.
- New features, minor: `klarch worklist --out <dir>` writes the work list of a search of the whole
  record: every entry grouped into clusters rooted at a design home's subjects or a declared
  register's groups, packed into agents under a bound in words, with each agent's entries and the
  report it fills, and a snapshot of every entry as `show` prints it, and prints each agent's
  clusters with their loads; `klarch worklist --verify
  <dir>` checks the filled reports and, when they pass, assembles the entries graded `bears` into
  `bears.md` and those graded `may-bear` into `may-bear.md`.
- New features, minor: `klarch id <id>…` says whether each id is free, or lists every entity the project
  defines under it; it refuses an incomplete model.
- New features, minor: `klarch transcript list`, `show` and `search` read the session transcripts Claude
  Code writes: the project's sessions, cut where a new session starts, `/clear` included, each line
  labelled by its fields as the owner's, injected, the agent's, a dispatch or a tool's, and a header
  naming every line and value the command does not recognise. The core's README says how.
- New features, minor: `cli::init`, `cli::InitArgs`, `cli::NewComponentArgs`, `cli::Vcs` and the
  command enum's variants `Init` and `NewComponent`; and the agent-skills crate's `SNIPPETS`, the
  files the setup skill's Rust section shows.
- New features, minor: `cli::Command::Worklist` and `cli::WorklistArgs`.
- New features, minor: `cli::Command::Id` and `cli::IdArgs`.
- New features, minor: `cli::Command::Transcript`, `cli::TranscriptArgs`, `cli::TranscriptVerb`,
  `cli::TranscriptListArgs`, `cli::TranscriptShowArgs` and `cli::TranscriptSearchArgs`.

## 0.8.0

- Migration, major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.
- New features, minor: `anchors` lists every anchor of the project, the constructed ones included, with
  its kind and its path, and, under every anchor but a plan's, the home of each register it
  carries; it exits 1 when a home is missing.

## 0.7.0

- New features, minor: `show register@<anchor>@<register>` prints the home the tree holds, the register's
  shape and every site that cites it.

## 0.6.0

- Migration, minor: the installer's namespace holds every
  `.claude/workflows/knowledge-architect-<name>.js`: `install-agent-skills` writes and removes
  those files, and `check` compares them byte for byte with the shipped set, as it does the skills
  and agents. A project renames its own saved workflow of such a name.
- Migration, major: `check --fix` refuses, exit 2, or 1 where it already installed agent files, when
  the index differs from HEAD and a generated file it would write differs from the one the staged
  tree needs, or when the staged tree's generated files cannot be computed, and it refuses
  `--staged`. A script or a CI step that runs `check --fix` over a partly
  staged index handles exit 2, or runs `index --staged` first.
- Migration, major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.
- Migration, major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`, and
  `Snapshot::revision` says whether the snapshot is a commit's tree or the one git's index would
  commit. An extension renames the variant and the type; under `check --staged` it is prepared
  over a snapshot with `Purpose::Check`, and under `index --staged` and the comparison of
  `check --fix` with `Purpose::Index`.
- Migration, major: `cli::Command::Index` carries `IndexArgs`, and `cli::CheckArgs` has the field
  `staged`. Code that builds either by name adds the field.
- New features, minor: `check --staged` judges the tree git's index would commit, HEAD's tree with the
  staged changes, by `check`'s rules, and prints a `tree: staged` line; it says when nothing is
  staged.
- New features, minor: `index --staged` writes the generated files the staged tree needs into git's index,
  and touches no working-tree file, for a commit of part of the working tree.
- New features, minor: `extension::Tree` is `Clone` and `Copy`.

## 0.4.0

- Migration, patch: the summary of `commits` reads `<n> commits, <p> passed, <f> failed`, where it read
  `<j> judged, <f> failed`, and each commit's line reads `passed` where it read `judged`. A commit
  whose message alone carries findings now counts as failed, and its line names each source of its
  findings with its count. The verdict line and the exit code are unchanged. A script that reads
  the summary changes the words it matches.
- New features, minor: `show` resolves a `planned@<anchor>@<path>` reference, says whether its target now
  exists, and lists the plans that cite it. `show` on a path also lists its planned citations, and
  its citations written with or without a trailing slash.
- New features, minor: `Finding` implements `Hash`, so findings can be collected in a set.
- New features, minor: `CHECKER_VERSION` is the version of the core library, the value a project's
  `[project] checker-version` must hold. A test that copies a mock project out of its library's
  directory writes it into the copy's manifest.

## 0.3.0

- Migration, minor: `cli::refuse_another_version` refuses a run over a project whose
  `[project] checker-version` the binary does not satisfy. A project's maintenance crate or
  extension binary calls it in its `main`, after `cli::refuse_a_foreign_build` and before its
  match on the command, as the crate's template shows; without the call, that binary enforces no
  pin.
- New features, minor: `check` names, above its verdict, each file holding a finding that git does not
  track, and says to commit it, or to move it out or ignore it.

## 0.2.0

- Migration, major: `cli::Command::Check` takes its arguments, `Command::Check(CheckArgs)`. Code
  that builds or matches the variant by name writes `Command::Check(CheckArgs { fix: false })`, or
  matches `Command::Check(_)`.
- New features, minor: the reference kinds `spec` and `milestone`, carried by the anchor `plans`, and
  one anchor per milestone directory, carrying `spec` for its step specs. `show` prints a spec
  or a milestone document, and every reference to it.
- New features, minor: `check --fix` applies every safe fix before checking: it installs the agent files
  when one is missing, differs or is no longer shipped, writes every stale or missing generated
  file, lists each, then runs the check. An upgrade that removes a shipped file takes a
  `git add` and a second run.
- New features, minor: `--version` prints the version of the checker that runs, from any directory.

## 0.1.0

- the binary is `klarch`.
- the library and the binary are one crate, `knowledge-architect`, imported as
  `knowledge_architect`.
- `install-agent-skills` writes the shipped agent files and removes unshipped ones from its
  namespace.
- `install-agent-skills` refuses a symbolic link on an owned path, and a manifest holding a
  refused declaration.
- the public API is the crate root and four modules: `cli` for a binary's `main`,
  `extension` for writing an extension, `document` for reading a document's parse, `testing`
  for running the core over a mock project. Every other module is private.
- `cli::Gathered` gathers what a run reads before any check; `complete_working_tree`
  returns it.
- `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
  `extension::Resolution` are non-exhaustive.
- the `testing` feature is removed.
