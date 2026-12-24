I found four mechanisms that were lost, weakened or obscured. Three of them come from the HEAD rewrite of the handbook. I didn't run `check`, and HEAD here has only four crates (`query`, `methodology`, `model`, `check`), so anything about "nothing in HEAD" means this snapshot only.

**1. The rule against bare pointers is kept in code but broken in HEAD's own docs**
- **Observed:** The code still enforces it. `HEAD/crates/check/src/check/citation_free.rs:12-14,29-32` says "Never keep the span with its backticks removed", and a test still relies on it (`HEAD/crates/check/src/check/references/tests/paths.rs:386-387`). HEAD keeps the rule as `##plain-text-is-no-repair` (`HEAD/docs/design/tools-and-workflow.md:338-348`).
- **Observed:** HEAD issues contain 137 quoted or "former" pointers across 24 files, which no check reads. For example, `HEAD/crates/check/docs/open-issues/pointers-written-bare-to-clear-a-finding-reach-no-check.md:49-50,82` writes decision “plain-text-exceptions”. In v0.12.0 the same spots were checked references (`v0.12.0/.../pointers-written-bare-...md:50-51,84`). That target still resolves at HEAD as `design@methodology@plain-text-exceptions`.
- **Former intention:** the allowed exceptions were a closed list (heading of `v0.12.0/crates/agent-skills/docs/design/documents-point.md:86`). HEAD's version is a vague test of whether "the spelling is evidence" (`HEAD/crates/methodology/docs/design/project-knowledge.md:138-142`).
- **Inference:** the rewrite reproduced the bypass that issue documents, on a large scale.

**2. Rejected designs are still checked in code, but HEAD no longer uses the register**
- **Observed:** The orphan check and its tests survive (`HEAD/crates/check/src/check/references/tests/rejected.rs:19,116`). HEAD has no `rejected.md` at all. `##orphan-rejected-entry` is recast as a migration-only check that tells writers to "retire the separate entry" (`HEAD/crates/check/docs/design/registers.md:28-40`). In v0.12.0 the check made every losing alternative reachable from the decision that beat it (`v0.12.0/crates/check/docs/design/registers.md:48-67`).
- **Ghost reference:** the rejected entry `##verdicts-verified-in-the-workflow` is defined only in `v0.12.0/crates/agent-skills/docs/rejected.md:856`. At both 0f0fe26db and HEAD it appears only as plain text, rejection “verdicts-verified-in-the-workflow”, with the condition "a shape that brings it back needs a new argument" (`HEAD/crates/methodology/docs/open-issues/a-searcher-misjudges-an-entry-the-work-contradicts.md:122-124`). That condition can no longer be checked against any definition.
- **Lost:** a way to cite a losing alternative that is checked and that a tripwire can watch.

**3. Record search that followed citations is retired, but a deferral still depends on it**
- **Observed:** 0f0fe26db searched one citation hop in both directions from the work's starting entries. It also pulled in the issues and tripwires that cite those entries (`0f0fe26db/crates/query/src/selection.rs:5-14`, `##seeded-selection` at `0f0fe26db/crates/query/docs/design.md:155`). HEAD replaces this with plain partitions and states why: "Neither the scope nor the reading obligation can be inferred reliably from a fixed number of citation hops" (`HEAD/crates/query/docs/design.md:133-146`).
- **Observed:** `HEAD/crates/query/docs/open-issues/no-command-lists-the-standing-entries-citing-a-set-of-entries.md:23-24` still says the search "no longer needs it" because `worklist --seed` marks citing entries. HEAD has no worklist, so that reason is obsolete.
- **Inference:** finding the standing entries that cite a changed decision is now done only by hand with repeated `show` runs. The same issue documents people writing scripts for exactly that (lines 39-57).

**4. Obsolete or misleading citations that still pass the checker**
- **Observed:** the issue at `HEAD/.../a-searcher-misjudges-...md:126-127,134` sets its re-entry point on the former decision `worklist-bound-is-40000-words`. The bound behind that decision is gone (`##worklist-bound-is-40000-words`, `0f0fe26db/crates/query/docs/design.md:716`), so the re-entry point is obsolete.
- **Observed:** the same file, at line 32, places a test in `path@check@src/check/references.rs`. The test now lives in `tests/paths.rs:386`.
- **Inference:** a path reference only proves the file exists, so a stale location still resolves. Field evidence the old rule against bare pointers was built on: in the pointers-written-bare issue, the plan-file migration had already done the deletion twelve tripwire horizons were waiting for, while `check` passed (lines 117-128).

**Uncertain:** HEAD `crates/query/CHANGELOG.md` has an empty "Next release" and no entry for removing `worklist`. The removal may be recorded in a crate this snapshot doesn't include.

**Worth restoring, in my view:**
- Checked citations in the migrated issues wherever the target exists.
- A closed list of exceptions to the bare-pointer rule.
- A "cited by" listing over a set of entries.
