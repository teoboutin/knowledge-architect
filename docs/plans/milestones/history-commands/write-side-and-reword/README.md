# Slice 1: the write side of `git`, the history crate, and `reword`

The spec of the first slice of `milestone@plans@history-commands`. Read the milestone's
`README.md` first: its names, its rules of "How the work is done" and its decided design bind this
slice. The threads only this slice uses are in [deliberation](deliberation.md).

## Builds

In this order, each step a commit or more of its own:

1. **The split of `git.rs`, moves alone**, per
   `thread@history-commands@git-module-split`. Where the worktree spec's step 1 has landed on
   the main branch when this slice starts, this step is done, and step 2 adds a module to that
   split. Otherwise this step is that spec's step 1, as that spec writes it: `Invocation`, `git`,
   `REPOSITORY_VARIABLES`, `run`, and the decoders and path spellings the operations share in one
   module, `path@git@src/invocation.rs`; the existing operations, each with its tests, in modules
   by domain, as its mapping table "The items of git.rs and their modules" illustrates;
   `path@git@src/lib.rs` re-exporting the same items. Each moving commit builds and passes the
   gates before it is pushed, per `design@agent-skills@move-lands-in-move-only-commits`. Then the
   prose of the tree is searched for `git.rs` and `git.rs`, matching across a line
   break, and each site re-pointed in a commit of its own, the texts of the milestone's table for
   `git-is-asked-through-one-module` among them. The slice's commit says that it carried
   out the worktree spec's step 1, so that spec's design audit finds it done.
2. **The write side of `git`**, in a module of its own, per `thread@history-commands@git-write-side`:
   the raw commit-object reader and writer, the tree reader by `cat-file --batch` and the tree
   writer by `mktree`, the compare-and-swap ref move, the must-not-exist ref create, and `gc.auto=0`
   on every writing invocation, each an `Invocation` run by `Invocation::run`, each public through
   `path@git@src/lib.rs` with its errors documented.
3. **The tests of `history`'s dispatch get a file of their own** under
   `path@testing@tests/`, beside `path@testing@tests/binary.rs`, as `transcript`'s were, per
   `issue@testing@binary-rs-is-past-one-read`; the slice's commit argues the rest of that issue, a
   split of the file by command or none.
4. **The crate `knowledge-architect-history`**, in `planned@knowledge-architect@crates/history/`,
   declared a Component in `path@knowledge-architect@knowledge-architect.toml` and a member of the
   workspace, with its README, CLAUDE.md, CRATES-IO.md, CHANGELOG.md and the register homes a
   Component carries, created with `cargo klarch new-component`; it depends on `git` alone. Its
   typed API holds the range, the base, the plan, the verification, the backup ref and the install
   of a rewrite, shared by every command, and `reword`, `backups` and `list-large-paths`. It prints
   through a copy of the writer, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`.
   The binary links it: the three hand lists of `path@cli@src/main.rs`, per
   `issue@cli@the-linked-libraries-are-listed-by-hand`, the `cargo clean -p` line the test of a
   foreign build in `path@testing@tests/binary.rs` asserts, `path@cli@tests/public_paths.rs`, the
   crate comment of `path@cli@src/lib.rs` and `path@cli@README.md`; the release's two crate lists in
   `path@knowledge-architect@.github/workflows/release.yml`, and `path@xtask@tests/workflows.rs`.
5. **`klarch history`**, declared in `planned@cli@src/cli/history.rs`, a submodule of
   `path@cli@src/cli/mod.rs` as `path@cli@src/cli/transcript.rs` is, and dispatched before
   `cli::locate` where no manifest is found, at the three dispatch sites, per
   `thread@history-commands@history-dispatch-without-manifest`; the texts of the milestone's
   table for `design@check@installed-binary-version-check` and
   `design@cli@the-commands-are-a-library-module` repaired in the same step.
6. **The manifest key `[history] base`**, a built-in table of `Declared` in
   `path@model@src/manifest.rs`, with its accessor, read by `cli` and passed to the typed API, per
   `thread@history-commands@range-and-base`.
7. **`reword`**, the same-tree replay, admitting a dirty tree, per
   `thread@history-commands@reword-with-dirty-tree`; **`backups`**; **`list-large-paths`**. Their
   arguments follow tcfd's commands of the same names, adapted at the design audit and argued in the
   inventory, rule 3 of "How the work is done".
8. **The installed text for the reword**, per `thread@history-commands@installed-text-names-history`:
   the review skill's sentence in `path@agent-skills@content/skills/review/SKILL.md` that asks a
   repair of an older message "by a history edit of the branch", and this root's
   `instructions@git-workflow` point 2, its reword procedure and its bar on history operations while
   uncommitted changes exist, each written under `skill@knowledge-architect-agent-configuration`;
   then `cargo klarch install-agent-skills`.
9. **The harvest**, per the row below, and the closure of
   `issue@check@a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`.

## Claims

Each with the test that could refute it; each test is shown to fail against a wrong implementation
by `cargo x mutate`, the mutation named in the commit.

- **C1. The split moves and changes nothing.** The public items of `git` are the same set, shown by
  `path@cli@tests/public_paths.rs` and every caller building unchanged; every test of the crate
  passes, moved with its function; no module but the one holding `Invocation` spawns git, shown by a
  search for `Command::new` in the crate's source.
- **C2. A commit rewritten with its tree and parents unchanged keeps its id, and one rewritten with a
  new parent differs from the old only in its `parent` line.** Test over a scratch repository: a
  commit carrying an `encoding` header, a signature header and a message with lines opening with
  `#` and trailing blank lines; mutation: write the commit through `commit-tree`.
