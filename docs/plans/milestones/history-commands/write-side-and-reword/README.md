# Slice 1: the write side of `git`, the history crate, and `reword`

The spec of the first slice of `milestone@plans@history-commands`. Read the milestone's
`README.md` first: its names, its rules of "How the work is done" and its decided design bind this
slice. Its threads and their arguments are in the milestone's
`deliberation.md`, since the milestone document cites them, per
`skill@knowledge-architect-planning@spec-contents`.

## Builds

In this order, each step a commit or more of its own:

1. **The write side of `git`**, per `thread@history-commands@git-write-side`, each function an
   `Invocation` run by `Invocation::run`, per `design@git@git-is-asked-through-invocation`, each
   public through `path@git@src/lib.rs` with its errors documented, as New names of the milestone
   lists them for slice 1: `ObjectId` and `TreeEntry`, a new type, since neither `Entry` nor
   `SnapshotEntry` holds a tree's own entries; the raw commit-object reader, which asks with
   `--no-replace-objects`, and the writer, which drops the signature headers of a rewritten commit;
   the tree reader by `cat-file --batch`,
   the one-level writer by `mktree` and `write_tree` over every changed level; the compare-and-swap
   ref move, the must-not-exist ref create and the ref delete; `check_message`, the pure refusal of
   a message holding a NUL byte; and `reword`, one function for the messages of a range, which calls
   `check_message` before any write, checks that each commit it replays has exactly one parent, the
   previous commit, writing nothing otherwise, and answers the new head with each commit whose
   signature it dropped, `Rewritten`. Beside them, the reads slice 1's commands need, each a function of `git`
   per `principle@an-operation-in-git-s-terms-is-the-library-s`, each answering a failed git as an
   `Err` carrying git's reason, per `design@git@failed-git-is-an-error`, and keeping
   `GIT_INDEX_FILE`: `merge_base`, `list_refs`, `current_branch`, `ref_last_moved`, `added_blobs`,
   which reads the blobs each commit of the range writes, with their paths and the commits that
   introduce them, by `log --raw` as New names says, `commits_with_parents`,
   `commits_only_reached_by`, the holder test of `backups`, and `top_level`, which asks
   `inside_work_tree` first and answers `Ok(None)` outside a work tree, a bare repository included.
   The base is resolved once by `resolve_revision`, with `Resolved`, one run of `git rev-parse`
   that gives its commit and the full name of the ref it names, added to
   `path@git@src/repository.rs` by a repair of the review before the merge; each commit named is
   resolved by the existing `commit_of`, per `design@history@a-revision-is-resolved-once`. `named`
   stays `pub(crate)`: the history crate prints each path as git names it, from git's own output.
   They sit in modules by domain, per `design@git@operations-in-modules-by-domain` and the decided design below: the
   objects in `path@git@src/objects.rs`, the refs in `path@git@src/refs.rs` and the rewrites in
   `path@git@src/rewrite.rs`, three new modules; `merge_base`, `added_blobs`,
   `commits_with_parents` and `commits_only_reached_by` in `path@git@src/history.rs` and
   `top_level` in `path@git@src/repository.rs`, existing ones. Every writing invocation this step
   adds carries `-c gc.auto=0`, and builds its `Invocation` through a private
   function of its module that returns it unrun, which C5's test reads through
   `Invocation::arguments`, a `#[cfg(test)] pub(crate)` reader added to
   `path@git@src/invocation.rs`, since the fields of `Invocation` are private to that module; it is
   no public item, as `path@git@CLAUDE.md` requires of an item made for a test. The doc comment of
   each new module points to `design@git@operations-in-modules-by-domain`, as each existing
   module's does.
