# Review: record migration consolidation and the Planning method

**No blocking findings.** You can resume the migration from `recording.md`, and the main superseded instructions are now corrected. I found four gaps worth fixing and a few minor ones. The Planning addition meets the authoring criteria.

**The staged tree changed while I was reading.** I started on `f6206834` and rechecked every finding below on `d4e265e0`, both against `be59dce54`.

Paths are relative to `docs/plans/engineering-knowledge/` unless they start with `crates/`.

## Findings

**1. Medium: the summary no longer says that finding warnings by tag is unbuilt.**
- `HEAD` said this operation "still needs implementation in Step 5". `recording.md:281-282` now only advises checking what an outline includes.
- `klarch partition --help` offers no tag or revision selection.
- `recording.md:14-16` says only that not every "proposed exploration capability" has been verified, which suggests it exists but is untested.
- Someone resuming could treat Step 5 as finished, or rely on a warning inventory that cannot be produced. State the missing capability in "What can we rely on today?".

**2. Medium: `recording.md` has no link to the migration inventory.**
- Only `planning.md` links to `material/planning/inventory.md`. A reader starting at `recording.md` is told to "Retire the design converter at the switch" but not where it is still advertised.
- The inventory lists those places: changelogs, the checker README, checker repair messages and `design@check@design-layout-migration`. It also records the state of the tree and the mechanical area names to reconsider.
- Link it with two caveats:
  - Its `REC` line numbers refer to the old `recording.md` at `be59dce54`.
  - Its suggestion to settle the first three declarations again is superseded by Q1015–1017.

**3. Medium: the old tag levels are still written as an instruction.**
- `recording-navigation.md:213` says "Accept tags at levels four through six". Line 59 introduces internal headings at level four.
- Q966–967 start internal headings at level three.
- The file header says groups, area names and the layout migration were replaced. It does not mention heading levels, and the new local note covers only the table section.
- A reader arriving by searching for "tag" would implement the wrong levels. This is the search route the new Planning passage asks authors to repair.

**4. Low to medium: the inventory's base revision may become unrecoverable.**
- The report cites many line numbers at `be59dce54`, a commit on this branch that a rebase would rewrite.
- The README sends readers to `material/revisions.txt` when a branch hash stops resolving. `be59dce54` is not in that list, although `c747a204f` is. Add it with its subject.

**5. Low: the split left some pointers aimed at the wrong place.**

| Location | Problem |
| --- | --- |
| `recording-navigation.md:29` | "slot persistence entry above" is now in `recording.md` |
| `recording-conversion.md:202` | "outline above" is now in `recording-navigation.md` |
| `recording-tools.md:188` | "local candidates above" are now mainly in `recording-foundations.md` |
| `README.md:38` | the "relocation trials" link opens the summary, not the trials |
| `README.md:183` | the principle assessment is now in `recording-foundations.md` |
| `authoring.md:347` | the link gives no clue which recording file now holds the implications for design |

**6. Low: the summary omits the new subject marker.** `recording.md` gives the new heading levels but not the change from `##slug` to `subject:<id>`. The reliance examples and Investigation do show it.

## Repaired during the review

These were problems in the first staged tree and are resolved in the later one:
- "Moving a project" still told readers to provide a converter.
- Step 4 gave `migration design` as a current command.
- The reliance examples used the old heading levels and markers.
- The Foundations header described its new heading levels as the old ones.
- The summary omitted the generated reading views and the retirement of the two whole-register citations.
- Several incoming links still pointed to `recording.md` after their content moved.

## What the split preserved

A sentence-level comparison of the old file with the seven new ones found one consequential loss, finding 1. The other missing sentences were deliberate updates, such as keeping the recording method and the completed nesting under Knowledge.

## Planning method

**It meets the criteria.**
- **Occasion:** it names recognisable moments, such as before a handoff, after a change of direction or when agreements are hard to find.
- **Discretion:** it stays guidance. It adds no compulsory status, date or full reread.
- **Usability:** currency, authority and applicability are distinct, and each has an example. The converter case shows both routes to repair.
- **Delivery:** the published page matches its source apart from expected link and command substitutions. It is 13.9 KB, well under the 30 KB prompt. The maintenance comment leads to the rationale.

**Optional improvements:**
- It says to follow a doubtful claim to the exchange that settled it, but not what to do when that exchange is unavailable. One sentence could say to mark the claim unresolved and ask whoever can decide.
- The table says "joystick", while the trial it refers to says "controller". Use one term.
- The rationale in `crates/knowledge/methodology/docs/design/planning-and-implementation.md` says following the old trial "would build a tool the project had decided to retire". The converter already exists, so "extend or keep" would be accurate.

## Coverage and limits

- **Read:** the summary, all six `recording-*` files, the inventory, the staged diffs, Investigation Q961–1017, the full Planning method, and the authoring, review and project guides. I read other plan files only around their links.
- **Checked:** all 122 distinct typed citations in the recording files and `planning.md` resolved with the existing `klarch` binary. Relative file links in the 17 plan documents I scanned also resolve. I did not check heading fragments.
- **Timing:** the citation check and sentence comparison ran while files were changing. I did not repeat them on the final tree.
- **Not verified:** I had no owner transcript, so I relied on the plan's account of what each numbered question settled. I did not reassess the 29 principles or the older experiments.
- **Not run:** gates, tests, builds, workers and network access. I changed no project files. My comparison files are under `/home/teo/.cache/claude-tmp/`.
