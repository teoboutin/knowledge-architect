# Examples in Implementation and Contribute

**Subject:** `838845287`. Line numbers refer to the published `.knowledge-architect/handbook/methods/` pages. Edit Implementation in `crates/knowledge/methodology/src/handbook/bundle/implement.md`, and the hosted procedure in `.knowledge-architect/handbook-src/integration.md`.

## Conclusions

- **Implementation:** most worked cases earn their space, and I would not cut it broadly. One example teaches a wrong distinction, and three passages need small repairs.
- **Contribute:** it has almost no illustrations to prune. Its risk is that readers must sort requirements, rationale and commands themselves, mostly in this repository's hosted replacement.
- **Two hosted gaps go beyond examples:** following the text can silently delete ignored files, and the merge block does not stop when a check fails.

## Protect

| Passage | What a reader loses without it | Grounds |
| --- | --- | --- |
| Repair table, `implement.md:230-247` | The control with identical files, and the outcome where a difference is intentional | An earlier review (`material/implementation/repairs.md`) found that a draft without them could not separate the causes and invited "repairing" a settled decision. |
| Byte order, `:323-332` | How a round trip can pass while both sides are wrong | I checked that 258 gives bytes 1, 2 and changes when reversed. 257 gives 1, 1 and would hide the fault, so the value matters. |
| Sensor and plot thresholds, `:104-114` | When to share a rule and when equal numbers are a coincidence | It varies one premise at a time and includes the case where sharing is right. |
| Partial import, `:183-187` | A failure promise that documentation lints miss | In my small trial a failed import left `[1.0]`, and a retry gave `[1.0, 1.0, 2.0]`. |
| Unreachable failure, `:366-381` | The option of not adding a test | It rests on a recorded case in `design@methodology@testing-sensitivity`. |
| Saved game, `:420-446` | The chance to question the promise instead of adding checks | It comes from the owner's experience. The design keeps the owner's caveat that the account may be exaggerated. |
| Empty stage and event log, `:271-282` | A log test that still holds once the stage works | An earlier review showed that the obvious test would block later work. |
| Empty-field comment, `:196-205` | What a useful local comment looks like | AGENTS.md tells the same story, but only this passage shows the comment. |

The short table examples for unfinished code (`:260-265`) and responses to failure (`:406-412`) also work. Each is self-contained, and most rows mark a different decision.

## Adapt

### 1. The "missing measurement" example blurs two meanings (most useful example repair)

**Where:** `implement.md:79-88`

The passage begins with the definition of a *missing* measurement. Its bad renderer then compares a reading with a *threshold* and prints a dash. Elsewhere the handbook separates these states:

- An empty field means no reading.
- A reading can be below the detection limit (`design.md:84-87`).
- The next Implementation section treats below-limit readings as their own class.

I ran the described renderer with a limit of 0.1. No reading and a reading of 0.05 both printed `-`. A reader could centralise that rule, as advised, and preserve the confusion.

**Possible wording:**

> Now suppose the renderer checks for the instrument's missing-reading code to decide whether to print a dash. Someone adding an instrument with a different code has to find that check in the display code.

**Contrary evidence:** the lesson about entanglement still comes across, and a project could define missing by threshold. The design rationale (`##function-boundaries`) mentions renderers deciding "what counts as missing", with no threshold, so the change loses nothing recorded there.

### 2. The interface example starts mid-story

**Where:** `implement.md:133-135`

A helper has just become public, yet the reader is asked about "the old signature". Try: "Suppose a helper became public so a second crate could call it. Now you want to change its signature."

### 3. The history examples can look contradictory

**Where:** `implement.md:456-468`

The text suggests a regression test *beside* its fix, then a failing reproducer *before* it. The hosted procedure adds "so each commit passes" (`contribute.md:59`) without saying what must pass.

- The recorded per-commit check covers the project tree and message, not the test suite (`crates/knowledge/check/docs/design/commit-messages.md`).
- Name that check in the hosted text, for example "so each commit passes `cargo klarch commits`".
- In Implementation, give the condition for each order: together when the pair explains the defect, separate when seeing the failure first helps.

