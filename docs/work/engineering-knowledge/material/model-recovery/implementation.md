# What old implementation and documentation conventions let people do

A historical investigation for `docs/plans/engineering-knowledge/`. It covers code, tests, Rustdoc, comments, instructions and how they connect to the design record. It includes the old primer, the code-claim and test philosophy, fragments and `%%` comments. The work was done in the checkout at input revision `9fc1055f8` (detached HEAD, "[plans, knowledge-architect, query, methodology, model] Recover what readers could find through older record conventions"). All revisions below can be recovered in that repository. Unless a section says otherwise, counts are `git grep` measurements over the named tree, and the patterns are given so they can be rerun.

The plan already recovers two things. The first is the two-way file lookup (`show path@…` and citations in nearby comments). The second is the "reference claims a revisit" premise (in `issue@knowledge-architect@which-relations-should-guide-knowledge-selection` and `design@methodology@code-change-reads-its-record`). This report treats both as known and concentrates on what lies beyond them.

## Main findings in brief

1. **One code comment held a choice's grounds, and missing it sent the owner a question on a false premise.** This is an actual incident, recorded in 2026-11 in commits a2f2b6667 and a78edfb97. The current design subject on code lookups cites only the owner's recollection from thaum and rootpoint. This incident is stronger evidence, and it is also unrecorded in the current register.
2. **Closing an issue led back to a workaround in a different file from the fix.** This is an actual incident (63b674506). The convention was "a guard, workaround, stub or test that exists because of an issue cites it at the site". The checker's dangling-reference finding then supplied the list of sites to revisit. File lookup starting from the fixed file would not have found the site.
3. **Several documented blind spots weaken reverse lookup today.**
   - Typed citations in `crates/testing/tests` are excluded from the walk (171 lines).
   - Citations in TOML and YAML comments are never read (96 citations in 26 files outside plans and fixtures).
   - No reference form names a Rust item.
   - Neither the old record search nor today's partitions read code comments.

   I demonstrated two cases with `cargo klarch show`. One is `design@testing@binary-tests-in-testing`, whose citation from `crates/testing/tests/worktree.rs` is missing. The other is `design@knowledge-architect@scratch-removed-by-a-guard`, whose 12 enforcing sites in `clippy.toml` and the `Cargo.toml` files are all missing. One older incident exists for TOML and YAML comments: `show` missed `ci.yml` and `rust-toolchain.toml`, and four reviewers found them by grep.
4. **The citation layer between instructions and their design (`%%` comments) was almost entirely dropped in the executable-guidance port.** At v0.12.0 the sources held 923 `%%` lines with 551 typed citations. They reached 257 of the 392 agent-skills design subjects. At 0f0fe26db the shared guidance held one placeholder `%%` line and no citations. At HEAD, 2 of 44 methodology design subjects are cited from handbook sources. Reverse lookup from a design subject to its instructions was in real use: c590b21c7 re-pointed two `%%` comments when a subject split. 251 of 575 commits that touched shipped text changed a citing `%%` line. A closed issue about `%%` comments copying a subject's argument applies again to the reintroduced comments.
5. **Scoped `CLAUDE.md` files carried "before you do X, read Y" triggers that a code comment cannot deliver.** At the parent of 25ec38900 there were 28 such triggers, many about creating something new (a command, a test, a dependency, an output site). The owner retired the files on two stated premises: "such rules are already recorded as design head, and the record search is meant to cover finding it", and every change goes through grounding. The seeded record search was itself retired two days later (5f883f650). Some targets are now cited from no code site at all, for example `design@cli@command-parsing-home` and `design@transcript@format-classed-on-the-inventory`.
6. **The practice of citing a component's own design from its code stopped in components created from 2026-12-17.** None of the 22 design subjects of `execution`, `local-state`, `journal`, `agents` and `orchestration` is cited from any `.rs` file, and those subjects cite no paths either. In older components 40–70% of subjects have code sites, for example `gates` 16 of 22 and `worktree-pool` 13 of 28. The zero predates the handbook: it already held at 25ec38900, while the installed skills were still in place.
7. **The test philosophy left a large trace in code: mutation records in test doc comments.** The practice nearly stopped after the handbook. With a narrow pattern, 146 new record lines appeared between v0.12.0 and 0f0fe26db, against 2 after it. The handbook's removal of a blanket mutation requirement is a well-founded rejection: see the implementation-practice plan at 0f0fe26db, Q436–441. It still leaves open what a reader gains from a recorded discriminating mutation where one was run. The plan also never addressed the stale-record risk.
8. **Several old code rules have no current home in the handbook or the design register.** Some have an incident behind them:
   - the three kinds of unreachable state, behind which is a thaum incident (dfce0aa67);
   - "incompleteness is recorded, never encoded";
   - the two kinds of comment, including when a past-tense comment is justified;
   - "absence from the design home is not evidence that code is superfluous" (read `git log -L` or blame first);
   - the reversal search by the statement's terms in code comments and `git log -G`;
   - the crate status line, now missing in 8 published crates created since 2026-12-17.
