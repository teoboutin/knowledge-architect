I found one important defect in the Rust production code. I checked the rest of the areas you named and found nothing else that met the bar.

## Finding: an empty register kept at a location's own path fails the check, and the suggested fix doesn't survive a fresh checkout

**Where:** `crates/model/src/tree.rs`, in the anchor loop around lines 99–121.

**What happens:** The change lets a file, directory or plan register exist with no directory until its first entry. It does this by relaxing `file_home` and `directory_home` in `tree.rs`, and by skipping the constructed `plans` anchor when its directory is absent. That skip covers only `docs/plans`. A declared location that keeps its register at its own path (`dir = "."`, per `design@model@home-at-the-carrier-path`) has no such skip. When its directory is absent, the next check (`!anchor.is_root() && !inputs.present.contains(&anchor.path)`) raises `AnchorMissing`.

Before this change, such a home had to hold `README.md` and `index.md`, so its directory always existed in Git. Now the README is optional, the index is retired, and `owed_documents` in `crates/create/src/command.rs` writes nothing for these shapes. So once the last entry is closed in a home with no introduction, the directory disappears from a fresh checkout and the check fails.

**How I confirmed it:** I built `klarch` and made a scratch repo using the `GAME_MANIFEST` layout from `crates/testing/tests/support/fixtures.rs`: location `gdd` at `game-design`, carrying the Directory register `subject` with `dir = "."`. With no `game-design/` directory:
- `klarch check` failed with: `` game-design  `game-design` is declared an anchor and does not exist → create it, or stop declaring it ``
- `klarch anchors` in the same layout shows `subject  game-design/` and exits 0, so lookup and check disagree.

**Why it matters:** This breaks the Step 2 requirement that closing the last entry leaves the register discoverable in a fresh checkout, and the rule that an introduction is optional. The repair "create it" can't be kept, because Git doesn't track an empty directory. The only workarounds are a placeholder file, which the design rejects, or dropping the declaration.

**Not covered:** No current test exercises this. The shape is one the design names as supported (the game-design layout), but it isn't used in this repository.

## What I checked and found sound
- **Migration preview and apply** (`commands/migration.rs`, `git::worktree_clean`, `hidden_index_entries`, `worktree_prefix`). On scratch repos:
  - It removed a clean committed index.
  - It kept a locally edited one, reported as "uncommitted or hidden from Git status", and exited 1.
  - The nested-project path prefix matched `git status` paths correctly.
  - Symlinks and a directory standing at the index path are refused.
  - Untracked and staged files are kept.
  - No committed contents are compared, which matches your newest refinement.
- **After apply:** `Model::build` drops the unstaged deletion of a retired path from the listing, so `check` and `migration` don't re-report it. `check --staged` still sees it and its repair says to stage the removal.
- **Retired path ownership:** the path is excluded from the walk in `Model::build`, in `survey::from_listing` and in the history `commit_tree`. It is still in `present`, so `reserved()` and the inventory see it. A plan's own `index.md` is not reserved.
- **Generation:** register indexes are gone from `generated::check` and `generated_list`, so `fix_then_check` and `generate --staged` no longer touch them. I found no leftover writer or deleter of index files.
- **Fresh projects:** `klarch init` in an empty repo writes no placeholder, and its built-in check passed with no findings. Over an absent `docs/open-issues`, `show register@core-mock@issue` gives `docs/open-issues/ (0 entries)` and `anchors` exits 0.
- `cargo check --workspace` (production targets) passes. Test targets fail to compile because of `crates/testing/tests/binary.rs` (`FIX_INDEX`, `stale_index`), which is the test work still in flight.

## Gaps
- I didn't run the test suite, since it doesn't compile yet.
- I didn't replay history over earlier commits; you told me those are expected to fail.
- A custom file register carried by plan anchors, which would reserve an index inside a plan, isn't tested.
- Minor and not a regression: `Anchors::required_kind` (`crates/model/src/entity.rs:713`) still accepts `docs/<dir>/index.md` as a generic `path@*@…` target, a path that can no longer legitimately exist.

I removed my scratch repos afterwards.
