# Correctness review of 8671f5ae1 (against 767ec17aa)

Scope: crates/cli, gates, mutate, knowledge/query, tools/xtask, changelog "Next release".
Fresh start. The owner's messages about quota and the 0.13 release were in my context.

## Findings, by consequence

### 1. Regression: `klarch show REF --bodies --without-supplement` is accepted and ignores `--bodies`
Demonstrated with binaries of both commits.

- HEAD~1: exit 2, "error: `--bodies` needs `--tag`". HEAD: exit 0, prints the entry without its supplement.
- `--bodies` has `requires = "tag"`, `--tag` has `conflicts_with = "without_supplement"`. clap waives a
  requirement when the required argument conflicts with one that is present. Only the removed arm
  `(None, true, _)` of `show_view` caught the combination.
- `show` only reads, so nothing is damaged. `--bodies` is newer than 0.12.0, so no release had the refusal.
- Tried repair: `#[arg(long, requires = "tag", conflicts_with = "without_supplement")]` in ShowArgs. The line
  is refused, `--tag T --bodies` still parses and the unit tests pass.
- `contradicting_options_are_refused_while_parsing` lacks this line, so the commit message ("one test tries each
  combination") and `design@knowledge-architect@a-value-alone-is-checked-while-parsing` are untrue.

### 2. Already there, same cause: `history reword A --message-for B FILE` ignores A
Demonstrated: both commits plan "reword 1 commit(s)", B alone. With `--apply` it would rewrite the branch without
rewording A (I ran the plan only). The declaration is the same at v0.12.0.

- `commit` requires `message_file`, which conflicts with `message_for` through the group, so clap waives it.
- This commit now says the opposite. history.rs `typed`: "The declarations refuse every combination a subcommand
  does not take". Doc of `HistoryRewordArgs`: "the two forms refuse each other".
- Tried repair: `conflicts_with = "message_for"` on `commit`. Refused; both proper forms still work.
- The existing test covers the mix only with `--message-file` also present.

### 3. Stale module documentation, crates/cli/src/cli/mod.rs lines 7-9
"a value of an `*Args` struct holding a combination that function's type refuses is refused here, before any work,
so a value clap never saw is refused." This commit removed exactly that.

### 4. Changelog: the removed variant `cli::Command::Index` is no longer mentioned (low)
`Command` stays promised and its variant was renamed to `Generate`. The commit deleted the sentence that told
Rust callers. The new entry speaks of the argument types only. A 0.12 project whose tests call
`cli::run(Command::Index(..))`, as our extension_api.rs did at 0.12, gets a compile error. It can guess the
answer from the `klarch index` entry. One clause would settle it.

### 5. Changelog: the entry reassures a binary that no 0.12 project has (low)
"A binary that ... hands it to `Embedding::dispatch` needs no change". `dispatch` is new in this same release. The
0.12 documentation used `cli::init`, `cli::history` and `cli::run`. That form also needs no change (below), but
the reader is not told. From the code, it does locate a manifest first, so its `mutate` needs a project,
unlike `klarch mutate`.

## Question 1: comparison
No clap attribute changed in the commit, so differences can only come from the removed checks after the parse.
5390 command lines per binary, every subset of the listed options in two orders, in throwaway repositories, for check, generate,
show, changelog, commits, id, issues, tripwires, partition, model, anchors, migration, setup, history, transcript
and worktree. Exit code, stdout and stderr compared. Only finding 1 differs. No panic.
The `unreachable!` in `move-commits` was not reached. `--apply` of history and setup, `init`, `new-component` and
`mutate` were not in the comparison. Script: fuzz.py.

## Question 2: mutations
28 mutations of the declarations (mut.py), `cargo test -p knowledge-architect --lib --bins`, survivors again with
all tests of knowledge-architect and knowledge-architect-testing.

- 25 caught, among them each rule whose second check was removed.
- 3 survived, none a gap I would act on: `requires="path"` of `init --component` and
  `args_conflicts_with_subcommands` of `migration` still have a check after the parse. `requires = "message_file"`
  of `reword` is redundant, as the group refuses a lone commit.
- The tests cannot notice a rule that was never declared, which is findings 1 and 2.

## Question 3: a 0.12 project
Built the 0.12.0 documentation example with the extension of the 0.12.0 tests, against v0.12.0 and then HEAD:
compiles unchanged. check, show, history with and without a manifest, and the parse refusal of `--fix --staged` work.
Only findings 4 and 5. Not tried: a published package from crates.io, or the one real extension.

## Question 4: documentation
- lib.rs, tests/public_paths.rs and `this-repository-s-consumer-interface`: found nothing false about the code. The public
  list compiles. I did not verify the owner's quotations, nor "a breaking change seven times".
- False statements are elsewhere: findings 1, 2 and 3.

## Withstood
- `cargo tree -e normal` of xtask: gates, git and mutate only. The name of the manifest is held by a test.
- clippy over the workspace has no warning, `unreachable_pub` in gates and mutate included. Docs build.
- Tests of cli, testing, gates, query, mutate and xtask pass.
- `klarch check` in the slot reports 131 findings. The ones I saw were subjects without an internal heading. I did not
  compare with HEAD~1 or look further.