9. **The thaum citation regime solved the "meaning changed under a stable identifier" problem for an external specification.** Pinned verbatim quotes were verified against the rules text, renumbered rules were matched by body ("every citation of a renumbered rule still verifies while pointing at different text"), and a release changelog required a triage action from a closed vocabulary, with an empty triage counted as a failure. This is a precedent for "Keep a route back from change", not an incident in klarch.
10. **Counterevidence.**
    - Instructions alone lapsed repeatedly. Reviewers caught most of the consequential misses.
    - Six small Rust edits were made without the development skill, mostly with no consequence.
    - Old mechanical code reading once pushed authors to obscure test fixtures.
    - Recorded mutations went stale.
    - Agents were thought to over-produce refusals and tests.

---

## 1. Revisions and stages examined

| Stage | Revision | What carried implementation knowledge |
| --- | --- | --- |
| Earliest history (thaum-era checker) | 1d94f7614 "The design of an MTG rules engine, and the system that records it" (2026-08-13) | `tools/knowledge/design.md`, `open-issues.md`; CR quote regime in `documentation/src/quote.rs`, `check/citations.rs`, `check/changes.rs`, `rules/src/diff.rs` |
| Development skill forked from thaum | 7ec5d40b9 "This repository develops its Rust source under its own skill, klarch-development" (2026-10-02) | Kept "grounding, the loop, claims with tests that discriminate, the three kinds of unreachable state, the adversarial axis, incompleteness recorded and never encoded, the comment species" from thaum's skill at e98e296 (a thaum commit not present here) |
| `%%` comments introduced | 98b22e22b (milestone `load-bearing-records`), harvested 4a7b000ad (2026-10-07) | `docs/plans/milestones/load-bearing-records/shipped-text-comments.md` at 98b22e22b |
| Primer subsection "Read the record of code" | 0d4f45b83 (2026-10-28) | `crates/agent-skills/content/PRIMER.md` |
| v0.12.0 | 496e6a506 (tag v0.12.0, 2026-12-14) | PRIMER.md (782 lines), `content/skills/development/SKILL.md` (336), agents (code-claims, code-shape, spec-first …), `fragments/` (40 files), `docs/design/*.md` (392 subjects), 22 scoped `CLAUDE.md` files |
| Port inventory | parent of 25ec38900 | `crates/methodology/tests/port.rs`, `tests/baseline/{session,setup,recording,review,audit,plan}.txt` |
| Executable guidance | 25ec38900 (adoption, 2026-12-17) … 0f0fe26db (2026-12-19) | `crates/methodology/src/guidance/*.txt`, `crates/methodology/docs/design.md` (72 subjects) |
| Foundations refactor | b587c252d "Adopt the revised foundations and reconnect dependent decisions" | `docs/principles.md`, `docs/assumptions.md`; principle citations in code retargeted |
| Handbook and current branch | 69b23fcee onwards to 9fc1055f8 | `.knowledge-architect/handbook/`, `crates/methodology/src/handbook/bundle/`, `crates/methodology/docs/design/*.md` (44 subjects) |

---

## 2. Routes between code, tests, instructions and the record

### 2.1 Design subjects cited from code: still extensive, absent in new components

Typed citations in `.rs` files (pattern: a backticked `` `design@…` ``):

| Tree | `design@` | `issue@` | `principle@` | `.rs` files with any typed citation |
| --- | --- | --- | --- | --- |
| v0.6.0 | 295 | 4 | 0 | 41 |
| v0.12.0 | 1138 | 58 | 95 | 207 |
| 0f0fe26db | 1129 | 62 | 105 | 233 |
| b587c252d (foundations) | 1180 | 62 | 41 | 231 |
| HEAD | 1099 | 58 | 35 | 211 |

- **The foundations refactor used the forcing effect of dangling references.** b587c252d retargeted citations in code from retired principles to component design subjects. For example, in `crates/check/src/commands/mod.rs`, `principle@exit-code-ladder` became `design@cli@exit-code-ladder`, and `principle@finding-names-the-repair` became `design@check@finding-names-the-repair`. Each removed identity made the checker list every citing comment. This shows the mechanism working at scale: about 63 principle citations were re-homed. It is an observation, not a measured benefit.
- **New components lack the route.** I ran `cargo klarch show design@<component>@<id>` for every subject:
  - `execution` (8 subjects, 13 `.rs` files): none is referenced at all.
  - `local-state` (2) and `journal` (2): one cross-design reference between them, and no code.
  - `agents` (6) and `orchestration` (4): no `.rs` references.

  None of those design files contains a `path@` reference either. For comparison, the number of subjects with at least one `.rs` citing site is `gates` 16 of 22, `worktree-pool` 13 of 28, `git` 12 of 25 and `mutate` 5 of 13. The same zero already held at 25ec38900 for `agents` (4 subjects), `orchestration` (8) and `work` (10). The lapse therefore began during the rapid build of 2026-12-17, while the installed skills were still in force.
  - *Inference:* the old instructions never required code to cite design. The practice was emergent, partly from the comment-species rule, the "reference claims a revisit" rule and reviewer pressure. It did not survive a change in working pace.
- **Effect on the current method.** The first two routes in `design@methodology@code-change-reads-its-record` ("A line about to change" and "A file") return nothing for these components. For them a contributor can rely only on the owning component's design file.

### 2.2 Issue citations at workaround sites: a forcing work list on closure

