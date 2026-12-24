**Verdict:** the guidance is sound and usable, and its commands work as written. Repair finding 1 before relying on the page: following the new advice step by step can produce a false `caught`. The other findings are smaller.

Handbook paths below are relative to `.knowledge-architect/handbook/`.

## Findings

### 1. Widening the suite without widening the build probe can report a false `caught`
**Demonstrated defect in the instructions, medium.** `references/oracles.md:85-88` and `:115-119`

- **What changed:** the example's probe went from `cargo test --no-run` to `cargo test -p simulation --lib --no-run`. The new section then says "Try the wider suite". It never says the probe must cover the same targets.
- **What I tried:** I built a small `simulation` crate that denies warnings. It has a private `revoke`, called by `hide` and by one unit test. The mutation removed the call in `hide`, as the example does.

| Probe | Command after `--` | Verdict |
| --- | --- | --- |
| Narrow, as in the example | `view::tests::loses_visibility` with `--exact` | `SURVIVED` (correct, I had weakened the test) |
| Narrow, as in the example | `cargo test` | **`caught`**, but compilation failed and no test ran on the mutant |
| `cargo test --no-run` | `cargo test` | `unmutatable here (the mutant does not build)` |

- **Why:** the unit-test build still uses `revoke`. The ordinary library build, needed for integration tests, does not, so the dead-code warning becomes an error. `RUSTFLAGS="-D warnings"` gave the same false `caught`. With warnings allowed, the wider run correctly reported `SURVIVED`.
- **Consequence:** the developer concludes that another test protects the behaviour and stops. That is the question this section is meant to answer. Because a probe ran, the tool omits its usual warning that a compile failure would look the same.
- **What limits it:** line 92 says a build error can make a command fail, and the error is visible in the output. The case needs denied warnings, or a mutation that breaks another target.
- **Possible repair:** say that `--build` must compile everything the command will run, and show the wider pair. Restoring the old broad probe everywhere would also work, but it costs more for a narrow run.

### 2. The question about escaped defects disappeared
**Demonstrated loss, low to medium.** `methods/implement.md`, "Choose verification for a purpose"

- **What was removed:** "When a defect escapes, did the tests reach the situation? If they did, why did they accept the result?"
- **What remains:** the new table helps someone writing a test. The survivor questions in `oracles.md` help someone who ran a mutation. Neither is prompted by a bug report against a green suite. A search for "escape" in the handbook finds only a general prompt in `references/retrospective.md:17`.
- **Consequence:** a developer fixing such a bug may add one regression input and leave a weak oracle in place.
- **Uncertainty:** I found no explanation for the removal in the commit message, plan or Q1179–1182. It may have been considered absorbed by the table.

### 3. The reasons behind "What makes a failure unreachable?" are mostly outside the lasting record
**Knowledge at risk, low to medium.** `methods/implement.md:227`, `design@methodology@testing-sensitivity`

- **What the design keeps:** one clause, "investigate which boundary owns the guarantee". It does not mention unreachable states or the case behind them.
- **Where the evidence is:** in `docs/plans/engineering-knowledge/implementation.md`, "Try an allegedly unreachable state", and the plan's `material/`. After the command parser began rejecting bad names, removing the tool's own check survived the whole suite. The author's mutations missed it and two reviewers found it. A name taken from PATH bypassed the parser.
- **Also only in the plan:** why adding a private test automatically would prejudge the answer. The inner check could be redundant, untested through another caller, or a deliberate second boundary.
- **Consequence:** once the plan retires, an editor could shorten the section without knowing it rests on a real case. The section has no source comment of its own. The one at the top of the chapter section points to a design subject that does not explain it.

### 4. The mutation issue still describes the old guidance
**Demonstrated staleness, low.** `issue@mutate@a-filter-that-matches-no-test-reads-as-survived`

- The design now cites this issue as evidence. The issue says the instruction "gives no check" and points to a retired skill file. The new page does give a check.
- The tool defect remains. A short name with `--exact` still ran zero tests and printed `SURVIVED`.
- Someone taking up the issue would not learn which page to simplify after a tool fix.

### 5. Small usability gaps
**Opportunities, low.**

- **File path:** `--file src/view.rs` with `-p simulation` fits a package at the repository root. In a `crates/simulation` layout the tool refuses with "cannot stat src/view.rs". The failure is clear, but "Adapt the package and test names" could mention the path.
- **Repeated work:** the mutation command already runs the selection on the original code. The separate `--exact` run adds little if the reader checks that baseline output. Listing the names first is still useful.
- **Other test targets:** the recipe covers library tests only and says so. Integration tests need `--test <name>`, and the page does not show that.

## What held up

| Challenge | Result |
| --- | --- |
| Commands as printed | The full name ran one test. The short name ran zero and exited 0, as the text warns. The mutation was caught by the intended test and the file was restored. |
| Second `--` inside the mutation command | Passed through correctly. |
| Ignored test | Cargo exits 0 but prints `ignored`. Looking for the name beside `ok` catches this, where counting "running 1 test" would not. |
| Byte-order example | Correct. 258 is bytes 01 02, and reversing them is detectable. |
| Trivial catalogue edit | Inspection is enough. Nothing pushes the reader to invent a mutation. |
| Several scenarios, one shared fault | Clearly keeps varied inputs and rejects one mutation per test, matching the owner's answer to Q1181. The saved-game case also shows how the shared check can be fooled. |
| Hidden library check | The table asks about other callers and promises before adding a test. |
| Requirement or suggestion | Mutation reads as a technique for doubt, consistent with the correctness role. |
| Rationale | It labels the owner's view as a suspicion and admits there is no frequency measure. The issue supports "two sessions". |

**Adopter delivery:** I generated a `--docs-only` project. Both chapters match this repository's, apart from the command name and the local Rust addition. No maintenance comments leaked. `cargo klarch check` passed with no findings.

## Difficulties with the assignment and tools

- **Transcript range:** lines 1–100 again showed an unrelated early discussion. The relevant exchange is at L88622–88667. Earlier reviewers reported the same problem.
- **Journal helper:** it exists only in scratch, so it must be called from there or by absolute path. My first call failed because the shell had moved to the checkout.
- **Scratch folders:** `inputs/` and `supplements/` were absent, as in earlier reviews.

## Coverage and limits

- I read the full diff, the verification section and opening of Implementation, the whole oracle reference, the authoring method, the design subject, the cited issue, and the mutation tool's run code and design. I also read Q1179–1182 with the owner's answers.
- I read three earlier worker reports, two of them truncated near the end, and only excerpts of the archived planning material.
- The experiments used one small crate on Linux. I did not test integration-test selection, a multi-crate run beyond the path refusal, or other test runners.
- I ran neither the full gates nor the methodology tests. No one else tried the guidance, so this shows what the text permits, not how often readers would go wrong.
- I deleted my scratch projects. The checkout has no source changes, nothing is still running and I launched no paid work.
