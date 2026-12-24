# Interpretation of the checker promise after goal revision

Operation `11c6bfe9ab6b0f18a1fa4de7612a1947`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at e722facb5, compared with eef159e29.

The migration is largely sound. I found five problems, none of which needs a redesign. The first two matter most, because each lets a reader trust a passing check further than it supports. The checkout is restored and nothing is still running.

## Findings

### 1. The qualification moved into the exploration principle now suggests that checking is enough
**Demonstrated.** `reading-explanations.md` ("What can callers rely on today?") and the generated `docs/principles.md`.

The new text says to "check the record before relying on those operations for a complete answer". The limits on that advice stay in the sibling section "Why require the whole project?": excluded files contribute no citations, and a valid record can omit a dependence. `show principle@validate-before-exploration` prints neither limit. This is the same delivery gap the commit set out to close.

A real case on this tree:
- `show design@model@no-check-below-the-model` prints "referenced by nothing", and `check` passes.
- `crates/testing/tests/dependency_rules.rs:24` cites that subject as the claim its test protects. The manifest excludes that directory.
- I deleted the subject and `check` still passed.

A contributor following the extracted principle could therefore remove a subject that a test relies on. The status note itself is accurate and does reach readers through `show` and the generated collection.

### 2. The opt-out subject presents legacy mode as a format choice and does not face its own objection
**The behaviour is demonstrated. How a reader would take it is my inference.** `check/docs/design/run-model.md:63-79` and `:182-190`.

The new opening argues against a switch that "suppresses the next failure in an unrelated file". The next section then describes `legacy-records` as "choosing a supported format". The mode has exactly the effect the opening warns about:
- **New records:** I added a new design subject with no internal heading, and `check` passed. The deferral covers new work as well as the old backlog.
- **Old issue forms:** a new issue in the retired form (`kind: deferred`, Summary and Details) also passed.

`meaning-of-a-pass` mentions only missing headings and instruction pointers. It leaves out old issue forms and kinds, retired registers and leftover index files. Neither subject cites `design@model@record-migration-window`, which holds the reasons for accepting the window. The recovery report recommended naming the window as "a deliberate tree-wide exception", and that wording was not carried over.

A reader could conclude that the window tolerates only old material, or cite this subject to justify another tree-wide deferral as a "format". Pointing to `klarch migration` limits the harm, since that inventory does cover the omitted categories.

### 3. The new reason in `components.md` describes something the Git crate deliberately allows
**Demonstrated.** `docs/design/components.md:11-14`.

The replacement says that without the crate's environment handling "a command could read the index of another checkout while reporting on this tree". That sentence follows a citation of `design@git@index-file-variable-kept`, which keeps `GIT_INDEX_FILE` so that commit hooks judge the right tree.

I pointed `GIT_INDEX_FILE` at a modified copy of the index. `check --staged` read it and reported two findings, while the normal index passed. The hazard actually prevented is a `GIT_DIR` naming another repository, as `repository-variables-dropped` explains.

A maintainer who trusts the new sentence could see the retained variable as a bug. Dropping it would break checking under `commit -a` and `commit <paths>`.

### 4. The shortened "No entry yet" issue lost a dependency that still exists
**Demonstrated.** `create/docs/open-issues/a-new-register-home-still-says-no-entry-yet-after-its-first-entry.md`.

The old issue warned that `design@model@nothing-of-a-project-is-compiled-in` describes the starting text as saying "that it holds no entry yet". That wording is still at `model/docs/design/the-crate.md:182-185`. The issue no longer mentions it, so someone following the new Lead would change `home_text` and leave the design subject false. `check` cannot catch that.

The rest of the rewrite matches `home_text` today. I found no surviving copy of the setup guidance the old issue also cited, so dropping that part looks right.

### 5. The audit issue sends readers the wrong way and blurs old and current reasoning
**Demonstrated, minor.** `methodology/docs/open-issues/audit-axes-beyond-the-design-record.md`, "Why it matters".

- "The earlier proposals below" are above it. Only "Possible resolution" follows.
- It calls them "review axes", but the material describes *audit* axes and distinguishes the two.
- Today's rationale now sits among the historical sections with nothing marking the change of period.
- The lead about reusing the design-record preflight for the self-consistency axis was dropped without explanation. That may be deliberate, as the workflow is retired.

## Lower-priority observations

- **The integrity goal has lost its design citers.** `show goal@documentation-stays-consistent` now lists only six issues. The recovery report judged that the commit-citation check, the failed-tool subject and the release-note cost could still cite it. The local reasons stand without the goal, so this is a discoverability cost. `recording.md` does not say why the author departed from the report.
- **The reason in `a-wrong-declaration-is-a-finding` changed.** The old text rejected a load failure because a run that reports nothing reads as conformance. The new text argues against silently ignoring a declaration and against stopping at the first error. Both are sensible, but the original comparison is gone and nothing marks the new one as later reasoning.

## What held up

- **Deleting the opt-out issue:** justified. The goal clause and the competing readings it compared are gone. The live question moved to `visibility-of-deferred-checks`.
- **The 562 count:** correctly tied to the PR 172 tree and qualified. This revision gives 559 in both strict mode and the inventory.
- **The commit-citation rationale:** the new explanation is stronger than the old appeal to the goal, and it keeps the fast-forward and rebase distinction.
- **Other issue repairs:** in the linked-manifest, unread-changelog, staged-index, backslash, ignored-path and per-clone-exclude issues, the diagnosis survives the edit. I did not reproduce those defects.
- **Plan history:** all 96 study revisions match the 99-commit contribution by tree and title. The reviewed PR head and the merged revision have identical trees.
- **Raw reports:** the plan says which revision they examined and presents the agreed-design question as open. Their proposals do not read as adopted policy.

## Coverage limits

- I read the full diff, the three reports, most of the citers of the two central checker subjects, and the summary reply for the consistency-goal report.
- I did not compare the three committed reports with their original supplement files, so I cannot confirm they are verbatim.
- I did not reopen the owner transcript. Owner quotations are checked only against the reports.
- I did not run the test suite, look at Thaum or try a fresh reader.
- I did not confirm the "250 working commits" figure or that the original branch is still available.