- **C3. A tree written by `mktree` equals the tree `git write-tree` writes for the same content**,
  nested directories, an executable file and a symbolic link included. Mutation: drop a level of the
  nested write.
- **C4. A ref move whose expected old value is stale fails and leaves the ref as it was; a create
  over an existing ref fails and leaves it as it was.** Mutation: drop the old value.
- **C5. Every invocation that writes an object or moves a ref carries `-c gc.auto=0`.** Test: each
  writing function's invocation, read through the crate's test access to it. Mutation: remove the
  option from one.
- **C6. `reword` without `--apply` writes nothing**: no ref moves, and the object count of
  `git count-objects -v` is unchanged. Its exit code is 0 where `--apply` would succeed and 1 where
  it would refuse.
- **C7. `reword --apply` replaces the messages it names and nothing else**: every rewritten commit
  keeps its tree, author, committer and dates; the tree at HEAD is unchanged; the backup ref holds the
  old head; the branch moved by compare-and-swap; the output names the backup ref and the undo
  command.
- **C8 (P4). `reword --apply` with staged and unstaged changes leaves the index, the working tree and
  the output of `git status --porcelain=v2` byte-identical before and after.** Mutation: a reset of
  the index after the move.
- **C9 (P7). In a project whose manifest pins another version, `klarch history` exits 2**, at each
  of the three dispatch sites that a test builds: `klarch` itself, and the setup snippet compiled by
  `path@xtask@examples/setup_snippet.rs`. Mutation: dispatch `history` before `locate` in every case.
- **C10. In a repository with no manifest, `klarch history list-large-paths --base <rev>` runs and
  exits 0, while `klarch check` there is refused as today.**
- **C11. The base**: `--base` overrides `[history] base`; with neither, or with no manifest and no
  `--base`, the run exits 2 and names both repairs; a manifest holding `[history]` passes phase 1
  with no extension claiming it. Mutation: read the table into `tables`.
- **C12 (P5). The plan prints the base, and, where the base is a remote-tracking ref, the date it
  was last fetched.**
- **C13. `backups` lists every backup ref, and with an age drops exactly those older than it**; no
  other command drops one.
- **C14. `list-large-paths` reports each blob the range adds above the size its caller gives, with
  whether its path is alive or dead at HEAD, and writes nothing.**
- **C15. Every rewrite refuses a range holding a merge commit and a detached HEAD**, exit 1 in the
  plan run, and `--apply` then writes nothing; the other refusals of tcfd's guards are kept or
  dropped in the inventory, each with its reason and, where kept, a test.
- **C16 (P6). Each tcfd trap a decision of this slice leans on is measured again on this machine's
  git, in a grounding file of the history crate**, named by the decision that cites it.