Keep both cases. They protect the agreed difference between a buildable commit and a passing suite.

## Move or shorten later

- **Mutation precautions, `implement.md:346-355`:** the advice to keep a working executable is repeated in `oracles.md`, where the reader runs the mutation. A one-sentence cue here could eventually suffice. **Do not move it yet.** Commit `d6ff5101b` placed it here deliberately, and `issue@mutate@target-specific-mutation-precautions` proposes revisiting it once the tool can warn at the right moment.
- **Pointer pairs:** the links to the architecture reference for the report, re-export and Rust module examples already keep the longer cases out of the method. Leave them.

I found no example whose removal alone would clearly help. The closest is the explanation-home table (`:122-129`), but that is navigation, not illustration.

## Contribute: shared and hosted procedures

| Concern | Shared default | This repository |
| --- | --- | --- |
| Where main moves | Local fast-forward | GitHub rebase merge |
| Failed ancestry check | Exit 1 means rebase. Investigate other errors. | "If false, rebase" in the guide |
| Files lost at cleanup | "including ignored files" | "local files worth keeping", remove "only when clean" |
| Reasons | Beside each step | Partly in code comments and a list after cleanup |

Replacing the whole procedure is sound. `design@methodology@procedure-replacement` explains why an appended exception would arrive too late. Keep the warning about independent clones in the shared text. It states a safety condition and is not an illustration.

### Repairs to the hosted text

1. **Restore "including ignored files" (`contribute.md:107`).** In a scratch repository, a worktree with an ignored result file showed an empty `git status`. `git worktree remove` exited 0 and deleted the file. "Only when clean" therefore gives false reassurance. This is the clearest content-loss risk I found.
2. **Make the merge block stop on failure (`:85-96`).** The required comparisons are only comments.
   - With stubbed commands, I pasted the whole block with a failed ancestry check, a different head and failed CI. It still reached `gh pr merge`.
   - GitHub's ruleset should refuse outdated or failing branches. It would not know that the head differs from the one reviewed.
   - `gh pr merge` offers `--match-head-commit SHA`, which addresses that gap. Try it before adopting it.
   - `issue@xtask@the-merge-predicate-has-no-command` is the natural home for the larger fix.
3. **Bring a duty out of a comment (`:87-90`).** "A line the rebase changed is reviewed as a repair" is an obligation. State it in prose before the block.
4. **Reorder the closing list (`:116-130`).** The first bullet explains the merge check but follows branch cleanup. The platform-run duty also comes after cleanup, although it is still owed. Put the first with the merge and give the second its own "After the merge" step.

**Do not simplify the CI watch command for looks.** With stubs, it returned 0 on success, 1 on failure, 0 after a temporary error and 3 on a conflict. The issue above records real failures behind the last two behaviours.

**Keep the proportion example (`:55-57`).** "A single reader checking an issue against its source can be enough" guards against excess review. "Choose coverage according to the consequences" limits it.

## For the design record or plan alone

- **Design record:** add one sentence to `##function-boundaries` saying that no reading and a below-limit reading must stay distinct in this example. Otherwise a later edit could reintroduce the threshold.
- **Plan:** keep the 257 counterexample and the trial results above. Readers of the method do not need them.
- **Already well placed:** the parser incident, the owner's caveats and the harmless Git visibility change. None needs to return to the method.

## Coverage and limits

- **Read in full:** both methods, the shared and hosted integration sources, the repository guide, the architecture and oracle references, the governing design file, the implementation plan and seven earlier reviews. I read other methods, delivery design and history selectively.
- **Observed:** the small Rust and Git trials, and the stubbed `gh` runs. I did not contact GitHub, run the gates or test a real merge.
- **Predicted:** every claim about how readers might misread a passage. No other reader tried the replacement wording.
- **Not a blind reading:** I read the methods before their history, but my assignment already named the concern with examples.
- **State left behind:** the checkout has no source changes and nothing is running. My request to delete the trial files was denied, so a disposable `ex/` directory remains in scratch. It contains nothing to preserve.