2. **The crate `knowledge-architect-history`**, in `path@knowledge-architect@crates/history/`,
   created by `cargo klarch new-component`, which appends its directory to `[project] components`
   of `path@knowledge-architect@knowledge-architect.toml`, its first write, and writes its README,
   CLAUDE.md and the register homes a Component carries; it refuses over a model whose phases 1 to
   3 find anything, installs the agent files again and runs `check --fix`. Its `Cargo.toml`, with
   the `include` key `path@testing@tests/package_include.rs` requires and
   `repository.workspace = true`, which no check holds, per
   `issue@check@no-check-holds-that-the-changelog-crates-share-one-repository`, CRATES-IO.md,
   CHANGELOG.md and its membership of the workspace, in the members and in the header comment of
   the workspace's `path@knowledge-architect@Cargo.toml`, are written by hand. Its README states
   the conditions a target project meets and that the crate also runs outside one with no
   guarantee, as `worktree-pool`'s does, per
   `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter`, and
   declares its text output no contract, as `transcript`'s does, per
   `issue@knowledge-architect@command-output-is-not-declared-a-contract`. It depends on `git` alone
   among the crates of the workspace, as the milestone's decided design for the crate says. Its
   typed API, handed the repository's top level, holds the range, the base, the plan, the
   verification, the backup ref and the compare-and-swap move of the branch, shared by every
   command, and `reword`, `backups` and `list-large-paths`; it publishes `component_dir`,
   `CRATE_DIR` and `PACKAGE`, as every crate the binary links does. It prints through a copy of the
   writer, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`, and the module
   documentation of `path@check@src/commands/output.rs`, which names the crates holding a copy,
   gains it. The binary links it: its dependency line in `path@cli@Cargo.toml`; the three hand lists
   of `path@cli@src/main.rs`, per `issue@cli@the-linked-libraries-are-listed-by-hand`, and the list
   of directories that
   `the_binary_names_the_checker_s_directories_and_counts_the_files_under_them` of
   `path@testing@tests/binary.rs` asserts, since the history crate joins the directories the
   binary's source spans, per `design@check@checker-directories-are-compiled-in`; the
   `cargo clean -p` line that
   `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` of
   `path@testing@tests/binary.rs` asserts, the crate comment of `path@cli@src/lib.rs` and
   `path@cli@README.md`; the release's two crate lists in
   `path@knowledge-architect@.github/workflows/release.yml`, with the comment above its publish
   loop, per `issue@knowledge-architect@the-publish-order-is-spelled-by-hand`, and
   `path@xtask@tests/workflows.rs`; the `find` command of
   `design@check@checker-source-literals-are-data`, which lists the checker's source;
   the table of Components of this root's `path@knowledge-architect@CLAUDE.md` and the table of
   crates of `path@knowledge-architect@README.md`. Why it holds a copy of the writer rather than
   depending on `check` is the milestone's decided design for the crate.
3. **`klarch history`**, declared in `path@cli@src/cli/history.rs`, a submodule of
   `path@cli@src/cli/mod.rs` as `path@cli@src/cli/transcript.rs` is, its variant
   `Command::History` joining the dispatch match of `cli::run`; `Manifest::find_typed` and
   `cli::locate_typed`, answering the typed error `FindError` of the milestone's New names, a stat
   error of the walk being `Unreadable`, added beside `Manifest::find` and `cli::locate`, which keep
   their signatures, `FindError` re-exported by `cli`, and by `check` where its facade re-exports
   the manifest's types, so that a binary written against `cli` alone matches `NotFound`;
   `path@cli@tests/public_paths.rs`, which names `cli`'s public items, gaining those of this step; `cli::history`, as `cli::init` is, which refuses a foreign build over the top
   level of the repository the working directory is in and runs the history crate; and, at the
   three dispatch sites, `cli::locate_typed` called first and `history` handed to `cli::history`
   where it answers `NotFound`, or a manifest whose root lies above the top level of the git work
   tree the working directory is in, which `cli::history_without_manifest` tells, per
   `thread@history-commands@history-dispatch-without-manifest` and the condition of the
   milestone's decided design of the dispatch.
   The setup snippet, `path@agent-skills@snippets/xtask-main.rs`, is rendered into the installed
   setup skill, `{{snippet:xtask-main.rs}}`, which `the_setup_skill_ships_the_compiled_snippet` of
   `path@agent-skills@src/lib.rs` asserts, so its edit is followed by
   `cargo klarch install-agent-skills` in the same step. The tests of `history`'s dispatch, C9's
   first site and C10, get a file of their own under `path@testing@tests/`, beside
   `path@testing@tests/binary.rs`, as `transcript`'s and `worktree`'s are, per
   `issue@testing@binary-rs-is-past-one-read`; the step's commit argues the rest of that issue, a
   split of the file by command or none. The New features entries of `model`, of each crate that
   re-exports the typed forms, and of `cli`, as the milestone's decided design for
   `thread@history-commands@history-in-klarch` lists them. The texts of the milestone's table for
   `design@check@installed-binary-version-check` and
   `design@cli@the-commands-are-a-library-module` are repaired in the same step.
4. **The manifest key `[history] base`**, a built-in table of `Declared` in
   `path@model@src/manifest.rs`, with its accessor `Manifest::history_base`, read by `cli` and
   passed to the typed API, per
   `thread@history-commands@range-and-base`, refusing unknown keys as `CommitsDecl` does; a
   changelog entry states what an extension that registers a table named `history` meets, "[history]
   is missing, and an extension this binary registers reads it" on every run, and a parse failure
   for a `[history]` holding its keys, in the crate whose consumers meet it, per
   `design@knowledge-architect@entry-owning-component`.
5. **`reword`**, the same-tree replay, admitting a dirty tree, per
   `thread@history-commands@reword-with-dirty-tree`; **`backups`**, per
   `thread@history-commands@old-head-kept`, with the command line of the milestone's New names;
   **`list-large-paths`**. Their command lines, from tcfd's commands of the same names, adapted at
   the design audit and argued in the inventory, rule 3 of "How the work is done"; tcfd has no
   `backups`:
   - `klarch history reword --message-for <commit> <file> [--message-for <commit> <file>]...` and
     `klarch history reword <commit> --message-file <file>`, each with `[--base <rev>] [--apply]`,
     each message read byte for byte from its file, with no normalisation of its end; tcfd's `-m`,
     `--subject`, `--append`, `--replace`, `--all`, `--replace-re` and `--filter` are dropped, the
     default D5 of the milestone, which the owner approved;
   - `klarch history list-large-paths [--min-bytes <size>] [--base <rev>]`, the size 512 KiB by
     default, tcfd's value, with a K, M or G suffix, the threshold read as reached at or above the
     size; tcfd's `--min-lines` and its section of Git LFS pointers are dropped, the default D6 of
     the milestone, which the owner approved.

   The rest of the adaptation, decided at the design audit: `reword` refuses a named commit whose
   new message equals its message, an empty new message, and a target whose `encoding` header is
   not UTF-8, each exit 1 in the plan run; it prints no trailer warning, which needs an environment
   the wrapper does not offer; it sets no guard on other refs inside the range, since another holder
   of the old commits loses nothing; a rewritten commit carrying a note is named in the plan, with
   no refusal; the undo is printed as the compare-and-swap of the branch ref, never tcfd's
   `git reset --hard`, which would destroy the dirty tree `reword` admits. `list-large-paths` sets
   no base-presence marker and takes no path scope. A path is alive at HEAD where HEAD's tree holds
   a file at that path, whatever its content, and dead otherwise, as tcfd's report reads it.

   Every history command refuses `GIT_INDEX_FILE`, exit 2, before it runs anything, at the entry
   every command shares, as `init`'s refusal is `create`'s, per the milestone's decided design of
   the replay. No command of slice 1 reads `git status`: `reword` admits a dirty tree, and `backups`
   and `list-large-paths` need no clean tree; C8's test reads it with `--no-optional-locks`. The
   refusal of a merge commit reads each commit's parents from its raw object, by
   `read_commit_object`, which asks with `--no-replace-objects`, as tcfd's guards do, by
   `reword_refusals` of `git`, which the plan run and `git`'s `reword` both call over the same
   objects. The base is resolved once by `resolve_revision`, one run giving its commit and the full
   name of the ref it names, and `base_line` of `path@history@src/range.rs` takes the resolved name;
   each commit named is resolved by `commit_of`; a revision that names nothing is the refusal of an
   argument, exit 2; every later invocation takes the resolved hex ids or the resolved full name,
   and a name given to `--drop` is matched against `list_refs` first. With no
   merge base of the base and HEAD, the run is refused, exit 2, naming histories with no common
   commit and a shallow clone, told apart by `rev-parse --is-shallow-repository`, with
   `git fetch --unshallow` for the second. `backups` tells which commits of a backup ref no other
   ref holds by `commits_only_reached_by`. A failed git is exit 2, never an empty answer. Their
   outcomes and codes are the rows of the milestone's mapping table "Outcome to exit code", added to
   the table "Exit codes" of `path@cli@README.md`. Slice 1 checks no git version beyond the
   checker's floor of 2.36: none of its commands runs `merge_tree`.
6. **The installed text for the reword**, per `thread@history-commands@installed-text-names-history`:
   in `path@agent-skills@content/skills/review/SKILL.md`, the sentence that asks a repair of an
   older message "by a history edit of the branch", and the sentence on "the message of the branch's
   last commit, reworded with no uncommitted work in the tree", judged; and this root's
   `instructions@git-workflow` point 2, its reword procedure and its bar on history operations while
   uncommitted changes exist, point 2's citation of its head staying until step 7 creates the head
   it re-points to; each written under `skill@knowledge-architect-agent-configuration`,
   the installed source edited as `path@agent-skills@CLAUDE.md` says under "Editing an installed
   skill or agent"; then `cargo klarch install-agent-skills`.
7. **The harvest**, per the rows below, which also re-points this root's `instructions@git-workflow`
   point 2 to both heads of the split of `design@knowledge-architect@no-operation-loses-content`,
   in the commit that creates the new one.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. The write side adds no spawn of git.** No module but `invocation` names `std::process`:
  the search `design@git@git-is-asked-through-invocation` gives,
  `grep -rnE 'Command::new|process::' crates/git/src/`, matches `path@git@src/invocation.rs`
  alone after the slice, as before it; the `pub use` lines of `path@git@src/lib.rs` hold every item
  they held before, compared by a diff of those lines, and every existing caller builds unchanged.
  Mutation: a writing function of a new module that spawns `std::process::Command` itself, which
  the search reports.
- **C2. A commit whose tree, parents and message do not change keeps its id and its signature; a
  commit rewritten with a new parent differs from the old only in its `parent` line and in its
  dropped signature headers, which the run names; one reworded differs only in its message and its
  dropped signature headers.** Test over a scratch repository: a commit carrying an `encoding`
  header, a `gpgsig` header and a message with lines opening with `#` and trailing blank lines;
  mutation: write the commit through `commit-tree`, and, separately, keep the signature header.