Old rule (v0.12.0 `content/skills/issue-tracking/SKILL.md`, about line 111): "a guard, a workaround, a stub or a test that exists because of an entry names it … in the comment at the site. Closing the entry then dangles the comment, and the site is revisited." The "a-reference-claims-a-revisit" table in `crates/agent-skills/docs/design/documents-point.md` at v0.12.0 gives the purpose: "closing the entry dangles the comment, so the site is revisited and the workaround removed".

**Actual incident: 63b674506 "[model, cli] A bare link target holds balanced parentheses, as CommonMark reads it" (2026-12-11).**
- The fix was in `MD_LINK` of `crates/model/src/scan.rs`.
- The workaround lived in `link_clause` in `crates/model/src/resolver.rs`. It wrapped paths in angle brackets and cited `issue@model@a-bare-link-target-ends-at-its-first-closing-parenthesis`.
- Closing the issue dangled that comment, which was rewritten "to state the present" in the same commit.
- `show path@model@src/scan.rs` would not lead to resolver.rs. Only the issue citation did.

I found 11 commits where an issue file was deleted and a `.rs` line citing it was removed in the same commit. They are listed with the script in the appendix. Examples are cd21f00da, 3e7b82b3d, d657d6db8, 63b674506 and 9be9bdb00.

Current state:
- The design subject (`investigation-and-review.md`, `##code-change-reads-its-record`) says "A workaround can cite the issue that would make it obsolete".
- The delivered `record.md` says only "repair references before removal" (line 157).
- The old rule for a dangling sentence about the past was to rewrite it to the present or remove it, never to retarget it and never to turn it into plain text. It survives only as "Redirect links by purpose after a split or merger".

### 2.3 Tests that record their claim and a discriminating mutation

- **Old rule** (v0.12.0 `fragments/default-code-shape.md`, `skills/development/SKILL.md` "Claims, and tests that discriminate"):
  - "Every test the change adds names its claim".
  - "A test of logic carries a recorded mutation".
  - "A recorded check quotes the `-` and `+` lines … the file and the function … and the verdict".
  - "Name the mutation, not just the outcome".
- **Owner report behind it** (design `##test-economy`, `crates/agent-skills/docs/design/development.md` at v0.12.0): "agents add tests on a whim".
- **Traces in code.** These are lines in Rust `///` comments, matched with `git grep -E '^\s*///.*([Mm]utation|mutant).*(caught|survive|fails|fail)|^\s*///.*[Cc]aught (by|with)'`. The narrow pattern misses records split across lines. A broad pattern, any `///` line containing mutat/caught/survived, gives v0.12.0 1701, 0f0fe26db 1829 and HEAD 1435.

  | Measure | v0.12.0 | 0f0fe26db | HEAD |
  | --- | --- | --- | --- |
  | Lines in the tree | 198 | 297 | 221 |

  | Measure | v0.12.0→0f0fe26db | 0f0fe26db→HEAD |
  | --- | --- | --- |
  | Lines added | 146 | 2 |
  | `#[test]` lines added | 554 | 122 |

  The drop at HEAD came from code removal: 5f883f650 removed 311 broad-pattern lines with the Work machinery. New tests after 0f0fe26db still often carry "The claim:" doc comments (124 `///` lines precede 122 added tests) but rarely a mutation record.
- **Commit messages.** 359 commit messages contain "Mutation checked" or "cargo x mutate". 64d050636 records a real catch: a mutant survived 198 tests because `klarch()` read a binary from a computed path under `CARGO_BUILD_TARGET`. That lesson survives in a module comment, `crates/testing/tests/support/mod.rs` line 5, and in `crates/testing/docs/design.md` line 34, not in the handbook.
- **Known failure: stale records.** The issue `no-command-finds-a-recorded-mutation-whose-code-left-the-source` (in `docs/open-issues/` at v0.12.0, migrated in 04ff0c3a9) reports a reviewer's 20-line script that found two records whose quoted code had changed. One stated an outcome the code no longer produced.
- **Well-founded rejection.** The plan `docs/plans/milestones/project-foundations/implementation-practice/README.md` at 0f0fe26db (Q436–441) says three things:
  - "Requiring a written inventory for every edit can encourage an agent to invent a claim merely to have something to test."
  - "Making targeted mutation easier while requiring evidence for each claim may have encouraged low-value experiments." The plan labels this as a proposed explanation.
  - "Replace blanket mutation requirements for changed logic."

  Its examples are c590b21c7 (a table row whose existing completeness test already caught the mismatch), d04705b91 and 64d050636. The current `oracles.md` and `implement.md` follow it.
- **What remains undecided.** Neither the plan nor the handbook says whether a mutation that *was* run should be recorded where a later reader of the test can find it. The plan's own "drivers versus oracles" framing makes that a description of what the oracle distinguishes. This is the same value the doc-comment records provided, without the blanket requirement.

### 2.4 Commit messages as the home of reasons at the scale of code

