# Knowledge review of the structural switch: what arrived

Revision `f2b6d257c`, compared with `e62b7a486`.

## Conclusion

**The record itself converted without loss.** I found no lost subject, context, reliance or declaration.

**Guidance around it is still partly on the old layout.** The most consequential cases:

- The shipped recording method gives two heading levels for the same thing (finding 1).
- The CLI README tells authors to write into a generated file, where I reproduced the text being lost (finding 2).
- Adopters with a released directory layout get a wrong repair (finding 3).
- Several current design subjects describe the retired registers, groups and converter as live (finding 4).

`cargo klarch check` passes on the tree because every citation in those passages still resolves.

## What withstood checking

I wrote a separate comparison that does not use the project's parser.

| Property | Result |
| --- | --- |
| Subject identities | 670 before and after. None were lost, added or duplicated, and all moved from level three to level two. |
| Bodies | Apart from heading depth and reliance syntax, 11 subjects differ. All 11 explain the change itself. |
| Reading order | Identical in all 25 registers, following the maps in both revisions. |
| Inherited context | Every subject still receives all its earlier area and group introductions. Apart from headings, only the "level-three" and "first group" wording changed. |
| Reliance | 445 statements with the same source and target. None moved from a subject into an embedded declaration. |
| Declarations | 15 principles and 8 assumptions, matching the 23 earlier drafts. The generated copies match the live queries. |
| Retired principles | No citation to the 17 retired identities remains outside the plans. |

I also tried ownership in a fixture:

- A bullet in a subsection of a principle belonged to that principle.
- A bullet after a sibling heading returned to the subject.
- Reverse lookup showed both sources and the explanation.

The scope of the old principles is now prose, as intended. The two old register introductions survive in condensed form. The distinction between a justified departure and reconsidering a principle is kept.

## Findings

### 1. The recording method contradicts itself on heading levels (defect, ships to adopters)

**Where:** `crates/knowledge/methodology/src/handbook/bundle/record.md:241`, published at `.knowledge-architect/handbook/methods/record.md:233`.

It says each subject needs "at least one internal heading at level four to six". The table later in the chapter says sections start at level three, and the worked example uses level three. The sentence was correct when subjects sat at level three.

**Consequence:** This is the instruction contributors will follow while adding the missing headings to 567 or so remaining subjects.

- A subject with only a level-four heading passes the strict check, so nothing reports the skipped level.
- A principle written at level four does fail, with "misplaced or unsupported marker". That message does not name the right level.

### 2. The CLI README sends shared premises to a generated file (defect, reproduced loss)

**Where:** `crates/cli/README.md:383-386`.

> The generated reading copies start empty. Record premises shared by several decisions there.

I added an assumption to `docs/assumptions.md` in a new project. `check` reported the file out of date and advised `klarch generate`. Running that deleted the assumption without a further warning.

The file's own notice says to edit the cited subjects, which lowers the likelihood. Someone following the README and then the checker still loses uncommitted text. The original sentence was about an authored home, and only its first half was updated.

The next sentence, that an existing home directory takes priority over a single file, is also false for assumptions. See finding 3.

### 3. Directory-shaped principles get a wrong repair (defect in migration direction)

Version 0.12.0 released `docs/principles/` as a valid home, and this repository used it at that tag. I tried that layout with an otherwise current fixture.

- `check` reports each old principle slug. It says the anchor's heading registers are "goal at level 3, in `goals`; move it there, or delete it".
- Following that turns defeasible guidance into an owner commitment, or removes it.
- An authored `docs/principles.md` gets the correct advice: preserve the guidance in design subjects and move the original aside.
- A `part/docs/principles.md` inside a component gets the same generic message without mentioning design subjects.

A related gap is silent. An existing `docs/assumptions/README.md` holding prose without slugs is ignored. `init` writes `docs/assumptions.md` beside it and passes.

The changelog and checker README mention moving originals aside, but name only the two single files. Manual upgrading is intended, so the problem is the wrong direction, not the missing automation.

### 4. Current design subjects describe retired mechanisms as live (defect in the record)

These are maintained design subjects in the present tense, not historical notes.