- **C3. A tree written by `write_tree` equals the tree `git write-tree` writes for the same
  content**, nested directories, an executable file and a symbolic link included. Mutation: drop a
  level of the nested write.
- **C4. A ref move whose expected old value is stale fails and leaves the ref as it was; a create
  over an existing ref fails and leaves it as it was; a backup ref whose name exists takes the next
  free suffix `-<n>`.** Mutation: drop the old value.
- **C5. Every invocation this slice adds that writes an object, moves, creates or deletes a ref
  carries `-c gc.auto=0`.** Test: in a unit test of each writing module, the `Invocation` each writing
  function builds, read through the private function that returns it unrun and
  `Invocation::arguments`. Mutation: remove the option from one.
- **C6. `reword` without `--apply` writes nothing**: no ref moves, and the object count of
  `git count-objects -v` is unchanged. Its exit code is 0 where `--apply` would succeed and 1 where
  it would refuse. Mutation: the plan run calls `git`'s `reword`, which writes the new commits, and,
  separately, answers 0 where it would refuse.
- **C7. `reword --apply` replaces the messages it names and nothing else**: every rewritten commit
  keeps its tree, author, committer and dates; the tree at HEAD is unchanged; the backup ref holds the
  old head; the branch moved by compare-and-swap; the output names the backup ref and the undo
  command. Mutation: write each rewritten commit with a fresh committer date, and, separately,
  reword the commit after each one named.
- **C8 (P4). `reword --apply` with staged and unstaged changes leaves the index, the working tree and
  the output of `git status --porcelain=v2` byte-identical before and after**; the run reads no
  `git status`, and the test reads it with `--no-optional-locks`, since a plain one rewrites
  `.git/index` when its cached stat data is stale. Mutation: a reset of the index to HEAD after
  the move, and, separately, a `git checkout --force` of the branch after the move.