- **Old rules.**
  - Primer `intent-and-claims`: "A reason recorded at the code (an inline comment … or the message of the commit that argued it) is intent at the scale of that code … **Before removing or reshaping code as unneeded, read its comment and the message of the commit that introduced it** (`git log -L`, `git blame`): absence from the design home is not evidence that code is superfluous."
  - Design `##local-intent-binds` (`crates/agent-skills/docs/design/owner-and-intent.md` at v0.12.0) gives the rationale: "Since the workflow instructs that the code follows the design, code whose reason no design record argues could be judged superfluous and deleted." This is a proposed mechanism; no incident is cited.
  - `##commit-carries-a-reason-the-files-cannot-tell`.
  - The bounded path recorded decisions only in commit messages: 14 commits contain a `Class: bounded` record.
- **Current state.**
  - `implement.md` tells writers to "Explain motivation … in the commit message".
  - `investigate.md` tells readers to recover earlier choices from `.knowledge-architect/history/` and the journal. It names no `git blame` or `git log -L` on code.
  - `record.md` says "Look into history before losing a surprising constraint", and `principle@recover-the-problem` says "Look for the original concern in the record, tests, issues or history".

  The specific route from a line of code to its introducing commit message is no longer taught. No current design subject says what authority a code comment or commit message carries: grep of `docs/principles.md`, `docs/assumptions.md`, `docs/design/*.md` and `crates/methodology/docs/design/*.md` finds no counterpart of `local-intent-binds`.
- **A route that never existed.** `show` does not list commit messages citing an entry. Entry-to-commit lookup is `git log --grep`. 115 commit messages contain "Closes `issue@".

### 2.5 Scoped `CLAUDE.md`: triggers tied to a place and to an act

At v0.12.0, 22 scoped files existed, 13 outside fixtures. They were deleted in 25ec38900. Commit 08d9012a2 moved traps into code comments and design subjects. Examples: `crates/mutate/src/run.rs` lines 354 and 392, "A rename can preserve an old timestamp and leave Cargo running the mutant"; `crates/mutate/src/harness.rs` line 498 (FIFO); `design@testing@binary-tests-in-testing`, which now opens with the old testing `CLAUDE.md` instructions.

- **What they offered.** The harness loaded them when files below them were read. They carried 28 "Before/After X, read Y" triggers. The list was extracted with the script in the appendix at the parent of 25ec38900. Many concern *creating* something, which no existing comment can reach:
  - `crates/query/CLAUDE.md`: "Before adding a command, read `design@cli@command-parsing-home` whole". The same trigger appears in `crates/check/CLAUDE.md` for "giving a command's logic a new argument".
  - `crates/transcript/CLAUDE.md`: "Before classing a value of the transcripts' format, read `design@transcript@format-classed-on-the-inventory`".
  - `crates/model/CLAUDE.md`: "Before adding a finding on a changelog crate, read `design@check@changelog-opt-in`". Code sites now cite this subject.
  - "Before writing to stdout, read the module comment of …output.rs" appeared in query, transcript and worktree-pool. Stderr is now mechanised by `print_stderr = "deny"` in `Cargo.toml`, the tool replacing the instruction. Stdout has no such lint.
- **Lost routes.** At HEAD, `git grep` finds no `.rs` or `.toml` citation of `command-parsing-home` or `format-classed-on-the-inventory`. They are reachable only from design documents, for example `docs/design/components.md`.
- **The owner's reasoning at retirement.** From `docs/plans/milestones/executable-methodology/transcripts/1.txt` at the parent of 25ec38900, L61–L63:
  - "I'm wondering if they truly carry anything of value that a comment in the code would not carry just as well."
  - "usually such rules are already recorded as design head, and the record search is meant to cover finding it. In principle every piece of work goes through grounding and design skill".
  - The assistant recommended dropping them and "move local traps into code comments".

  The adoption slice README at that parent, around line 73, says: "Put a trap beside the code that causes it, a caller contract on its API and a lasting choice in its design home."
- **The premises have since changed.** The seeded record search was retired in 5f883f650 (2026-12-19), and it never read code comments (2.8). Grounding is now an investigation method the reader chooses to consult. The good reasons for retirement remain: no automatic loading under other harnesses, and duplication. A comment cannot carry a trigger for an act that creates a new site.

### 2.6 `%%` comments in instruction sources: the link between instructions and design

- **Problem they addressed.** From the milestone `load-bearing-records`, 98b22e22b, and design `##shipped-text-line-comments` (`crates/agent-skills/docs/design/shipped-set.md` line 194 at v0.12.0): they give "the installed text what a comment gives code, the reason at the site it explains", so that "a decision about one instruction need not take a head". They "solve in good part the problem of design heads of the workflow bloated with details that … a local code comment would serve".
  - Line comments were chosen over HTML comments because the checker reads no reference inside an HTML comment.
  - content/ was put back in the walk so that the comments' citations are checked, at the cost of 36 repairs.
  - Maintainers read the shipped text with its comments and inlined fragments through `cargo x skill`, built on a shared placeholder reader (`##one-placeholder-reader-per-kind`). That command was retired with agent-skills in 25ec38900.
- **Volume.**
  - v0.12.0: 923 `%%` lines in 72 Markdown files under `crates/`, with 551 typed citations to 349 distinct targets (497 `design`, 15 `goal`, 12 `principle`, 9 `issue`, 9 `rejected`, …). They cited 257 of the 392 agent-skills design subjects.
  - 0f0fe26db: one `%%` line in `crates/*.md`. In `crates/methodology/src/guidance/*.txt` the only one is "%% Maintainer note removed during assembly." (`configuration.txt` line 23). There are no citations, although the assembler supported `%%` (`project.rs` line 157).
  - HEAD: 4 lines. Two cite `design@methodology@recognise-valuable-knowledge` and `recognise-design-work`, both in `crates/methodology/src/handbook/bundle/introduction.md`. That is 2 of 44 current methodology subjects.
