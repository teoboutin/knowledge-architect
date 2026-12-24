# Catalogue entry versus sensor threshold: what readers would treat as required

## Findings

1. **No text I read requires a mutation for either edit.** The principles and local additions don't require one either.
2. **The catalogue example is safe only for entries that are purely descriptive.** My new entry carried a detection limit. With a wrong limit, the declaration still looked normal and the catalogue page was byte-identical. The report misclassified a reading.
3. **The threshold change exposes a missing cue.** I halved a limit and every existing test stayed green. That already shows the suite can't see the value. `implement.md` prompts a sensitivity check "when adding a test" or "when you doubt", and this reader may do neither.
4. **Local pressure comes from the code and the repository guide, not the principles.** The guide adds real gate obligations. Existing test comments model recorded mutations.

I propose two small edits to `implement.md`, one to `author.md` and some local tidying. I would not add a mutation requirement.

## Method and limits

- **Revision:** `a39ecde7d`. Handbook paths below are relative to `.knowledge-architect/handbook/`.
- **Case:** I generated an adopter project with `klarch init --docs-only` and added a small Rust crate, `fieldkit`. It has a hardcoded `CATALOGUE`, a `list` page and a `report` line that compares a reading with `detection_limit`. I ran 18 mutations with `klarch mutate run`, each with a build probe covering all targets.
- **Order:** I designed the case and ran most of it before opening the plan, the design record or earlier reviews.
- **Priming:** I had already read `implement.md`, which answers the catalogue half, and `author.md`, which mentions "a trivial registration change". My agreement on the catalogue half is therefore weak evidence.
- **What is prediction:** the mutation results are observed. Statements about what an author or reviewer would do are one reader's interpretation. No other agent tried the case.

## Part A: adding a catalogue entry

The baseline had a unique-id test and a below-limit test. I added `fl-3` with a limit of 0.05.

| Mutation | Existing suite | With a test pinning the entry's label | With a test passing three made-up sensors to `list` |
| --- | --- | --- | --- |
| Remove the entry | survived | caught | not run |
| Harmlessly reword the label | not run | **caught (false alarm)** | not run |
| Make `list` drop the last sensor | survived | **survived** | caught |
| Duplicate an id | caught | not run | not run |
| Set the entry's limit to 0.5 | not run | not run | **survived** |

**What I would treat as required of the author:**
- Inspect the declaration and open the page.
- Run the applicable project checks (`methods/implement.md`, "Before requesting review").

A new test is optional. The pinned test shows why: it catches deletion, blocks a harmless rename and misses the defect in the assembler. This supports `implement.md:309-315`.

**What I would expect of a correctness reviewer:** check that the entry reaches the user. A surviving "remove the entry" mutation is not a finding by itself. `roles/correctness.md:34` first asks whether the behaviour matters to a user and whether the intended tests ran.

**Counterevidence to "inspection is enough".** With the limit wrongly set to 0.5:
- `list` printed exactly the same page.
- `report fl-3 0.07` printed `below detection (<0.5 m3/s)` instead of a measurement.

The advice at line 309 is to inspect the declaration and "open the page where the reader should see it". Following it misses this unless the author compares the limit with the data sheet. An earlier review concluded "Inspection is enough" for a trivial catalogue edit (`docs/plans/engineering-knowledge/material/review/testing-sensitivity.md:62`). That holds for a descriptive row, not for a field that drives a decision.

## Part B: changing the threshold

I changed the limit of `fl-1` from 0.10 to 0.05. The API comment says a reading equal to the limit is a detection.

| Mutation | Existing suite | Rule test: made-up sensor, limit 1.0, readings 0.99 and 1.0 | Value test: `fl-1` at 0.049, 0.05 and 0.07 |
| --- | --- | --- | --- |
| Restore the old limit | survived | **survived** | caught |
| `<` becomes `<=` | survived | caught | caught |
| Compare with a hardcoded 0.10 | survived | caught | caught |

The existing test looks relevant, but it computes its inputs from `s.detection_limit`. It moves with any mistake in the value and never tries the boundary.

**What I would treat as required of the author:**
- Establish the new value from its source.
- Try readings on both sides of the limit and at it, through the report.
- Check whether another use of the same number should change too (`implement.md:102-118`).

**Which permanent test to add is a judgement.**
- The rule test protects the comparison and leaves the value free to change.
- The value test also catches a reverted limit, but must be edited at every legitimate recalibration. It is independent only if its numbers come from the data sheet.
- I would normally add the rule test and check the value against the data sheet. I would add the value test if a silent revert would be costly.

**Mutation is useful here but optional.** It helps when you doubt the test. Trying a reading at the boundary directly may settle the same doubt.

**What I would expect of a correctness reviewer:** this change deserves a challenge. The role's example, "Would it catch rejecting the nearest valid reading too?" (`correctness.md:29-33`), leads straight to the `<=` fault. A demonstrated boundary gap is a legitimate finding. The author not having run a mutation is not.

## One ambiguity about what is required

`implement.md` has no "Essential responsibilities" section, although `AGENTS.md` tells readers to look for one or for explicit requirements. Six other methods have one. The design permits this: an explicit requirement "retains its force outside such a heading" (`crates/knowledge/methodology/docs/design/instruction-delivery.md`).

That leaves two readings of line 335, "When adding a test, check that it reaches the relevant path and would fail for the intended reason":
- **Outcome required, means open.** Reasoning or a known bad input suffices. I think this is intended.
- **Demonstration required.** Every new test needs a shown failure, which in practice means a mutation.