| Location | What it says | What the code does |
| --- | --- | --- |
| `design@model@an-entry-is-a-heading-at-the-register-level` | Design, principle and assumption entries sit at level three. Areas group level-three subjects under level-two headings with group identifiers. | Subjects are level two and groups are retired. |
| `design@model@two-segment-ids` | Area and group names share a namespace. | `design-group` is refused as retired. |
| `design@model@record-migration-window` | The legacy flag reads "earlier design homes". | With the flag on, `docs/design.md` and level-three subjects both fail. Only missing internal headings are deferred. |
| `design@check@heading-register-two-shapes` | Design gets a stricter rule after the compatibility window and checks group identities. | The layout rule applies immediately. |
| `design@check@design-layout-migration` | Describes a design conversion with preview and application. | `migration design` no longer exists. |
| `design@create@init-keeps-existing-files` (`crates/create/docs/design/general.md:129-143`) | Leave conversion to "the dedicated migration command", and start the assumptions home "in either shape". | There is no such command. A directory is ignored and an authored single file is refused. |
| `design@model@registers-are-declared`, `design@model@components-carry-the-same-documents`, `design@model@anchors-are-components-and-locations`, `design@model@a-component-carries-what-a-project-attaches`, `design@model@nothing-of-a-project-is-compiled-in`, `design@create@component-command` | Principle and assumption are registers or homes carried by the root. | Only `goal` is a root register. Declarations can live in any component. |

**Consequences:**

- `registers.md` in Model contradicts itself. `establish-subject-structure` correctly limits the legacy flag to missing headings, while `record-migration-window` in the same file says otherwise.
- Someone planning to retire the legacy flag could keep or restore support that has already gone.
- The six root-home passages cite `design@model@design-principles` for their claim. That subject was rewritten to argue the opposite, so the links resolve but no longer support the text.

`design-layout-migration` still holds one useful idea: a mechanical move cannot judge how to split by topic. `principle@migration-by-hand` covers the wider reasoning. Check that before deciding whether to rewrite or retire the subject.

Code comments on `PRINCIPLE_REGISTER` and `ASSUMPTION_REGISTER` in `crates/knowledge/model/src/manifest.rs:88-92` repeat the old claim. `ForeignRootHome` in `tree/finding.rs` still carries repair text for both kinds. It appears unreachable now that only `goal` is root-scoped, but I did not prove that.

### 5. Upgrade notes lost some useful direction (risk)

The switch removed notes that no longer apply, which is right. Two remaining needs are now hard to recover from the changelog.

- **Commit ordering.** The old text explained that `commits` judges every commit in its range with the current checker, so the pin and converted homes belong in the first upgrade commit. The plan and legacy-flag entries still mention the first commit. The design and principle entries do not, although design layout errors are not deferred by the flag.
- **Reserved names.** Model's changelog said to rename anchors or registers called `design-area` or `design-group`. It now says "Reserve area citation kinds for navigation", which does not tell an adopter what to do.

I did not run a multi-commit upgrade. Doing so with `commits` would settle the first point.

### 6. A few plan and issue directions no longer work (minor)

Most plan history is clearly marked, and `recording.md` states the current position accurately. These passages could still mislead:

- `recording.md:175` and `first-contact.md:494` ask readers to keep in view, or apply, a "former principle" that no longer resolves. The reasoning lives in `design@knowledge@preserving-understanding`, `design@knowledge@design-subjects` and the methods.
- `recording-foundations.md:75` says "In this checkout" `klarch show register@principle` gives an inventory. That command and `partition principle` now fail. Lines 202, 249 and 585 say the old registers still govern. The page opening sends readers to the summary first, which limits the harm.
- `issue@query@the-selection-could-follow-the-relies-on-lists-alone` proposes following `**Relies on:**` lists, now a retired label. The question still stands for `relies-on` bullets.

## Expected and not reported as defects

- 567 lines in the migration inventory point to design files, nearly all of them subjects without internal headings. This is the agreed legacy exception.
- Mechanical area names such as `general/` and repeated titles such as "Design" are editorial work for the subject-by-subject recovery.
- Old terms in `recording-conversion.md`, the navigation trials, `material/` and released changelog entries are history.

## Suggested order

1. Correct findings 1 and 2 first. Each is a small wording change, and both affect the next contributor.
2. Fix the diagnostic in finding 3 before adopters upgrade.
3. Revise the subjects in finding 4 together, since they share one changed premise. Searching for citations of `design@model@design-principles` and `design@model@assumption-register` finds most of the root-home claims.

## Coverage and limits

- I compared every design subject mechanically. I read in full only the changed subjects, the Model and Check register designs and the passages found by searching. Other current subjects may describe the old layout in words I did not search for.
- I did not reassess whether the retired principles deserved retirement, or whether each preserved reliance is justified. Earlier reviews covered the dispositions.
- I sampled the live queries and tried fixture projects with the branch's release build. I did not run the test suite, review the Rust changes for correctness or test on Windows.
- I formed the findings before consulting the session transcript. I then read only its closing exchanges, which report the same 670, 445 and 23 counts. I did not read the three earlier foundations reports in full, though searches showed me excerpts.
- The project files in the checkout are unchanged and nothing is still running. The comparison scripts are in `supplements/` as `cmp.py`, `residual.py` and `context.py`. Run them from the checkout.