- **Real use of reverse lookup.**
  - c590b21c7 split `design@agent-skills@adversarial-scoping`, and "the two `%%` comments citing it for that choice are re-pointed". The diff shows the `%%` lines changing in content/ and fragments.
  - `git log -G'^%% .*`design@' 4a7b000ad^..v0.12.0` over content/ and fragments/ finds 251 of the 575 commits that touched those directories.
  - `cargo klarch show design@methodology@recognise-design-work` at HEAD lists `crates/methodology/src/handbook/bundle/introduction.md:9`, so the route works again where comments exist.
- **Known failure modes.** Both issues were deleted in 1c50685b4 as "specific to retired obligations".
  - `a-comment-line-may-copy-the-argument-of-the-head-it-cites`: a routing reviewer cut five `%%` lines that copied their subject's argument. A subject reworded later leaves the comment arguing the old reason.
  - `a-maintainer-only-comment-of-the-source-gets-two-verdicts`: one rule capped maintainer comments at one sentence and another did not.

  The copy question is live again. `introduction.md` line 10 at HEAD reads "%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy." That restates the argument `design@methodology@instruction-rationale` gives for the same sentence. `instruction-rationale` asks for `%%` comments but does not say whether one may restate the subject it cites.
- **Earlier inventory.** The port inventory at the parent of 25ec38900 (`tests/baseline/setup.txt` lines 97–101) records "Carry … shared-text-fragment … shipped-text-line-comments … into normalized assembly … Keep comments out of delivery." The intent was to keep comments out of what is delivered, not to drop them. `tests/port.rs` checked only that each decision identifier appeared in some baseline file, so the loss of the comment *content* passed.

### 2.7 Design subjects naming tests

Fifteen distinct snake_case identifiers with four or more segments appear in backticks in HEAD's design documents (pattern ``` `[a-z]+(_[a-z0-9]+){3,}` ```). Fourteen name existing `fn`s and one is a lint name. Examples are `a_clone_that_converts_line_endings_holds_current_generated_files` and `gate_children_never_inherit_a_caller_exported_bootstrap`. At v0.12.0, 27 appeared, such as `a_crlf_checkout_ships_the_text_of_an_lf_one` in `##one-shipped-text-from-any-checkout`, together with "the first fails when `lf` is dropped". The links are unchecked plain text (see the item-name gap in 2.8), but all current ones still resolve by grep. This route runs from a design premise to the test that guards it, with the mutation that shows the test bites.

### 2.8 Blind spots of incoming references

1. **Walk exclusion of `crates/testing/tests`.** See `knowledge-architect.toml` lines 74–81 and `design@testing@test-files-outside-the-walk`. The exclusion exists so that rule-shaped fixture literals are not read. It also hides those files' comments: 171 lines with typed citations. Demonstrated: `cargo klarch show design@testing@binary-tests-in-testing` lists `crates/cli/tests/closed_stderr.rs:3` and two design lines, but not `crates/testing/tests/worktree.rs:2`, which cites it.
2. **Comments outside Markdown and Rust.** See `issue@model@references-are-read-in-markdown-and-rust-only`.
   - Outside plans and fixtures, 96 typed citations in 26 files are never read, for example `Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*.yml`, `clippy.toml` and `rust-toolchain.toml`.
   - Demonstrated: `design@knowledge-architect@scratch-removed-by-a-guard` is cited by `clippy.toml` and 11 `Cargo.toml` files, the sites that implement it. `show` lists none of them, only 7 Markdown sites.
   - Recorded incident, from the issue's own text: in the gates port to Windows and macOS, "the spec's list of the texts citing the decisions its work rewrote, taken from `show`, missed the comments of `.github/workflows/ci.yml` at two heads and of `rust-toolchain.toml` at one … four reviewers found them by grep".
   - Second incident: a `%%` line in a shipped JavaScript workflow held a `path` reference that no check read. Two review axes found it.
3. **No reference form names a Rust item.** See `issue@model@a-rust-item-named-in-prose-has-no-checked-form`. Two recorded incidents:
   - The `model` split on 2026-11-04 left stale module paths. Three wrong item names were found only by the code-claims reviewer.
   - In thaum's 0.9.0 module split the parent file survived, so `path` references beside moved item names still resolved. 84 rows of one record were re-pointed by a script.

   File lookup gives the wrong answer here, and silently.