- **C9 (P7). In a project whose manifest pins another version, `klarch history` exits 2**, at the two
  dispatch sites a test runs: `klarch` itself, in the tests of step 3, and the setup snippet, which
  `a_project_written_by_init_rust_builds_and_checks` of `path@testing@tests/scaffold.rs` runs as the
  maintenance binary `init --rust` writes, a run of `history` that test gains at its end, after it
  sets the project's pin to another version; that test runs in the default suite
  while it takes at most 60 seconds on the owner's workstation, a threshold its comment states, so
  the step's commit reports its time after the change, and a time past the threshold goes to the
  owner as the comment says; `path@xtask@examples/setup_snippet.rs` only includes the
  snippet so that it compiles, and runs it in no test. The third, the example in
  `path@cli@src/lib.rs`, is a `no_run` doctest, compiled and never run. Mutation: hand `history` to
  `cli::history` before the refusals in every case.
- **C10. In a repository with no manifest, `klarch history list-large-paths --base <rev>` runs and
  exits 0 over a range that adds a blob above the size, while `klarch check` there is refused as
  today; a binary built from another checkout running `klarch history` there exits 2, the
  comparison made over the repository's top level; outside any repository, `klarch history` exits
  2.** Mutation: skip the build-origin refusal where no manifest is found.
- **C11. The base**: `--base` overrides `[history] base`; with neither, or with no manifest and no
  `--base`, the run exits 2 and names both repairs; a manifest holding `[history]` passes phase 1
  with no extension claiming it, and `Manifest::history_base` answers its value; a manifest that
  cannot be read refuses `klarch history`, exit 2. Mutation: read the table into `tables`.
- **C12 (P5). The plan prints the base, and, where the base is a remote-tracking ref, when that ref
  last moved, read from its reflog, or that its reflog holds no entry.** Mutation: read the date of
  the reflog's oldest entry, and, separately, omit the line where the reflog holds no entry.
- **C13. `backups` without `--apply` lists every backup ref, marking each that holds a commit no
  other ref holds, prints what `--older-than` and `--drop` select, and moves no ref; with `--apply`,
  `--older-than <n>d` drops exactly the backup refs older than n days whose commits another ref
  holds, and keeps the others, `--drop` drops exactly the refs it names whose commits another ref
  holds; `--drop` naming a backup ref that holds a commit no other ref holds is refused, exit 1,
  nothing dropped, naming the ref and the commit (D4); a name that is no backup ref is refused,
  exit 2, nothing dropped; another backup ref holds nothing for the test, so two backup refs of the
  same commits, which no other ref holds, are both kept; no other command drops one; a ref under
  the prefix that is a symbolic ref or whose object is no commit is no backup ref, listed apart,
  never selected and refused by `--drop`, exit 2, nothing dropped, and a commit a grafts line
  alone makes reachable is held by no ref, per the adversarial review of step 5.** Mutation:
  drop by age with no check of the other refs; separately, `--drop` with no check of the other refs;
  separately, the backup refs counted among the holders.
- **C14. `list-large-paths` reports each blob the range adds at or above the size, each path it is
  added under with the commits that introduce it there, and whether each path is alive at HEAD,
  HEAD's tree holding a file at that path, or dead, and writes nothing**; it exits 1 where it finds
  none. A blob added as `big1`, copied to `big2`, then `big1` deleted, is reported under both paths,
  `big1` dead. Mutation: list the blobs of every commit HEAD reaches rather than the range's;
  separately, read alive as the blob itself in HEAD's tree; separately, read the blobs by
  `rev-list --objects`, which names `big2` alone.
- **C15. Every rewrite refuses a range holding a merge commit, and refuses a detached HEAD and a
  HEAD that is a symbolic ref to a ref outside `refs/heads/`, naming it, per the adversarial review
  of step 5**, each
  exit 1 in the plan run, and `--apply` then writes nothing; the merge refusal holds where
  `git replace --graft` makes the merge look single-parent, since `read_commit_object` asks with
  `--no-replace-objects`, and where a `.git/info/grafts` line does, since the parents are read from
  the raw object; the other refusals of tcfd's guards, in
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/guards.py`,
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/list_large_paths/guards.py` and, for
  slice 3, `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/split_by_path/guards.py`, are
  kept or dropped in the inventory, each with its reason and, where kept, a test. Mutation: drop
  `--no-replace-objects` from `read_commit_object`, which the replace test sees as a merge accepted;
  separately, read the parents from `commits_with_parents`, which the grafts test sees as a merge
  accepted; separately, read a detached HEAD as a branch.
- **C16 (P6). Each tcfd trap a decision of this slice leans on is measured again on the git of the
  machine the slice runs on, the measurement with the design head it serves, with the command
  that takes it again**, per rule 5 of "How the work is done". Its instrument is that command,
  written beside the measurement; it is refuted where the
  measurement differs from tcfd's statement, and the decision that leans on the trap is then argued
  again before the step that builds it.
- **C17. The installed text and this root name the command**: `cargo klarch check` passes, and a
  search of this root's `CLAUDE.md` and of every installed copy under `.claude` for the reword
  procedure by `filter-branch` returns nothing; before step 6, the root's `CLAUDE.md` holds it,
  which the same search shows, so the search discriminates.
