**Verdict:** the increment carries out Q1187–1190, and the new advice worked on a real compatibility decision. No finding blocks it. I would repair findings 1 and 2, because they leave the lint record inaccurate. Findings 3 and 4 are gaps in the advice.

Handbook paths are relative to `.knowledge-architect/handbook/`.

## The trial

**Decision:** what must someone upgrading from v0.12.0 change because of the model crate's new design types? I followed "Who relies on this interface?" in `methods/implement.md`.

| Question | What I found |
| --- | --- |
| Visibility | `DesignRegister`, `DesignHeading` and `DesignSubject` are public in `model`. |
| Intended audience | `design@knowledge-architect@this-repository-s-consumer-interface` calls `model` internal except for re-exported items. These three names are absent from the facade's path list and from the `cli` and `check` crate roots. |
| Released baseline | None of the three exists in any Rust file at v0.12.0. They arrived in `172f0e760`, and no tag contains it. |
| Conclusion | Released users have nothing to migrate for these types, unless someone relies on an unreleased build. |

`crates/knowledge/model/CHANGELOG.md` nevertheless has "Migration, major" entries under "Next release" telling callers to adapt to them (lines 26, 33, 38 and 51). This is the invented migration the chapter warns about.

These entries predate the increment, and the plan already schedules a check of accumulated entries against the released version. Treat them as a concrete lead for that work. Some of them also cover other changes, so check each part before removing anything. `Shape::Directory`, by contrast, did exist at v0.12.0, so its removal is a real change from the release.

## Findings

### 1. The new lint rationale doesn't fit the maintenance tool it names
**Demonstrated inaccuracy, low to medium.** `docs/design/build-and-tests.md:143-157`

- **Claim:** lints cover every crate, "including the unpublished maintenance tool", because "a developer in another crate needs to know about errors and panics".
- **Problem with the reason:** `xtask` has only binary targets and no other crate depends on it. The old text gave the shared lint table as the reason for `xtask`, and applied the caller argument to crates that others depend on.
- **Problem with the effect:** `pub fn run` in both `tools/xtask/src/gates.rs:43` and `mutate.rs:11` has no documentation. `cargo clippy -p xtask --all-targets -- -D warnings` still passes. In a small test crate, the lints fired on a public function at a binary's root but not on one in a private module.
- **Related older claim:** `design@knowledge-architect@doc-lints-table` says `xtask`'s public items "are documented as a published crate's are". That is false today and was left in place.
- **Consequence:** a maintainer could believe the lint protects `xtask`, or remove `xtask` from the policy once they see the stated reason doesn't apply.
- **Possible repair:** give the shared table as the reason for `xtask` and keep the caller argument for library crates. Say that the lints reach only externally visible items.

### 2. A sibling record still credits setup with lint requirements
**Demonstrated omission, low to medium.** `crates/gates/docs/design/general.md:17-21`

- **What remains:** the subject says consumer-facing crates' documentation lints need the clippy gate. It also ties `clippy::undocumented_unsafe_blocks` to crates that deny unsafe code, "per setup guidance".
- **Evidence:** the current `references/setup.md` mentions neither lint.
- **Consequence:** this is the kind of claim Q1190 set out to correct. The plan now says "Q1190 corrected that claim", so a later reader may stop looking.
- **Limit:** the general advice to keep a gate that something relies on still holds. Only the attribution is stale.

### 3. The section finds who is affected but not what may follow
**Credible risk, medium.** `methods/implement.md`, "Which version will people upgrade from?"

- **The gap:** the example stops at "miss the people still using A" and suggests trying a released file. It doesn't say that a documented break can be right when nothing was promised.
- **Two readings:** one contributor writes a reader for A. Another writes a migration note. The text supports both.
- **Why it matters:** `docs/principles.md:54` records the owner repeatedly seeing agents treat compatibility as required without a commitment. In this 0.x project, a break with migration instructions is often the right answer.
- **What limits it:** the Compatibility row sends readers to the project's policy. The architecture reference covers a promised format and a disposable one, but not a released format in use with no promise.
- **What could be lost:** the plan lists the options as "preservation, a diagnostic or explicit migration advice". That list appears in neither the chapter nor the design subject.
- **Possible repair:** add those three options with the condition for each.

### 4. Someone writing only release notes is unlikely to reach the baseline advice
**Credible risk, low to medium.**

- **Route:** the AGENTS.md entry for Implementation mentions code, tests, builds and configuration, not changelogs or migration. The chapter's opening sends documentation-only edits to Recording, which has no released-baseline advice. Contribute has none either.
- **Consequence:** an adopter preparing a changelog after the code has landed could miss advice written for that task.
- **What limits it:** this repository has its own changelog rules, and authors who write entries alongside code will see the chapter.
- **Possible repair:** add a short cue in the catalogue description or in Contribute.

### 5. The plan reads as if the design subject holds the four questions
**Minor, low.** `docs/plans/engineering-knowledge/implementation.md:326`

The plan says Implementation introduces "the four questions in `design@methodology@consumer-interface-argued-from-goals`". That subject covers visibility, use and transition but never sets out the four-way distinction. The full set is in Implementation and the architecture reference. Either reword the plan or add a sentence to the subject explaining why the four are kept apart.

## Q1187–1190

| Agreement | Result |
| --- | --- |
| Q1187, four concepts | Present as questions. The Rust re-export example stays in the architecture reference. |
| Q1188, coordinated change by default | Present, with a concrete need and a removal condition for adapters. |
| Q1189, released baseline | Present, including unreleased deployments, earlier supported versions and first releases. |
| Q1190, caller documentation and lints | The guidance is present and lint choice is left to adopters. The record is only partly corrected (findings 1 and 2). |

## What held up

- **Caller exercise:** I wrote an import whose documentation satisfied all three lints but didn't mention partial writes. After a failure it held `[1]`, and a retry gave `[1, 1, 2]`. This supports the claim that lints can pass while a needed promise is missing.
- **Lints and re-exports:** warnings appeared in the defining crate, not the re-exporting one, as the design says.
- **Internal-only searches:** the text warns that a project may promise compatibility for every public item, so finding only internal callers doesn't settle the matter.
- **Removed paragraph:** old files, commands, outside callers and adapter removal are all still covered.
- **Generated handbook:** it matches its source apart from maintenance comments, link paths and the local Rust addition. `cargo klarch check` passed.

## Difficulties with the assignment and tools

- **Journal helper:** `./journal` exists only in scratch. My first calls failed because my shell had moved to the checkout.
- **Transcript range:** the pointer to line 88900 was accurate. The exchange is at L88904–88977.
- **Refused command:** a combined command to strip a doc comment and run Clippy was denied by the permission mode. It wasn't needed, because the undocumented functions already existed.
- **Scratch folders:** `inputs/` was absent.

## Coverage and limits

- I read the full diff, the Implementation method, the architecture and setup references, the affected design subjects, the owner exchange and two earlier reviewer reports. I read only part of the authoring method, the release changelog and the plan.
- Because the scope was this checkout, I didn't look for adopters using unreleased builds. The trial's conclusion depends on there being none for these types.
- I ran neither the full gates nor the methodology tests, and I didn't generate an adopter project.
- No other agent tried the guidance. Findings 3 and 4 show what the text permits, not how often readers go wrong.
- I deleted my test crates. The checkout has no source changes, nothing is still running, and I launched no paid work.