4. **Search excluded comments; the actual incident.** `design@query@record-is-every-register-entry` (`crates/query/docs/design.md` at v0.12.0) kept code and agent-facing text out of the searched record. The stated premise was that "its reader is the session that edits that text and reads it whole".
   - Commit a2f2b6667 records the deciding search: "a grep of the design homes, the `rejected` homes and the scoped CLAUDE.md files for 'golden', 'snapshot', 'wording' and 'words of' returned no decision … It did not grep the comments of the code the subject touches, where the review before the merge found two tests that pin a repair line whole, and the reason the head did not weigh."
   - a78edfb97 records Q2, which reopened what the owner approved at Q1.
   - The analysis `docs/retrospective-reports/2026-11-16-knowledge-architect-mutation-survivors-klarch-workflow.md` at 3f03e53ff, section "grounding-skips-code-comments", summarises: "Q1 went to the owner on a premise the comment defeats; five reviewers found it".
   - *Inference:* knowledge at test sites governed a project-wide choice about how tests read texts. That falsifies the premise that only the editor of that code needs it.
   - The executable guidance at 0f0fe26db kept the lesson: `recording.txt` line 4 says "search … by wording in design, rejected, local text, code comments and `git log -G`". The current handbook has no counterpart: grep of `methods/` and `references/` for "log -G" or "code comments" finds nothing.
5. **Second incident in the same retrospective file.** "one implementing agent's grounding under the development skills did not read the entries citing the file it added tests to, among them an issue whose closing occasion the work met, found by three reviewers". The route existed; the reader skipped it. This is a lapse, not a missing mechanism.

### 2.9 The thaum precedent: a route back when an external text changes

See 1d94f7614, `tools/knowledge/`.

- Every quote of a Comprehensive Rule in documents *and code comments* was verified exactly against the pinned release. From `check/citations.rs`: "every quoted fragment matches the applicable release, exactly … this is the guarantee". A separate heuristic lint for unmarked rule numbers was "reported separately" so its false positives would not "erode trust in the guarantee".
- A test name could carry an identifier marker (`cr_…`) that owed a prose marker with its quote above it. See the open issue "An identifier marker is invisible unless it opens its identifier" in `open-issues.md` at 1d94f7614. Commit dfce0aa67 shows the use: test `cr_103_1_the_pregame_asks_a_side_through_a_player_still_in_the_game`.
- `rules/src/diff.rs`: "the dangerous case is not an edit but a **renumbering**, because every citation of a renumbered rule still verifies while pointing at different text. So a rule is matched by its body, not by its number."
- `check/changes.rs`: each release section in the changelog needs an interpretation, and each entry an `action:` from a closed list: `none`, `quote-updated`, `citations-updated`, `interpretation-revised`, `decision-reopened`, `code-change-needed`. "An empty interpretation paragraph is a rule change nobody has triaged, and that is a failure rather than a warning. The file is a work list with a completion check."
- Today only an issue remains: `issue@check@citation-regime-over-any-pinned-text`.

The thaum regime is the closest historical design to the plan's "Changing meaning under a stable slug can leave every reference valid". It gives three things: change detection by content, a list of affected citations, and a required disposition for each. *Inference:* a disposition vocabulary with a completion check could apply to incoming references when a design subject's meaning changes. It has not been tried on internal records.

A side lesson from the same lineage:
- The checker read Rust string literals as prose, which pushed authors to hide rule-shaped fixtures behind interpolated constants.
- c6feb81f0 unwound "37 interpolation sites … 22 name-bound constants", and 5b20bc31b neutralised fixtures.
- The open question `issue@model@string-literals-in-code-may-not-need-reading-at-all` remains, and the exclusion in 2.8 item 1 is its present compromise.
- *Inference:* mechanical reading of code text can distort code. This echoes model-recovery's "Removing backticks can silence an error and hide a relationship".

---

## 3. Code claim and test philosophy: what old rules gave and what remains