This is a credible risk. I have not observed anyone misreading it.

## Effect of this repository's principles and additions

An adopter's `implement.md`, `author.md` and `oracles.md` match this repository's apart from the command name. A full `init` gave the same methods and oracle reference. Both kinds of project start with an empty principles file. Any local effect therefore comes from the sources below.

| Local source | Effect on the catalogue entry | Effect on the threshold |
| --- | --- | --- |
| `guide.md:123-126`, gates by what you touched | **Adds an obligation:** fmt, clippy, Windows clippy, docs and tests for any Rust change | Same |
| `principle@responsibilities-and-techniques`, `principle@lifetime-cost-of-work` | Argue against a compulsory mutation | Same |
| `principle@verify-claims-before-reliance` | Inspection is proportionate | Supports checking the data sheet |
| `principle@test-observable-behaviour` (`docs/principles.md:723`) | Opens "Choose an integration test", which could suggest a test is always due | Helpful: use the report a user sees |
| `standards` addition to `review.md` | Names the guide as a project standard, adds no mutation duty | Same |
| Existing Rust tests | **Pull towards recording a mutation** | Same |

**The pull from existing code.**
- 221 Rust doc-comment lines still match a narrow search for recorded mutations.
- For example, `crates/knowledge/methodology/src/delivery/tests.rs:13` says "Mutation caught by comparing only the first line."
- At v0.12.0 the development skill said "A test of logic carries a recorded mutation". That requirement is gone but its traces remain.
- I found no current text telling a contributor whether to continue the convention.

**Counterevidence on the strength of that pull.**
- An earlier report counted only 2 new record lines between `0f0fe26db` and its own revision, `9fc1055f8` (`material/model-recovery/implementation.md`, section 2.3, under the same plan).
- Commit `d6ff5101b` added a real catalogue entry, the published-crate reference, with no Rust test change. That is one case and does not show why.

**Stale guide text.**
- `guide.md:163` refers to "an adversarial reviewer". No such role exists now. Correctness carries that work.
- `guide.md:209` tells contributors to stage a file before a mutation that needs reverting. The mutation tool restores the file itself, and its README (line 90) calls a run over uncommitted work safe. The precaution still makes sense for hand-made mutations.

## What the history adds

- The old mutation requirement answered a real problem: tests that ran but could accept the defect.
- The owner suspected that cheap mutations plus evidence for every claim encouraged low-value experiments. The record labels this a proposed explanation, with no measured frequency (`design@methodology@testing-sensitivity`).
- An earlier version of the advice included "run the existing completeness check" for a new row (commit `5627fbb60`). The current table row omits it, though line 304 still says to look at existing checks. In my case the unique-id check was the only one that caught an entry mistake.

## Proposals

**1. Qualify the catalogue example (`implement.md:309`).** Highest value.

> To check that you added a catalogue entry, inspect the declaration, run any existing check over the catalogue and open the page where the reader should see it. If a field changes what the program decides, such as a detection limit, check it against its source and try a reading on each side.

**2. Give readers an observable reason to doubt a green suite.** Place it near `implement.md:335`.

> If you deliberately change behaviour and every existing test still passes, the suite did not notice the difference. Look at how the tests choose their inputs. One that computes a reading from the configured limit will follow a wrong limit too. Decide whether the value, the rule that uses it or neither needs lasting protection.

The last sentence matters. For a descriptive entry, a green suite is fine. The cue should prompt a question, not a test.

**3. Settle the ambiguity at line 335.** For example, add: "Reasoning from the assertion or trying a known bad input can be enough." I would try this before adding an essential responsibilities section.

**4. Tidy the local text.**
- Replace "adversarial reviewer" in the guide.
- Limit the staging advice to mutations made by hand.
- Consider opening `principle@test-observable-behaviour` with "When a test is warranted, prefer…".
- Decide whether existing mutation comments are a convention to continue. I would not remove them wholesale, since some explain what a test distinguishes.

**5. Teach the authoring lesson (`author.md`, "What does it cost to follow the guidance?").** The mutation example there shows only the cost of too much verification. Two lessons follow from this case:
- **An example can teach the wrong cue.** Readers may learn "catalogue edit, so inspect" when the deciding factor is what a mistake would change. Before publishing an example, try an edit that looks the same but has a different consequence. Here both edits are one line in the same table.
- **An optional technique still needs a recognisable occasion.** "When you doubt" fails the reader who has no reason to doubt. Name something they can observe, such as a deliberate change that no test noticed.

Possible wording:

> Try your example on a second case that looks the same and matters differently. Adding a label to a table and changing a detection limit can both be one-line edits. If your advice would treat them alike, name the consequence that separates them.

## Remaining gaps

- **Reader behaviour is untested.** Giving a few independent readers the threshold edit, with and without proposal 2, would show whether the cue changes what they examine. That needs paid launches.
- **The crate is small and I designed it.** It shows these failures are possible, not how common they are.
- **I did not examine real worker briefs or transcripts**, so delivery claims rest on published and generated text.

## Supporting files

These are in `supplements/` in scratch:
- `fieldkit/rule-test.patch` and `fieldkit/value-test.patch` hold the crate's history. I reapplied the rule version in a fresh repository and its four tests passed.
- `outputs/` holds the output of all 18 mutation runs.
- `run.sh` is the wrapper. It contains an absolute path to this checkout's binary, so adjust it before reuse.
- The label-pinning test is not in the patches. It asserted `find("fl-3").unwrap().label == "River flow, mark 2"`.

The checkout is unmodified and nothing I started is still running.
