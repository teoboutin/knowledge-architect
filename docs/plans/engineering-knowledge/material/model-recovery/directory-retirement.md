I found no material regression in plans, locations, component attachments or discovery rows. There is one demonstrated documentation error, one migration gap that can block some adopters, and three smaller points.

## Demonstrated defects

**1. The design now says a subject register's README can be cited by path, and the checker refuses it (documentation, low to moderate).**
- **Location:** `crates/knowledge/model/docs/design/paths-and-links.md:152-156` lists "a file or subject register's directory" as the home target, then says "Files inside the register can still have paths". `crates/knowledge/check/README.md`, in the paragraph on `path` references to a home, has the same omission.
- **Code:** `Anchors::home_target` and `generic_home_target` in `crates/knowledge/model/src/entity.rs` also treat a subject register's `README.md` as the home.
- **Evidence:** in a scratch project built from the handbook's game-design example, `path@gdd@README.md` failed with "names `gdd`'s home of the game-design register by its path". `path@gdd@movement.md` passed.
- **Why it matters:** the subject shape is the recommended migration target, and its README is the file readers are most likely to cite. The checker does name the right repair, so the cost is confusion, not lost data.
- **Existing tests:** `every_path_to_a_home_at_its_carrier_s_path_names_the_register` asserts the code's behaviour, so the prose is what is wrong. The error was introduced in 375d4e459. The old text did not mention subject registers here.

**2. Commits at the migration boundary can fail `klarch commits`, and the migration note does not say so (moderate for affected adopters, otherwise low).** I reproduced two cases:
- **An old-shape commit still in the checked range.** It fails with "its tree stops at phase 1 … its message was judged against nothing". Migrating the tip does not help, so an unmerged branch stays red until its history is rewritten or the range excludes that commit.
- **The migration commit naming what it retires.** A message containing `` `topic@gdd@close-combat` `` fails with "`gdd` defines no topic", and the suggested repair is to define it. Normally a commit may name an entry its parent held (`design@check@message-references-resolve-in-either-tree`). Here the new checker cannot read the parent's entries. As a control, a commit deleting a subject area and naming it passed.

Breaking the old shape is accepted, so I don't count this as a regression. The gap is in `crates/cli/CHANGELOG.md`, which covers files and citations but not commits. A sentence there would be enough: migrate before adding other commits to the range, and don't write retired citations as references in the message. The new commit test covers only subject registers in both trees, so it does not reach this boundary.

## Minor points

- **Misleading second diagnostic.** Rejecting `shape = "directory"` drops the register. A location carrying it then also reports "carries `topic`, which is no register → declare it in [registers.topic]", although it is declared. The first finding gives the right repair.
- **Stale comment.** The error documentation of `register` in `crates/knowledge/model/src/resolver.rs:921` still lists "a register only entries carry", a cause this commit removed.
- **Discovery link errors point at the wrong file.** A broken Markdown link in a `discovery` cell is reported against `.knowledge-architect/handbook-src/methodology.toml` and a line of AGENTS.md. The text to fix is in `knowledge-architect.toml`.

## What held up

| Area | Checked |
| --- | --- |
| Plans | Missing README, README as a directory, stray files, an `index.md` directory, one-word names, nested documents and material. Two plans with the same item name keep separate anchors. `show` and `anchors` agree. |
| Migration to a subject register | Following the changelog by hand gives a clean `check`. |
| Migration to separate locations | Two locations carrying one file register at `.` can both hold `zero-drift`, with distinct citations. |
| Handbook example | Works as written before `game-design/` exists: `generate`, `check`, `show`, `anchors` and the AGENTS.md row. |
| Discovery rows | Backticks are refused. Duplicate components and two registers at `.` are refused before anything is generated. |
| Plan-name refusals | Kind, component, location and malformed names still have tests after the deletions. |
| This repository | `klarch check` passes with no findings. A search found no citation of the three removed design entries outside the changelogs. |

## Limits

- I did not run the test suite, clippy, the documentation build or any gate, as instructed. I read the tests and ran a debug build of the binary.
- I did not test Windows, upgrading a real adopting project, or the MCP tools.
- I read only the start of the owner conversation (native lines 1–100) and listed earlier worker assignments without opening their reports. I may therefore repeat a known point or miss a later owner ruling.
- **Open question:** should `klarch commits` give a specific message when a parent tree uses a retired shape, or is a migration note enough?

All commands have finished. I made no edits in the checkout beyond build output. The experiments are in `exp/` in scratch, and nothing was placed in supplements.
