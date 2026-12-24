# Review of 2c8c03b29 against 364e966bd

Baseline: `cargo test --workspace` passes at the commit. `src` is identical in both commits, so each mutant below was applied to
the same source and run against the new tests and against the parent's `crates/testing`. "Survives the workspace" means
`cargo test --workspace --no-fail-fast` stayed green. Scripts and logs: `mutate.py`, `mutate_ws.py`, `logs/`, `*.json` here.
I received several of the owner's messages as background, and the standing instructions. They did not change the questions.

## Questions
1. Did a changed test stop checking its claim, or become trivially true?
2. Did the mocks lose a case nothing else covers?
3. Is a test outside a migration still on the old format?
4. Are the comments, the issue and the principle accurate, and did anything useful leave with the deleted issue?

## Findings

### 1. `old_instruction_pointers_keep_their_grammar_and_file_restrictions` now passes for a trivial reason (defect, reproduced)
`crates/testing/tests/foundations.rs:750`. It was not edited, but its mock lost the mode. It still calls
`Sandbox::new("migration-instructions", "core")`. In the current format every `skill@`, `agent@`, `primer@` and
`instructions@` span is malformed ("shared methodology is no longer a documentation entity"), so all four sites are reported
whatever the grammar or the citation-free level says. The claim only means something in the window, where a well-formed old
pointer is tolerated.

| Mutant | Parent's tests | This commit |
| --- | --- | --- |
| `span_finding` in check/src/check/citation_free.rs no longer matches `Candidate::LegacyInstruction` | this test fails | survives the workspace |
| `candidate` in model/src/entity.rs: in the window, a malformed old pointer becomes `LegacyInstruction` | this test fails | survives the workspace |

It was the only test of both behaviours. Repair tried: `Sandbox::with_old_records("migration-instructions")`. The test
passes and fails under both mutants.

### 2. Nothing now judges a staged or committed tree that holds a former listing with rows, in the window (coverage loss, reproduced)
`check/src/commands/history/tree.rs:390` leaves `register_index_paths` out of the walk for `check --staged` and `commits`.
With that removed, 8 tests fail in the parent and none in the workspace here. The parent caught it through dirhome's
`docs/plans/index.md`, whose rows hold plan ids. `with_old_records` writes listings with "0 entries", which cannot show it:
adding `check --staged` to a test that uses them did not catch the mutant.
`a_former_register_index_is_tolerated_...` covers the working tree only.
Consequence of the fault: a project migrating in the window gets a finding per row
(`docs/plans/index.md:7  a-milestone is written as a plain word`) on `check --staged`.
Repair tried: a dirhome copy with the window open and a plans listing holding one row, then `check` and `check --staged`,
both exit 0. It passes, and fails under the mutant.
Outside the window a leftover listing is a finding of its own, so this matters only while the mode exists.