| Old rule (v0.12.0 unless noted) | Evidence behind it | 0f0fe26db | HEAD handbook / register |
| --- | --- | --- | --- |
| Three kinds of unreachable state: one made impossible by the language or a format (name the guarantee), one excluded by a validated boundary (test the refusal), one unreachable only in today's implementation (test it now). "Ask the boundary." | **Actual incident** in thaum, recorded in this repo at dfce0aa67: four guards were left untested as "unreachable", and one chooser question shipped untested although a concession (CR 104.3a) is reachable at any time. The call chain was verified. | Kept (`development.txt` line 8) | Absent from methods, references and the design register. `architecture.md` keeps "combinations with no sensible meaning" by construction. |
| Incompleteness is recorded, never encoded (no guard or refusal to mark unbuilt work) | Proposed mechanism: "deleting a refusal looks like relaxing a guarantee, so the session that finishes the work needs an argument it does not have". It originates in thaum (7ec5d40b9); no incident in this repo. | Kept (line 12) | Absent |
| Two kinds of comment: a doc comment for the caller (errors, panics, what it does not do); an inline comment for the next developer (intent, **domain of validity**). "Write the current intent, not the episode. A past-tense reference earns its place only where a reader would otherwise re-introduce the defect, and then it names the mechanism, not the fix." | From thaum (7ec5d40b9) | Condensed (line 12) | `implement.md` table of homes by the reader's question. The past-tense qualification is gone, and `guide.md` lines 46–47 still say "Current reality only: no history of changes outside a crate's CHANGELOG.md". That sits in tension with preserving failed attempts. |
| Each crate states its status in one crate-doc line citing the consumer-interface subject. No shims for internal items. | Owner report: agents built shims for internal interfaces (`%%` comment in `development/SKILL.md`, "the session assumed" the mechanism). | Kept (line 11) | The no-shim reasoning survives in `##consumer-interface-argued-from-goals`. The status-line convention is undelivered: 8 published crates created since 2026-12-17 (`agents`, `execution`, `claude`, `codex`, `journal`, `local-state`, `methodology`, `orchestration`) lack it in `lib.rs`. Their `CRATES-IO.md` pages say "internal". |
| Before removing code as unneeded, read its comment and introducing commit | Proposed mechanism (2.4) | Kept: "Preserve why the diff alone cannot explain a choice" | Generic: `principle@recover-the-problem` |
| Reversal check: "Search for the statement you are about to replace, not for a slug … grep … the comments of the code the subject touches, then `git log -G` … Say in the commit message what you searched" (`fragments/reversal-check.md`) | The incident in 2.8 item 4 | Kept (`recording.txt` line 4) | Absent |
| Code-claims axis: verify every statement about code in doc comments, comments, READMEs, design subjects, plans and commit messages against the tree; check that interface docs are complete | 346 commit messages mention the axis. Sampled yields: "38 confirmed, none wrong"; "44 confirmed … 2 imprecise"; "one wrong and two imprecise of 20"; "33 confirmed, 1 wrong, 3 imprecise, 4 neighbours"; "46 confirmed, 7 imprecise". Item-name errors (2.8 item 3) were found only by this axis. | Review roles condensed | No dedicated role. `knowledge.md` checks the grounds of claims; `correctness.md` traces behaviour. |
| Spec-first: derive what the specification requires before reading code, read the project's stated departures first | thaum rules-first axis; `principle@reviews-judge-by-the-writer-s-criteria` | Kept | `roles/specification.md` keeps it, without the stated-departures step |
| Mutate traps: `--build` probe required; `-- --exact` (a filter that matches no test reads as SURVIVED); exit code ≠ verdict | Operational | Kept (line 5) | `oracles.md` keeps "confirm the selected test actually ran … Read the verdict separately". The binary-probe trap survives only in testing code and design. |
| Default code shape shared by writer and reviewer through one fragment (`default-code-shape.md` hosted by the development skill and the code-shape reviewer) | Design `##shared-text-fragment`: a pointer costs "a decision to fetch it, which the owner reported sessions are likely to skip", and about 35 tripwires broke a standard reached only by a pointer (provenance in the deleted spec, `docs/plans/specs/tripwire-standard.md` at the parent of 79c923922) | Partly | The handbook uses fragments only for the shared "findings" paragraph of review roles. Implementer and reviewer no longer read a shared code standard. This relates to the plan's Stage II problem "Inconsistent criteria can produce repeated repairs". |

Further counterevidence on refusals and tests:
- The implementation-practice plan at 0f0fe26db reports thaum's untrusted state reader with "327 refusal sites across 30 files". It attributes the growth, in the owner's account, to goal wording and repeated adversarial findings, and adds "The counts alone cannot establish that cause".
- *Inference:* the "validated boundary → test the refusal" kind can encourage refusal growth unless the capability itself is questioned. The current `implement.md` paragraph on fixes accumulating at a boundary addresses this.

---

## 4. Counterevidence and limits on the value of the old conventions

- **Instructions lapsed even when present.**
  - The incidents in 2.8 items 4 and 5 happened while the primer, the reversal check and the development skill were all installed. Reviewers caught them: five reviewers in one case, three in the other.
  - `.knowledge-architect/open-issues/a-rust-edit-inside-another-task-is-made-without-the-development-skills.md` at the parent of 1c50685b4 records six small Rust edits made without the development skill. Mostly "nothing followed from it".
  - The value lay in *the knowledge being at the site and checkable*, not in a reading instruction alone.
- **Maintenance cost.** `%%` comments changed in 251 of 575 commits touching shipped text. Copies drifted (2.6). Recorded mutations went stale (2.3). The old rules also produced issues about their own ambiguity.
- **Citing code from new components was never mandated.** It lapsed under the old regime too (2.1).
- **The owner's position at retirement** (2.5) rested on a reasonable premise for most traps. Most were successfully moved into comments by 08d9012a2.
- **Over-production risks were documented** (2.3 and section 3). The handbook's move from blanket requirements to purpose-driven verification is supported by evidence, not merely by a preference.

---

## 5. Implications for the decisions in the plan

These are tied to the open items in `docs/plans/engineering-knowledge/`.

1. **"Keep a route back from change" (model-recovery).**
   - Add the blind spots in 2.8 to the decision. A route that silently omits test files, TOML, YAML and Rust items will mislead a maintainer who trusts `show`.
   - Options: count the unread tracked files that match the identifier, as the retrospective proposal in `references-are-read-in-markdown-and-rust-only` suggested; read TOML and YAML comments; or state the limits wherever reverse lookup is taught.
   - The thaum disposition-with-completion design (2.9) is a concrete precedent to consider for meaning changes under a stable slug.
2. **`design@methodology@code-change-reads-its-record`.**
   - Add the actual incidents a2f2b6667/a78edfb97 and 63b674506. They show (a) that comments hold choice grounds a design-only search misses, and (b) that issue citations reach workarounds outside the fixed file.
   - Re-examine the premise that only the editor of a site needs its comment.
   - Restore the commit-message route (`git log -L`, blame, `git log -G`) in investigation guidance, since implementers are told to put reasons there.