- **C17. The installed text names the command**: `cargo klarch check` passes, and a search of the
  installed copies for the reword procedure by `filter-branch` returns nothing.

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
- `git.rs`, `path@git@src/lib.rs`, `path@git@CLAUDE.md`, `register@git@design`,
  `register@git@rejected`.
- `path@cli@src/main.rs`, `path@cli@src/lib.rs`, `path@cli@src/cli/mod.rs`,
  `path@agent-skills@snippets/xtask-main.rs`, `path@model@src/manifest.rs`.
- The worktree spec, its step 1 and its table for `git-is-asked-through-one-module`.
- Every decision of the milestone's table "The decisions the work rewrites".

## Fails alone on

- A commit rewritten with the same tree whose id or bytes differ from what C2 states.
- `klarch history` refused where no manifest is found, or run where one pins another version.

## Premises that expire

- **The split of `git.rs` is carried out by whichever of this slice and the worktree spec's work
  starts first.** The other finds it landed at its design audit, and adds its module to it. Guard:
  the design audit of each.
- **The installed review skill's sentence on an older message** is rewritten here, and the fold's
  sentences by slice 2; until slice 2 lands, `primer@branch-commits` and this root's point 2 still
  name the fold by hand.

## What is already decided

The decisions the slice's harvest rewrites are the milestone's table "The decisions the work
rewrites", every row but those of slice 2. The heads the slice's work or its harvest touches
without reversing or rewriting them, drawn from `cargo klarch show` on each decision that table
rewrites and from a grep of each changed wording over the design homes:

- `design@knowledge-architect@one-program-for-the-tools`: "The refusals a binary owes before any
  command" are made where a manifest is found.
- `design@knowledge-architect@cli-crate`: the history crate joins the crates that contribute a
  command.
- `rejected@knowledge-architect@gates-command-of-the-checker`: its reason restates "any command but
  `init`".
- `design@transcript@transcript-command-reads-any-project`, which the search read beside the
  dispatch: its statement that `transcript` runs after the version refusal stays true, and is read
  again at the harvest.

## Decided design

### `git.rs` is split, and `Invocation::run` stays the one place that spawns git

From `thread@history-commands@git-module-split`. The split is the worktree spec's, unchanged:
`Invocation` and what the operations share in one module, the operations by domain, the write side
of `thread@history-commands@git-write-side` in a module of its own. No function leaves
`Invocation::run` as the one place that spawns git and sets its environment.
`git-is-asked-through-one-module` is rewritten to name that owner, not "the one module".

- The split. Rival: the write side added to `git.rs` as it stands. Defeating fact: the file is
  already past one read, refused at 38262 tokens, so "auditable in one read" holds of no module
  today, and after this work its reads change with the checker and its writes with the history
  crate, two parts that change apart.
- The worktree spec's split, over a split of this slice's own: one split of one file by two plan
  documents would be two designs of one module; the worktree spec's thread was approved by the
  owner in its own discussion, and keeps `Invocation` as the one owner this thread asks for. The
  module the worktree spec names `history`, for `rev-list` and the other reads of history, may be
  named otherwise, as that spec's table admits, since the history crate takes the same word.

### `history` is dispatched before `locate` at the three dispatch sites

From `thread@history-commands@history-dispatch-without-manifest`. At each dispatch site, the
match hands `Command::History` to the history crate before `cli::locate` only where no manifest is
found; where one is found, it goes through the refusals and `cli::run` like every other command.
Where the manifest is found, `cli` reads `[history] base` and the hook's adapter, from slice 2, from
it.

- The three sites. Rival: `path@cli@src/main.rs` alone. Defeating fact: the setup snippet and the
  example are binaries that flatten the same command enum, per
  `design@cli@the-commands-are-a-library-module`, and each hands `init` to `cli::init` before
  `locate` today, so a `history` dispatched in `main.rs` alone would be refused with no manifest in
  every other binary.

### `reword`, `backups` and `list-large-paths`

From `thread@history-commands@taken-in-history-tasks`, under the milestone's decided design for
every command:

- `reword` replaces the message of the commits it names, by the same-tree replay; it admits a dirty
  tree, per `thread@history-commands@reword-with-dirty-tree`; its check is the tree at HEAD
  unchanged, every rewritten commit keeping its tree, authors and dates, and every commit it did not
  name keeping its message.
