# Correctness review: recursive design areas and embedded declarations

**Revision:** `f2b6d257c`, compared with `e62b7a486`.

## Verdict

The switch works. I found no wrong resolution, no crash and no path that overwrites authored text. An independent parser confirmed that the conversion kept every design subject and every reliance pair.

Two things need repair before this counts as complete:

- **The commit's own test suite fails.** Three tests still expect an earlier diagnostic (finding 1).
- **One supported old layout gets harmful advice.** The checker tells the adopter to move principles into goals or delete them (finding 2).

| # | Finding | Kind |
| --- | --- | --- |
| 1 | Three workspace tests fail at this commit | Demonstrated defect |
| 2 | `docs/principles/` and `docs/assumptions/` directories are told to move entries to goals or delete them | Demonstrated defect, risks lost knowledge |
| 3 | `klarch migration` never mentions an authored `docs/principles.md` | Demonstrated omission, no data loss |
| 4 | Some near-miss declarations and explanations are dropped silently | Demonstrated, low |
| 5 | No test protects a non-UTF-8 authored original from being overwritten | Demonstrated test gap; the code is correct |
| 6 | Every earlier branch commit fails the tip's commits check | Known direction, now wider |

## Findings

### 1. The workspace test suite is red

I ran `cargo test --workspace --no-fail-fast`. Everything passed except these three, which also failed in every later mutation run:

- `a_design_area_reports_each_unreadable_heading` in `crates/testing/tests/foundations.rs:1158`
- `unsound::a_misplaced_definition_is_reported_where_it_stands_and_defines_nothing` in `crates/testing/tests/model_over_mocks.rs:541`
- `unsound::every_defect_of_a_design_home_is_reported_where_it_stands` in `crates/testing/tests/model_over_mocks.rs:882`

**Cause.** An old `##slug` inside a design home now produces "replace the old design slug with `subject:…`" (`crates/knowledge/model/src/entity.rs`, the `None if doc.is_markdown()` arm).
- The first test still expects "defines nothing".
- The other two count or match findings that this arm changes. I inferred that from the assertions and did not patch them to confirm.

**Consequence.** The merge gate fails. The new diagnostic is better than the old one, so the expectations look like the side to change. While these tests are red, they can hide a real regression in the same area.

### 2. Directory-shaped principles are told to become goals or be deleted

The base accepted `docs/principles/` with a linking README. Its changelog documents that layout.

**Reproduction.** I created a project with `docs/principles/care.md` holding ``### One `##one-one` ``. The base checker passes it and shows `principle@one-one`. The new checker stops at phase 3 with:

> `##one-one` is written in `docs/principles/care.md`, which is no heading register home… this anchor's heading registers are goal at level 3, in `goals`; **move it there, or delete it**

**Consequence.** Manual migration depends on these diagnostics. Following this one turns a principle into a goal or destroys it.
- Nothing mentions embedding the entry in a design subject.
- `docs/assumptions/` behaves the same way.
- `klarch migration` only says "check the entry definition".
- With no slugs in it, a leftover component `docs/principles.md` passes without comment.

The single-file form is handled well. It says to preserve the guidance in design subjects and move the original aside. The directory form needs equivalent advice.

**Related dead code.** The principle and assumption wording under `ForeignRootHome` in `crates/knowledge/model/src/tree/finding.rs` (about line 616) looks unreachable, since only `goal` is now a root register.

### 3. The migration inventory omits authored principles

**Reproduction.** With `legacy-records = true` and an authored `docs/principles.md`, `klarch migration` exits 0. It lists only the missing internal heading, then suggests removing the flag. It does not mention:
- the old principles file
- a `**Relies on:**` list
- the retired `register@principle` citation

**Cause.** The two reading-copy paths are now always treated as generated, so the walk skips them.

**Consequence.** An adopter using the command as a worklist underestimates the job. `klarch check` does report all three, so nothing is lost silently. The changelog promises this command only for missing headings, so the owner may consider this acceptable. Saying so in the output would be enough.

### 4. Near misses that disappear without a diagnostic

Each case passed the structural checks, and the reader lost what the author wrote:

| Written | Result |
| --- | --- |
| ``1. `relies-on` `principle@x` `` (ordered list) | No reliance recorded |
| ``- [ ] `relies-on` …``, ``- **`relies-on`** …``, ``- `Relies-on` …``, ``- `relies on` …`` | No reliance recorded |
| Explanation indented by one space or a tab | Reliance kept, explanation dropped |
| ``### Title `Principle:some-id` `` | Ordinary heading, no declaration |

The handbook documents the exact form, including the two-space rule, so this is a usability risk. It matters because the generated page presents declared applications, and a missing one looks like silence from the author. The ordered-list and capitalisation cases seem most worth catching.

### 5. An untested guard protects authored originals

I removed the `generated_unreadable` condition from `collections` in `crates/knowledge/check/src/check/generated.rs`. With that change, `generate` and `check --fix` overwrote an authored Latin-1 `docs/principles.md`. The current code refuses correctly.

- **Coverage:** the mutation added no failures across 15 suites from model, check, query and testing. `a_reading_copy_never_replaces_authored_text` covers only UTF-8 text and directories. A search found no other test for this case, but I did not run the whole workspace against the mutation.
- **Directory guard:** removing it also survived, but a later check still refuses the write, so I don't count it as a gap.
- **Rival-generator guard:** removing the refusal survived too. I did not establish what a user would see, so that remains open.

### 6. Branch history and the commits check

At this tip, `klarch commits origin/main..HEAD` passes only the last of 221 commits, with 155,978 findings. This is not wholly new. The base checker already failed commits older than the most recent 55. The switch extends the failure to those 55.

`docs/plans/engineering-knowledge/recording-conversion.md` already anticipates reordering or squashing near integration. The guide requires the whole branch to pass the tip's checker, so that work is now needed before merging.

## What held up

- **Conversion.** My own parser, written without the project's code, found 670 design subjects before and after. All 445 source-to-target reliance pairs match exactly, and all 23 declarations are present.
- **Generated ownership.** `generate` refused to touch authored files that were tracked, untracked, ignored, non-UTF-8, directories or symlinks. `generate --staged` left the working copy alone. `init` refuses an existing `docs/principles.md`.
- **History.** Swapping two commits that conflicted in the generated principles page was resolved by regeneration. A conflict between authored pre-switch versions was refused with nothing written.
- **Identity.** Duplicate principles across components are reported at both sites. Missing targets, self-reliance, reserved names and retired `design-group` citations all give usable advice.
- **Attribution.** Assigning reliance to the outermost identity instead of the innermost broke dozens of tests.
- **Broken neighbour.** `show design@…` still works when another component's register is broken. `show principles` and `show principle@…` refuse and name the file to repair. The code documents this for collections, but one malformed register blocks looking up any principle.

## Limits

- I compared subject identities and reliance pairs, not the meaning of each rewritten passage. A word-level comparison showed differences in many bodies. I attribute most of them to the relocated reliance lines but did not check each one.
- I did not judge whether the principles' arguments hold, and I treated missing internal headings as expected.
- I did not test the MCP route by hand, non-Linux systems or case-insensitive filesystems.
- I consulted only one earlier review report, and briefly. Its findings did not shape these.
- All source mutations were reverted, and nothing I started is still running. Test projects and logs remain in scratch.