- **C18. `reword` refuses a message holding a NUL byte**, exit 1 in the plan run, naming the
  commit, and `--apply` then writes nothing; the refusal is `git`'s own check, `check_message`,
  which the plan run calls, writing nothing, and `reword` calls before `hash-object` runs, so it
  holds below git 2.40, where `hash-object` writes such a message. Mutation: drop the check from
  `check_message`, which the plan run's test sees as exit 0, and the `--apply` test sees as git's
  fsck message on a git of 2.40 or newer in place of the check's.
- **C19. `reword` refuses a named commit whose new message equals its message, an empty new
  message, and a target whose `encoding` header is not UTF-8**, each exit 1 in the plan run, naming
  the commit, and `--apply` then writes nothing. Mutation: drop each refusal in turn.
- **C20. Every history command refuses while `GIT_INDEX_FILE` is set**, exit 2, before it runs git,
  nothing written. Mutation: drop the refusal for `list-large-paths`.
- **C21. With no merge base of the base and HEAD, `reword` and `list-large-paths` exit 2**, naming
  both causes, and, in a shallow clone, `git fetch --unshallow`. Test: a clone `--depth 2` of a
  branch of three commits. Mutation: read the absent merge base as an empty range.

## Fixtures

Scratch repositories built by each test with git, as `git`'s tests build them; the mock project
with a manifest pinning another version, in `path@testing@tests/`, in the vocabulary the testing
crate has. A history shape of tcfd's fixtures, where a test of this slice needs one, is rebuilt in
the history crate's tests from its description, never copied, per rule 4 of "How the work is done".

## Audit subjects