- `backups` and `list-large-paths` move no ref; `list-large-paths` reads the range and needs none of
  the rewriting refusals, and no `--apply`.

## Mapping tables

The items of `git.rs` and their modules: the worktree spec's table "The items of git.rs
and their modules", plus one module for the write side.

## Losing alternatives

- The write side added to `git.rs` without a split: lost to
  `thread@history-commands@git-module-split`.
- A split of this slice's own design: lost to the worktree spec's split, for the reason in the
  decided design.
- `history` dispatched in `main.rs` alone: lost to
  `thread@history-commands@history-dispatch-without-manifest`.

## Harvest

At the slice's landing, under `skill@knowledge-architect-decision-recording`:

| what | thread | home | mapping |
| --- | --- | --- | --- |
| what the history crate is for, argued over each default criterion of a Component, per `skill@knowledge-architect-component-creation@component-criteria` | `thread@history-commands@history-names` | a head in `register@knowledge-architect@design`, `path@knowledge-architect@docs/design/components.md` | `#history-names → history-crate` |
| `history` runs where no manifest is found, refused like any command where one is | `thread@history-commands@history-in-klarch` | the rewrites of `design@check@installed-binary-version-check`, `design@check@a-foreign-build-is-refused`, `design@knowledge-architect@build-or-test-tools-outside-klarch`, `design@agent-skills@pinned-binary-runs-inside-the-project`; the sentence in `design@knowledge-architect@version-lockstep` | `#history-in-klarch →` those slugs, unchanged |
| the dispatch sites | `thread@history-commands@history-dispatch-without-manifest` | the rewrite of `design@cli@the-commands-are-a-library-module` | `#history-dispatch-without-manifest → the-commands-are-a-library-module` |
| the split, one owner of the process | `thread@history-commands@git-module-split` | the rewrite of `git-is-asked-through-one-module`, and of `design@knowledge-architect@git-crate`, `design@knowledge-architect@checker-asks-git-through-the-crate` and `design@agent-skills@module-split-guidelines`, unless the worktree spec's harvest has written them | as the worktree spec maps its #git-rs-split, where it lands first; otherwise `#git-module-split → git-is-asked-through-invocation` |
| the raw commit object, the trees without an index, the compare-and-swap move and the must-not-exist create, `gc.auto=0` on writes | `thread@history-commands@git-write-side` | heads in `register@git@design`, cut by the test of one decision per head; the temporary index, (a), judged for `register@git@rejected` | the slugs the harvest writes |
| the base key | `thread@history-commands@range-and-base` | a head in `planned@knowledge-architect@crates/history/docs/design.md`; the always-required base and `origin/HEAD` judged for the history crate's rejected home | `#range-and-base → <slug>` |
| the backup ref and `backups` | `thread@history-commands@old-head-kept` | a head in the history crate's design home; reliance on origin judged for its rejected home | `#old-head-kept → <slug>` |
| the plan by default and `--apply`, the output | `thread@history-commands@report-before-apply`, `thread@history-commands@history-output-shape` | a head in the history crate's design home; apply by default and JSON output judged for its rejected home | `#report-before-apply → <slug>` |
| `reword` with a dirty tree | `thread@history-commands@reword-with-dirty-tree` | the rewrite of `design@knowledge-architect@no-operation-loses-content`, its heading included; the clean-tree rule for every command judged for `register@knowledge-architect@rejected` | `#reword-with-dirty-tree → no-operation-loses-content` |
| the installed sentences on the reword | `thread@history-commands@installed-text-names-history` | the installed text itself, by step 8 | none |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | `thread@history-commands@history-names` | its rewrite | unchanged slug |
| the touched heads above | none | each brought to the rules before the change that touches it | none |
| P4, P5, P7 and P6 for this slice | | claims C8, C12, C9, C16, reported in the landing commit | none |
| the inventory of tcfd, rule 3 | `thread@history-commands@port-reference` | the landing commit's message | none |

The harvest also closes `issue@check@a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`,
and judges `issue@testing@binary-rs-is-past-one-read` by step 3.
