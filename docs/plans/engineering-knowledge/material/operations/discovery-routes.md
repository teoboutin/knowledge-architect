# Discovery routes and design recovery

Operation `9da10d4d48dffb576e5ab71a0ea5da6f`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 7933a9a7f, compared with 29c5927e4.

The change fixes the case it targeted: a custom register attached to a component now appears in AGENTS.md and in worker roles without a discovery table. There are two gaps to fix before relying on it. Mixed attachments get a misleading partial route, and the new outline advice doesn't work for custom or grounding registers. The shipped advice does leave investigators free to judge scope.

## Findings

### 1. Mixed attachments: the generated route leaves out the location (demonstrated defect)

**Where:** `Manifest::discovery_rows`, `crates/knowledge/model/src/manifest.rs`, the `row.is_some() && l.registers.contains(name)` filter.

**Case:** I built a project with an opt-in subject register `readings`. It was attached to component `solver` and location `lab`, with no discovery table, and its only content was under `lab`. `check` passed.

| Output | Result |
| --- | --- |
| “Where knowledge goes” row | `` \| — \| `readings` \| `register@solver@readings` \| — \| `` |
| `show register@solver@readings` | `0 entries`, with no mention of `lab` |
| `show register@lab@readings` | 1 entry, plus the convention “All in kelvin” |
| The same row after adding a discovery table | Both routes |

**Consequence:** A reader who follows the only route in the row finds an empty register and can conclude that nothing is recorded. The row doesn't say it is partial.

**Mitigation:** The project map in the same page does list `lab … [readings]`, so the knowledge can still be found. The reader has to combine two lists far apart in the page.

The code comment gives the reason for the filter: locations are already in the map. That justifies omitting a register attached only to locations. It doesn't justify a partial list once a row exists. The design (`design@knowledge@recognising-relevance`) and the handbook both describe the split, but neither warns about a register with both kinds of attachment.

**Test gap:** The extended test covers mixed attachments only with a discovery table (`calibration`). Its register without a table, `readings`, is attached only to a component.

**Possible repair:** List every attachment whenever there is a component route, and still skip registers attached only to locations. I haven't implemented or tested this.

### 2. “Scan the outline for premises a title alone might hide” only works for design (demonstrated)

**Where:** the new paragraph in `methods/investigate.md` (source `bundle/investigate.md`), and “How far should the reader look?” in `finding-an-explanation.md`.

**Evidence:** `rows` in `crates/knowledge/query/src/subjects.rs` passes `design_landmark` for design registers and `|_| None` for both `Grounding` and `Custom`. I put the heading “Drift above 300 K” in one subject of each kind:
- `show register@solver@design` lists the heading.
- `show register@lab@readings` lists only the subject title, “Zero drift”.
- This repository's `register@methodology@grounding` also shows titles only.

**Consequence:** The paragraph is about unfamiliar, uncited knowledge, and custom registers are the main case. There the outline shows exactly the titles the advice calls insufficient. An investigator could scan it, see nothing and wrongly rule the register out.

The design's scope table does say “design outline”, but the later paragraph and the shipped method drop that limit. The query code predates this change, while the promise is new.

**Decision for you:** either show internal headings for the other subject registers, or tell readers to open plausible subjects there.

### 3. The custom-register advice suggests dependency tracking the checker refuses (misleading explanation)

**Where:** `kinds-of-account.md`, “Which distinctions need separate identities?”

The new text recommends the subject shape. It then describes a team that wants to “track which designs depend on a particular reading”.

**Evidence:** A design subject with ``- `relies-on` `readings@lab@zero-drift` `` fails `check` with “rely on a design or grounding subject, principle or assumption”. The same line citing a grounding subject passes. An ordinary citation does appear under “referenced at”, but it doesn't declare a dependency.

**Consequence:** Someone moving Thaum's interpretations to this shape would expect a feature that doesn't exist. The limitation is recorded only in the working plan (`recording.md`, “Custom register evolution”), which will eventually be retired. State it in the design, or cite an issue that does.

### 4. Adopters aren't told about the new output (gap in the project's own standard)

The project guide asks for a changelog entry when consumers can start using something or will see different behaviour. The managed introduction counts as a consumer interface.

This commit changes no changelog. My keyword search of the `Next release` sections found no entry for the fallback rows or for the `[registers.<name>.discovery]` key added earlier in `003ba462f`. After upgrading, a project with a component-attached custom register and no discovery table will have a stale AGENTS.md until it runs `generate`. An entry could be planned for later in the branch.

## Minor points

- **Rows without a question:** the method says to compare “the questions” with the behaviour at stake, but fallback rows show `—` there. Readers have only the register name to go on. A few words about judging those rows by name would help.
- **Area map label:** the entry for the new area in `project-knowledge/README.md` reads “Finding an explanation”, which repeats the title. Several neighbouring entries say what question the area answers.

## What held up

- **Freedom to judge scope:** the method and the handbook set no required search extent. They ask projects to explain the consequence of a miss and when the concern is unlikely to apply. This matches the owner's reply to Q1310–1314 that investigators should be “relatively free to judge the useful scope”, with reviewers searching outward.
- **Route coverage:** component-wide, opt-in component and mixed-with-discovery registers all appear. Unattached registers are correctly left out, and location-only registers remain in the map by design.
- **Generated files:** they are current. `generate` left the checkout clean, and the discovery test passes.
- **Splitting the design subject:** the citations I followed from Model, Check, Query and Methodology still lead to the right explanation. The moved arguments I compared survived.
- **Trial report:** it states its limits fairly and claims no benefit from the extra advice.

## Coverage

I read the full diff, the related code, earlier reports 2312 and 2319, and the owner exchange on Q1310–1314. My experiments used throwaway projects in scratch. I ran only the one discovery test, not the full suite, and did not repeat the fresh-reader trial or inspect Thaum. I left no processes running and made no source edits in the checkout.