- tcfd at the reference: `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/reword/`, `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/list_large_paths/`,
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/` (`commit_object.py`, `gitcmd.py`, `guards.py`, `backup.py`, `range.py`,
  `verify.py`, `verdict.py`), their tests under `path@elsewhere@triocfd/tools/triocfd-cli/tests/reword/`, `path@elsewhere@triocfd/tools/triocfd-cli/tests/list_large_paths/` and
  `path@elsewhere@triocfd/tools/triocfd-cli/tests/common/`, and `path@elsewhere@triocfd/tools/triocfd-cli/docs/design/history.md`.
- `path@git@src/`, each module whole, `path@git@src/lib.rs`, `path@git@CLAUDE.md`,
  `path@git@README.md`, `register@git@design`, `register@git@rejected`.
- `path@cli@src/main.rs`, `path@cli@src/lib.rs`, `path@cli@src/cli/mod.rs`,
  `path@agent-skills@snippets/xtask-main.rs`, `path@model@src/manifest.rs`, `path@cli@README.md`.
- `design@git@git-is-asked-through-invocation`, `design@git@operations-in-modules-by-domain` and
  `design@git@index-file-variable-kept`, as the worktree spec's harvest left them.
- Every decision of the milestone's table "The decisions the work rewrites".

## Fails alone on

- A commit written by `reword` whose id or bytes differ from what C2 states.
- `klarch history` refused where no manifest is found, or run where one pins another version.

## Premises that expire

- **The installed review skill's sentences on an older message and on the last message** are
  rewritten here, and the fold's sentences by slice 2; until slice 2 lands, `primer@branch-commits`
  and this root's point 2 still name the fold by hand. Guard: slice 2's step 6 and its claim C10.

## What is already decided

The decisions the slice's harvest rewrites are every row of the milestone's table "The decisions
the work rewrites". The heads the slice's work or its harvest touches without reversing or rewriting
them, drawn from `cargo klarch show` on each decision that table rewrites and from a grep of each
changed wording over the design homes, and, for the heads and principles that list the crates of
the workspace, from those the worktree spec's harvest gave `worktree-pool` as a new crate, listed in
the message of its harvest commit:

- `design@knowledge-architect@one-program-for-the-tools`: "The refusals a binary owes before any
  command" are made where a manifest is found, and, where none is, the build-origin refusal alone.
- `design@knowledge-architect@cli-crate`: the history crate joins the crates that contribute a
  command.
- `rejected@knowledge-architect@gates-command-of-the-checker`: its reason restates "any command but
  `init`".
- `design@transcript@transcript-runs-whatever-the-declared-harness`, whose statement the search
  read beside the dispatch, in the head it was split from: that `transcript` runs after the version
  refusal stays true, and is read again at the harvest.
- `design@check@one-command-judges-messages-after-the-commit`: its "a finding in the newest commit's
  message is repaired by `git commit --amend`" is read against `reword` with a dirty tree, which
  repairs it where a project bars the amend, as the closed failing-message issue recorded.
- `design@knowledge-architect@a-copy-of-the-writer-per-crate` and
  `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`: each names its crates in
  its statement, and each gains the history crate, the first on the argument of the milestone's
  decided design for the crate, `argument@history-commands@arg-63`, its copy the fifth and its
  count of sites from four to five, its `**Relies on:**` list gaining the history crate's head
  (`argument@history-commands@arg-73`).
- `design@agent-skills@component-cut-grounds`: its list of the crates that hold the writer's copy
  gains the history crate.
- `design@git@operations-in-modules-by-domain`: its list of domains gains the objects, the refs and
  the rewrites, each a module, a member its argument covers (`argument@history-commands@arg-71`).
- `design@knowledge-architect@checker-asks-git-through-the-crate`: the history crate joins the
  crates whose library code asks git through `git` alone, another case of
  `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`, which
  records that the head argues no reason for `transcript` and `worktree-pool` either.
- `design@cli@the-commands-are-a-library-module`: its command list gains `history`.
- `design@knowledge-architect@pool-component`: its rival names the rewrite of a branch's history
  "that `milestone@plans@history-commands` plans"; the sentence names the history crate's head
  instead, once the harvest has written it.
- `design@knowledge-architect@version-lockstep`: "the planned history crate" names a crate that
  exists once the slice lands.
- `design@knowledge-architect@partial-publish-rerun`: its order of publication gains `git` before
  the history crate.
- `design@knowledge-architect@api-facade` and
  `design@knowledge-architect@facade-role-modules-per-kind-of-use`: their lists of crates gain the
  history crate, which re-exports at its root, as the crates no extension is written against do.
- `design@check@checker-directories-are-compiled-in`: its list of the Components a binary's source
  spans gains the history crate.
- `principle@exit-code-ladder`, `principle@a-refusal-by-arguments-writes-nothing`,
  `principle@one-question-one-command`, `principle@an-operation-in-git-s-terms-is-the-library-s`
  and `principle@nothing-of-a-project-is-compiled-in`: each `**Constrains:**` list gains `history`,
  as it gained `worktree-pool`. `principle@failed-git-or-cargo-is-an-error` names `git`,
  `cargo-reader`, `model`, `check`, `query` and `create`, and neither `transcript` nor
  `worktree-pool`; the history crate does not join it, as the milestone's decided design for the
  crate says, and its rule that a failed git is exit 2 lands in the head of its command set.
- `design@git@index-file-variable-kept`: its members gain every history command, a member its rule
  admits, as the milestone's decided design of the replay says.
- `design@check@checker-source-literals-are-data`: its `find` command, which lists the checker's
  source, gains the history crate's directory.
- `issue@git@arguments-reach-git-unchecked`, `issue@git@tools-run-git-past-the-wrapper`,
  `issue@git@rev-parse-answers-none-for-every-git-failure` and
  `issue@git@a-shallow-clone-shortens-the-range-commits-judges`, each answered for the history
  commands by the milestone's decided design for `thread@history-commands@git-write-side`.

[The design audit's search](search/design-audit-1.txt)

## Decided design

### The write side sits in three new modules by domain, its reads in the existing ones, and `Invocation::run` stays the one place that spawns git

From `thread@history-commands@git-module-split`. The split the thread asked for landed on the main
branch with the worktree spec: `Invocation` and what the operations share in
`path@git@src/invocation.rs`, per `design@git@git-is-asked-through-invocation`, and the operations
in modules by domain, per `design@git@operations-in-modules-by-domain`. The write side follows
that head: the objects, the refs and the rewrites are three domains, each a new module, and each
read the history commands need sits in the existing module of its domain, as the mapping table
below gives them. No function leaves `Invocation::run` as the one place that spawns git and sets
its environment, which C1 shows. The design audit may name the modules otherwise, or cut them
otherwise by the module guidelines of `design@agent-skills@module-split-guidelines`, and the
slice's commit says why (`argument@history-commands@arg-71`).

- Modules by domain. Rival: one module for the whole write side, its reads included. Defeating
  fact: `design@git@operations-in-modules-by-domain` places the reads of history in
  `path@git@src/history.rs` and the questions about a repository in
  `path@git@src/repository.rs`; `merge_base` and `added_blobs` read history and `top_level` is a
  question about a repository, so a write-side module holding them would put an operation outside
  the module of its domain.
- Three new modules. Rival: one new module for the objects, the refs and the rewrites. Defeating
  fact: each is read against its own reference, the raw format of a commit object and its
  signature headers, the compare-and-swap of `update-ref` and the reflog, and the replay composed
  of both with `merge-tree` and `read-tree`, so one module would hold three references, the first
  signal of the module guidelines.
- The head's successor. The plan's planned split of the old head into a head that every git process
  is an `Invocation` is not written: `design@git@git-is-asked-through-invocation` already states
  it.

### `history` is handed to `cli::history` once `cli::locate_typed` finds no manifest of the repository, at the three dispatch sites

From `thread@history-commands@history-dispatch-without-manifest`. At each dispatch site,
`cli::locate_typed` runs first. Where it answers `NotFound`, or a manifest whose root lies above
the top level of the git work tree the working directory is in, another repository's, as the
milestone's decided design of the dispatch says, the match hands `Command::History` to
`cli::history`, which refuses a build from another checkout over the top level of the repository
the working directory is in, refuses with no repository, and then runs the history crate; which of
the two holds is `cli::history_without_manifest`, a guard of the match, which answers so also while
`GIT_INDEX_FILE` is set, asking git nothing, since `cli::history` refuses the variable before git
runs; where a manifest at or below the top level is found, `history` goes through the refusals and
`cli::run` like every other command;
where the manifest or the working directory cannot be read, the run is refused, exit 2. Where the
manifest is found, `cli` reads `[history] base`, through `Manifest::history_base`, and builds the
hook's adapter, from slice 2, from it.

- The three sites. Rival: `path@cli@src/main.rs` alone. Defeating fact: the setup snippet and the
  example are binaries that flatten the same command enum, per
  `design@cli@the-commands-are-a-library-module`, and each hands `init` to `cli::init` before
  `locate` today, so a `history` handed over in `main.rs` alone would be refused with no manifest in
  every other binary.
- The typed error of `Manifest::find_typed`. Rival: a check for the manifest file before `locate`.
  Defeating fact: `Manifest::find` already walks up to the nearest manifest, and a second walk at
  each of three sites could disagree with it.
- The typed forms beside `Manifest::find` and `cli::locate`. Rival: the two changed to answer
  `FindError`. Defeating fact: every extension binary writes `cli::locate().and_then(...)` with a
  closure answering a `String` error, so the change breaks its build, while the typed forms cost
  two functions and break nothing (`argument@history-commands@arg-66`).
- `cli::history`, over each dispatch site calling the history crate. Defeating fact: as with
  `cli::init`, the refusal and the call sit once in `cli`, and a binary needs no dependency on the
  history crate, the setup snippet included (`argument@history-commands@arg-65`).

### `reword`, `backups` and `list-large-paths`

From `thread@history-commands@taken-in-history-tasks`, under the milestone's decided design for
every command:

- `reword` replaces the message of the commits it names, by `git`'s `reword`; it admits a dirty
  tree, per `thread@history-commands@reword-with-dirty-tree`; its check is the tree at HEAD
  unchanged, every rewritten commit keeping its tree, authors and dates, and every commit it did not
  name keeping its message; it adapts tcfd's `reword` as step 5 states, D5 of the milestone.
- `backups` moves no ref without `--apply`, and selects and drops as the milestone's decided design
  for `thread@history-commands@old-head-kept` says, with `--older-than <n>d` and `--drop <ref>`,
  `--drop` refusing a backup ref that holds a commit no other ref holds, the default D4; it takes no
  `--base`.
- `list-large-paths` reads the range and needs none of the rewriting refusals, and no `--apply`;
  `added_blobs` reads it with `--first-parent --diff-merges=first-parent`, so a merge in the range
  is answered with no refusal.

## Mapping tables

The new items of `git` and their modules, total over the items New names of the milestone gives
slice 1; an illustration the design audit may adjust, per the decided design above:

| items | module |
| --- | --- |
| `ObjectId`, `ObjectKind`, `TreeEntry`, `CommitObject`, `TreeChange`, `read_commit_object`, `write_commit_object`, `read_tree_entries`, `make_tree`, `write_tree` | `path@git@src/objects.rs`, new |
| `move_ref`, `create_ref`, `create_unique_ref`, `delete_ref`, `list_refs`, `ListedRef`, `current_branch`, `ref_last_moved`, `full_ref_name`, `noted_objects` | `path@git@src/refs.rs`, new |
| `check_message`, `MessageError`, `reword_refusals`, `reword`, `RewordError`, `Rewritten` | `path@git@src/rewrite.rs`, new; slice 2 adds `fold`, `replay`, `merge_tree` and `update_worktree` |
| `merge_base`, `added_blobs`, `AddedBlob`, `AddedPath`, `commits_with_parents`, `commits_only_reached_by` | `path@git@src/history.rs` |
| `top_level`, `is_shallow`, `resolve_revision`, `Resolved` | `path@git@src/repository.rs`; slice 2 adds `version` and `worktree_clean` |
| `Invocation::arguments`, `#[cfg(test)] pub(crate)` | `path@git@src/invocation.rs` |