3. **Instruction rationale (`%%`).**
   - Decide whether a `%%` line may restate its subject's argument; the closed issue's question has returned (2.6).
   - Consider a maintainer view that shows a passage with its comments and inlined fragments, as `cargo x skill` once did.
   - Migrating "each aspect" should expect to recover from the v0.12.0 `%%` corpus. With 551 citations it is the densest mapping from wording to reason that ever existed. The port test checked only identifiers.
4. **Act-triggers that a comment cannot carry** (2.5): adding a command, a test of a command's output, a dependency, an output site, a finding. Decide where such prospective triggers live: a design subject at the registry point, a lint (as `print_stderr` did), a checklist in `development.md`, or none. This is evidence for the Stage III/IV problem "A trigger that requires knowledge taught inside the method can fail before the first read".
5. **Code-side conventions to examine.** Each was useful, has evidence, and is now absent:
   - the unreachable-state triage, which has an incident;
   - the qualification on past-tense comments, now contradicted by "Current reality only";
   - the crate status line, a measurable lapse;
   - recording a mutation that was run where the test's reader can find it, without reinstating a blanket requirement;
   - citing a component's own design from its code, which matters for the 22 unreferenced subjects.
6. **Review (Stage II).**
   - The code-claims axis has a documented yield, especially "imprecise" verdicts and item names.
   - The shared writer/reviewer code-shape fragment speaks to "inconsistent criteria".
   - The spec-first role lost the step "read the project's stated departures first".

---

## 6. Uncertainties and coverage gaps

- **Thaum.** Its history, `e98e296` and its untrusted reader are not in this repository. The origins of "incompleteness never encoded" and the comment-species rule can only be dated to 7ec5d40b9, which forked them. dfce0aa67 is the one thaum incident visible here.
- **Session transcripts and the journal** were not consulted. Whether sessions actually ran `show path@…` cannot be established from git. Only two commit messages mention it: 0d4f45b83 and d3a83ab8d.
- **Retrospective analyses.** I searched the deleted analyses at 471d7f334, 3f03e53ff, 6b2ceac8e, e8562915e, a9e3b3c94, cebb978a0, 9cb760a34 and d18f3e6ae by keyword only. The received retrospective files themselves were read only where an analysis quoted them. Other incidents may exist under different wording.
- **Counts are grep approximations.**
  - Mutation records span lines; I report a narrow and a broad pattern.
  - The citation count in `crates/testing/tests` counts lines.
  - The 40–70% coverage figures used `cargo klarch show` per subject at HEAD, with the binary built from this checkout (`klarch 0.12.0`).
  - The "251 of 575" commit count uses `-G`, which also counts comment removals.
- **Owner exchanges.** I read only the executable-methodology transcript excerpt L60–L63. I did not compare other owner exchanges with the retirement decisions.
- **v0.12.0 design files.** I did not read every one. I read in full or in part `project-configuration.md`, `development.md` (headings and the first heads), `shipped-set.md`, `owner-and-intent.md` (`##local-intent-binds`) and `documents-point.md` (`##a-reference-claims-a-revisit`). I read the remaining agents and skills only where they bore on code.
- **Rustdoc.** I did not test docs.rs rendering or verify the status-line requirement against `CRATES-IO.md` design. I checked lints only in `Cargo.toml` (`missing_docs`, `missing_errors_doc` and `missing_panics_doc` at warn; `print_stderr` at deny).
- **Model-recovery's own measurements** were not re-run, for example the 617-subject heading count and the partition split.

---

## Appendix: commands used

```sh
# %% lines and citations
git grep -h '^%%' <rev> -- 'crates/*.md' | wc -l
git grep -h '^%%' <rev> -- 'crates/*.md' | grep -o '`[a-z]*@[^`]*`' | wc -l
git log --format=%h -G'^%% .*`design@' 4a7b000ad^..v0.12.0 -- crates/agent-skills/content crates/agent-skills/fragments | wc -l
# code citations
git grep -h -o '`design@[^`]*`' <rev> -- '*.rs' | wc -l
# per-subject reverse lookup
cargo klarch show design@<component>@<id> | sed -n '/referenced at/,$p'
# issue closures that removed a citing .rs line
git log --diff-filter=D --format=%h -- '*open-issues/*.md' | while read c; do for f in $(git show --diff-filter=D --name-only --format= $c | grep 'open-issues/.*\.md$'); do id=$(basename $f .md); git show $c --format= -- '*.rs' | grep -q -E "^-.*issue@[a-z0-9-]+@$id" && echo "$c $id"; done; done
# scoped triggers
for f in $(git ls-tree -r --name-only 25ec38900^ | grep -E '^(crates|tools)/.*CLAUDE\.md$' | grep -v tests/projects); do git show 25ec38900^:$f | tr '\n' ' ' | grep -o -E '(Before|After) [^.]{0,140}`(design|path)@[^`]*`'; done
# unread citations outside md/rs
git grep -h -o -E '`(design|issue|principle|assumption|goal|rejected|tripwire)@[a-z0-9@-]+`' HEAD -- ':!*.md' ':!*.rs' ':!crates/testing/tests/projects/**' ':!docs/plans/**' | wc -l
```