### 3. The planted defects no longer hold a missing owed heading, though the check is live in the current format (gap, reproduced)
`HeadingMissing` left `planted` with `a-missing-subsection.md`. A declared register with `sections` still raises it:
dropping `## Consequences` from minimal's reading gives "this reading entry carries no level-two section `Consequences`".
Making the owed `sections` empty in `check/src/check/registers.rs` survives the workspace. **It also survives the parent's
tests**, so the commit did not open the gap; the old case went through the issue's own subsections, not through `sections`.
But the commit rewrote the comment of `every_shape_a_file_register_asserts_has_a_planted_defect` ("One per shape
assertion, over a real walk"), and that is not true for this assertion. A declared file register with one entry
missing a section would settle both.

### 4. Smaller loss: the kinds suggested in the window (reproduced)
`kinds_listed` in model/src/entity.rs leaves `tripwire` and `rejected` out of the kinds it suggests. Removing that filter failed
3 tests of `planted` in the parent and survives the workspace here. Outside the window the filter does nothing. Worth a
test only if the mode stays for a while.

### 5. Comments that are wrong or stale
- `binary.rs`, `show_takes_backticks_...`: it places the two order mutations in `cited_at` "in `path@query@src/show.rs`".
  `cited_at` is in `crates/knowledge/query/src/reverse.rs:104`, its `sort_by` at line 114, reached from `show` through
  `ReverseIndex`. **The test still covers it**: removing the sort, and sorting by line alone, each fail this test and only it.
  The backticks mutation in show.rs is also caught. I did not run the exit code one.
- `extension_api.rs`, `check_fix_refuses_...`: names `if listed == text {` in `admitted`. The line is now
  `if expected == text {` in check/src/commands/apply.rs:156. The commit improved this test: that mutant survived the parent's
  tests, since the listing was no generated file, and is caught now. The fixture's text "not a listing" is a leftover.
- `projects/minimal/knowledge-architect.toml`: "the heading shape is exercised by the built-in three alone". One built-in heading
  register remains, `goal`. "The only heading-shaped DECLARED register in any mock project" was already false, since `unsound`
  declares `note`.
- `projects/unsound/knowledge-architect.toml`: "No built-in heading register can be carried by a location" holds in the current
  format. In the window a location can carry `tripwire`, as `partial_migration_...` does. Minor.
- `binary.rs:447`: `remove_legacy_listing` says "where a mock still holds one". None does, so the helper and its three calls do nothing.
- `support/fixtures.rs:364`: "Generate the unchanged indexes" describes the removed listings.

### 6. The issue and the principle
- `issue@model@retiring-legacy-records` places both helpers in support/mod.rs. `checks_over_mocks.rs:1091` has a second
  `open_migration_window`, used by two tests, which whoever removes the mode also needs.
- "About 200 more parse a manifest without a `handbook`" holds: making the parser refuse one fails 217 unit tests (106 and 111 in
  check and model). That includes any that set `legacy-records` too.
- `principle@migration-by-hand`: "on which 233 of the 491 tests of their crate depended" drops the deleted issue's
  qualification that many share one cause, the old files left in place, "so the number does not count separate repairs". The
  number is about right: removing the setting alone from the parent's mocks and fixtures gave 235 failures of 493 here.
  "233 of 491 failed when the setting was removed" would claim only what was measured.
- Lost with the deleted issue: "Ask of any setting that opens a migration window which mock covers a project without it".
  The principle covers the general advice, not that check. Its other leads were done or moved.
- The only remaining citation of the deleted issue is in docs/plans/native-delegation/material, a historical review.

## Question 3
No test in the crate sets the mode outside a migration, apart from the two tests of the `tripwires` command and the orphan
`rejected` test, which need it. What remains is inert: `lib/`, `part/` and `other/` fixtures in changelog_checks.rs:55,
generated.rs:70, history_replay.rs:298, commits_messages.rs:602 and 866, and commits_trees.rs:216 still write empty
`docs/rejected.md` and `docs/tripwires.md`, plain documents in the current format. commits_trees.rs:1161 and 1181 use
`docs/rejected.md` as an ordinary note. `tripwires_filter_on_their_terms` runs with no tripwire register; it had no entry
before either, so it was already weak.

## What held
- The register tests moved to a declared `rule`: both mutations their comment names (`listed`, `holds_dir`) are caught.
- `tripwires_filters_by_anchor_...`: the anchor and backticks mutations are caught. I did not run the `needle` one.
- `a_former_index_is_outside_the_walk_...`: caught when either the walk or the survey stops excluding the listing.
- `only_the_migration_window_admits_...` and `the_window_defers_only_the_internal_heading`: caught when the window stops deferring.
- `record_compatibility_...`: the only test of the upgrade parent's depth and of the retired words, and still catches both.
- The orphan `rejected` entry, legacy sections and subsections, old issue kinds, and the retirement of absent homes are each still caught, by unit
  tests and in most cases end to end.
- The planted missing introduction is caught when its finding is removed.
- By reading: `a_message_naming_an_id_two_trees_define_apart_lists_both` keeps two kinds under one id, `show_prints_the_entry_...`
  and `issues_lists_one_row_...` keep their distinctions with a goal.

## Not checked
- Every mutation named in comments of tests this commit did not change.
- Whether further unedited tests, beyond finding 1, lost meaning without failing. I looked by name and comment, and with 27 mutants
  aimed mostly at the branches that read the mode.
- Windows. The claims in the issue about other projects.

The slot is restored to 2c8c03b29 with a clean status and rebuilt. Nothing I started is still running.