The outcomes of `reword`, `backups` and `list-large-paths`: the milestone's table "Outcome to exit
code".

## Losing alternatives

- One module for the whole write side, its reads included; one new module for the objects, the
  refs and the rewrites: lost to `thread@history-commands@git-module-split`, under
  `design@git@operations-in-modules-by-domain`, for the reasons in the decided design.
- A split of `git`'s source of this slice's own design, and a head of its own that every git process
  is an `Invocation`: superseded by the worktree spec's split and its head
  `design@git@git-is-asked-through-invocation`, landed on the main branch.
- `history` handed over in `main.rs` alone; a check for the manifest file before `locate`;
  `Manifest::find` and `cli::locate` changed in place; each dispatch site calling the history crate
  itself: lost to `thread@history-commands@history-dispatch-without-manifest`.

## Harvest

At the slice's landing, in its harvest commit, under `skill@knowledge-architect-decision-recording`:

| what | thread | home | mapping |
| --- | --- | --- | --- |
| the history crate's copy of the writer, and its typed commands | `thread@history-commands@history-names` | the history crate added to the lists of `design@knowledge-architect@a-copy-of-the-writer-per-crate`, its fifth copy and its count of sites from four to five, citing the history crate's head among the heads that keep a crate off the checks, with the argument of `argument@history-commands@arg-63` and `argument@history-commands@arg-73`, and of `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`; the list of `design@agent-skills@component-cut-grounds` | unchanged slugs |
| every history command refusing `GIT_INDEX_FILE` | `thread@history-commands@replay-mechanism` | `design@git@index-file-variable-kept`, gaining the history commands among the members of its rule, with their reason, the refusal the history crate's | unchanged slug |
| what the history crate is for, argued over each default criterion of a Component, per `skill@knowledge-architect-component-creation@component-criteria` | `thread@history-commands@history-names` | a head in `register@knowledge-architect@design`, `path@knowledge-architect@docs/design/components.md`; the head names the crate's dependency on `git`, and the rule that it depends on nothing else of the workspace, nothing of the checks among it, since it builds and runs without the model (`argument@history-commands@arg-63`), is a head of the history crate's own design home, by point 4 of `skill@knowledge-architect-decision-recording@owning-component`, as `design@worktree-pool@pool-depends-on-git-alone` states it of the pool; the head for what the crate is for cites `rejected@knowledge-architect@pool-shared-with-the-history-tasks` among the rivals it covers; `design@knowledge-architect@pool-component`'s rival re-pointed from the milestone to that head; `rewrite` as the name and the queries hosted in `query` judged for `register@knowledge-architect@rejected` | `#history-names → history-crate` |
| the command set of the port, `list-large-paths`, `reword` and `backups` among them, the refusal of a range holding a merge commit, read from the raw objects, the refusal where no merge base exists, and a failed git as exit 2, never an empty answer | `thread@history-commands@taken-in-history-tasks` | a head in the history crate's design home naming the commands and the refusal, which slices 2 and 3 extend; the commands' outcomes in the table "Exit codes" of `path@cli@README.md` | `#taken-in-history-tasks → <slug>` |
| `history` runs where no manifest is found, refused there as `init` is, and like any command where one is | `thread@history-commands@history-in-klarch` | the rewrites of `design@check@installed-binary-version-check`, `design@check@a-foreign-build-is-refused`, `design@knowledge-architect@build-or-test-tools-outside-klarch`; the second exception of `design@agent-skills@pinned-binary-runs-inside-the-project`, recorded on the head's argument, the owner's approval in round 7 in the harvest commit | `#history-in-klarch →` those slugs, unchanged |
| the dispatch sites | `thread@history-commands@history-dispatch-without-manifest` | the rewrite of `design@cli@init-is-handed-over-before-a-project-is-located`, split on the main branch from `design@cli@the-commands-are-a-library-module`, which gains `history` through `cli::history`, with the typed forms of the locate step; `history` added to the command list of `design@cli@the-commands-are-a-library-module`; the changed signatures and a call of the history crate at each site judged for `register@cli@rejected` | `#history-dispatch-without-manifest → init-is-handed-over-before-a-project-is-located` |
| the write side's modules by domain, one owner of the process | `thread@history-commands@git-module-split` | `design@git@operations-in-modules-by-domain`, whose list of domains gains the objects, the refs and the rewrites, with `argument@history-commands@arg-71`; `design@git@git-is-asked-through-invocation` read again, its search still matching `path@git@src/invocation.rs` alone, per C1; `design@knowledge-architect@checker-asks-git-through-the-crate`, which gains the history crate; one module for the whole write side judged for `register@git@rejected` | `#git-module-split → operations-in-modules-by-domain` |
| `history` among the dependents of `git`, the write side, the pointer to the milestone removed, and why the dependents are not "many new dependencies" | `thread@history-commands@git-write-side` | the rewrite of `design@knowledge-architect@git-crate`, per the milestone's table | unchanged slug |
| the raw commit object with its signature headers dropped, a message holding a NUL byte refused on every git version, the trees without an index, the compare-and-swap move, the must-not-exist create and the suffix, the reword as one function of `git`, `gc.auto=0` on writes | `thread@history-commands@git-write-side` | heads in `register@git@design`, cut by the test of one decision per head; the temporary index, (a), and the history crate composing the reword from primitives, judged for `register@git@rejected`; the fallback (a′), where it is not built, recorded in `register@git@rejected` with the owner's argument that `git` has no reason to assume every call runs inside a pre-commit hook (`argument@history-commands@arg-17`), so that it outlives the milestone | the slugs the harvest writes |
| the base key | `thread@history-commands@range-and-base` | a head in `register@history@design`, the key's grammar cited from `register@model@design`, where the manifest's built-in tables are decided; the always-required base and `origin/HEAD` judged for the history crate's rejected home | `#range-and-base → <slug>` |
| the backup ref and `backups`, its drop by age limited to backups another ref holds | `thread@history-commands@old-head-kept` | a head in the history crate's design home; reliance on the remote, and the drop of every backup ref older than an age, judged for its rejected home | `#old-head-kept → <slug>` |
| the plan by default and `--apply`, a plan run writing objects and no ref | `thread@history-commands@report-before-apply` | a head in the history crate's design home; apply by default judged for its rejected home | `#report-before-apply → <slug>` |
| the output, concise text with no colour | `thread@history-commands@history-output-shape`, absorbed by `thread@history-commands@report-before-apply` | a head in the history crate's design home, apart from the plan's, since its nearest rival, JSON, differs; JSON output judged for its rejected home | `#history-output-shape → <slug>` |
| `reword` with a dirty tree, and the argument of the clean-tree rule | `thread@history-commands@reword-with-dirty-tree` | the split of `design@knowledge-architect@no-operation-loses-content` into it and `design@knowledge-architect@history-edited-only-with-a-clean-tree`, which states the argument and the case of a history edit that changes no tree; a dirty tree admitted for every history edit judged for `register@knowledge-architect@rejected`; `issue@knowledge-architect@a-session-cannot-discard-its-own-draft-by-a-restore` repaired; this root's `instructions@git-workflow` point 2 re-pointed to both heads. The decision that the installed review skill admits a reword with a dirty tree, a decision about the published workflow, goes to `register@agent-skills@design`, per this root's knowledge table, citing the new head | `#reword-with-dirty-tree → history-edited-only-with-a-clean-tree` |
| the installed sentences on the reword | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 6 | none |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | `thread@history-commands@history-names` | its rewrite | unchanged slug |
| the touched heads above | none | each brought to the rules before the change that touches it; then each gains the history crate, or the member its item names, at this harvest, the principles' `**Constrains:**` lists included | unchanged slugs |
| P4, P5, P7 and P6 for this slice | | claims C8, C12, C9, C16, reported in the harvest commit | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the harvest commit's message | none |

The harvest also judges `issue@testing@binary-rs-is-past-one-read` by step 3.
