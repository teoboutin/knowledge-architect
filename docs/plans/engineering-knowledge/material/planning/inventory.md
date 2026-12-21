# Resuming the record migration: which instructions still hold

Read-only investigation at `be59dce54`. RM, REC and INV below are `README.md`, `recording.md` and `investigation.md` in `docs/plans/engineering-knowledge/`.

## Answer

**Start at INV:520-672, not at the top of `recording.md`.** RM:36 sends the reader to "relocation trials" in a 2,108-line file. Its layout and migration sections (REC:965-1657) describe a design that INV later replaced, and nothing there says so. `recording.md` still governs three things: what each principle is for, how declarations are delivered, and what a move can lose.

The largest risk is following REC:1325-1657. It leads to groups, `design-group@` citations and a shipped converter, all since rejected.

## Where the tree stands

| Fact | Evidence |
| --- | --- |
| Grounding and custom registers use the recursive reader. Design does not. | `crates/knowledge/model/src/manifest/registers.rs`, `built_in`: design is a level-three `Heading` register, grounding is `Subject`. INV:586 agrees. |
| Design is still entirely in the old form. | Excluding test projects: 648 `##slug` subjects, 90 `group:` headings, no `subject:` headings. |
| Most design subjects lack an internal heading. | `klarch migration` lists 586. |
| Principles and assumptions are still served from the standalone files. | `klarch show principles` is refused. `assumption@no-prior-context` resolves to `docs/assumptions.md:39`. |
| One embedded principle cannot be looked up. | `principle@additional-local-choice` "resolves to nothing", though it is written at `methodological-knowledge.md:95`. |

## Conflicts, most consequential first

| Old instruction | Later agreement | What still matters |
| --- | --- | --- |
| **Ship a converter.** REC:1325-1333, 1349, 1609-1624 | Q1007-1009 (INV:520-531): one format, no converter or old-layout reader, and retire `migration design`. Keep the other migration operations. | Compare bodies, order, introductions and incoming uses. Moving unchanged text can still change relative links and inherited premises. |
| **Give every group an identity.** REC:1002-1032, 1201-1206, 1473-1507, 1534-1546 | Q966-974 (INV:244-287): no groups. Areas nest, only leaves hold subjects, and an area is identified by its path. | Group introductions carry premises and must survive. Subject IDs stay independent of location. |
| **Old heading levels.** REC:350-355 (declarations at level four), 1094 (tags at levels four to six) | INV:246-251: subjects at level two with `subject:<id>`, declarations and internal headings from level three. | Trailing markers, one declaration's extent, and no nesting of declarations. |
| **Relocate the first three passages.** REC:390-407 says they are staged. | REC:441-458 keeps the assumption and retires two local principles at the switch. `c747a204f` removed those two markers. | The reasoning remains in the design prose. The standalone entries stay authoritative until the switch. |
| **Move every principle into a subject.** REC:208-214, 379-388 | REC:409-415 and 441-530: first decide whether each is shared guidance, a local product choice, or both. | Adopters may still use a temporary area that preserves their old groups (REC:384). |
| **Five-step order, everything switched together.** REC:1336-1350, 375-378 | Q1010-1012 (INV:558-571): convert once reading and checking work, while consultation is still being developed. Inconsistency is acceptable on this branch. | Never let two homes define one identity. Step 5, exploration by tag and revision, is still an unmet need. |
| **Replace the recording method with a reference.** REC:71-75, 1744-1746 | REC:652-660 split out references but kept the method. `design.md:317` says to use the method as published. | Whether the method eventually retires is unresolved. Do not do it as part of this migration. |
| **Leave the handbook and shipped behaviour alone.** RM:139-140 | This applied to one earlier investigation round. Later commits changed both. | The owner still discusses consequential choices in small groups. |

INV has a stale passage too. INV:665-672 counts four embedded declarations, three of them duplicated. It predates `c747a204f` by 39 minutes. Two remain, and only `no-prior-context` is duplicated.

## The converter is still advertised

- `CHANGELOG.md:114-127` and its source, `crates/cli/CHANGELOG.md:72` onward
- `crates/knowledge/check/README.md:383-384`
- Checker repairs in `check/src/check/registers/finding.rs:221,225`
- The inventory heading in `check/src/commands/render.rs:440`
- `design@check@design-layout-migration`, which still argues for it

These describe what the code does today, so change them together with the code. `design@knowledge@design-navigation` and the published recording method also still teach groups.

## Old ideas worth carrying forward

1. **Separate the two audiences** (REC:484-530). The tables cover 28 principles and there are now 29. The missing one, `preserve-opportunities-for-judgement`, is kept by REC:591. REC:460 calls these dispositions editorial proposals, so treat them as unsettled except where a question number says otherwise.
2. **Check what a move loses** (`design@knowledge@learning-from-our-own-use`): discovery, timing, authority, applicability and understanding.
3. **Keep generated reading views** of principles and assumptions, with `klarch show principles` and `klarch show assumptions` (REC:290-346). I found no later reversal. Retiring generated register listings was a separate decision.
4. **Drop the mandatory component lists** (REC:362). All 37 current entries still carry `Applies to`.
5. **Give each reliance one source** (REC:763-819). Design still has 290 `Relies on:` lists, 12 of whose targets are principles.
6. **Reconsider mechanical names** (REC:1654-1657). Seven group IDs end in `-2` and eight begin with a number. They would make poor area names.
7. **Follow arguments, not just links.** The grounding migration passed `check` with lost source conditions and five misdirected claims (`material/model-recovery/grounding.md`).

## Reading order

1. INV:520-672 for scope, baseline, order and current state. Correct the count at 665-672 as you read.
2. INV:244-287, then 360-386 and 473-497, for the format, reliance and validity.
3. `design@model@establish-subject-structure` and `crates/knowledge/model/src/subjects/read.rs` for what exists.
4. REC:409-530, then 290-388 and 738-819, using INV's heading levels.
5. `authoring.md:1-32` before moving any principle.
6. INV:674-710 when recovering older reasons. Use REC:965-1657 only as trial evidence.

**Suggested first action:** settle the disposition of `no-prior-context` and the two retiring principles, then switch the design reader and records. No file outside `docs/plans` cites either retiring principle, but `first-contact.md:494` does.

RM:42 "Start with Planning" is about the separate handbook discussion, not this migration.

## Limits

- I relied on the plans' account of the Q-numbered agreements. I did not recover the owner exchanges, so assent and scope are unverified.
- "Later" rests on commit order and explicit wording. Text can be committed after it was agreed.
- The 643-subject baseline is in the ignored `target/method-recovery/before-subjects/` and could be lost. INV:537-540 explains how to regenerate it. The record has grown since, so compare identities rather than totals.
- I read the plan's migration passages closely and sampled other documents and saved reports. The list of converter mentions may be incomplete.
- Lookups used the existing `target/release/klarch`, built just before the HEAD commit. I ran no gates, tests, builds, paid calls or network requests, and tracked files are unchanged.
