**Verdict:** the change carries out Q1183–1186 and handled a real adopter case well. Two repairs are worth making: restore a condition dropped from "Refuse", and qualify the advice to replay moves. The other findings are smaller.

Line numbers refer to `.knowledge-architect/handbook/` unless stated.

## The trial

I used rootpoint at `776f0ef`, an adopter with an open issue, `issue@rootpoint-model@size-not-above-zero-loads`. A hand-edited presentation with text size 0 loads. The session then prints a `size=0` option that its own command parser refuses.

| Question from the method | What it led me to |
| --- | --- |
| Can this happen? | Yes. Hand editing is a stated goal. |
| What must still hold? | Two promises pull apart. Printed commands must parse, and files from version 7 onward must keep loading. |
| Is it worth providing? | Hand editing is worth keeping. How to treat a bad size is the owner's choice. |

This reaches the same open decision as rootpoint's own issue. I had read that issue first, so this wasn't an unaided discovery.

## Findings

### 1. "Refuse" lost the condition that the problem can be recognised
**Demonstrated omission, medium.** `methods/implement.md:274`

- **Agreed text:** the table presented before Q1183 says to refuse when "the condition can be recognised and continuing would compromise an important guarantee". The plan also says "refusing a detectable condition" (`docs/plans/engineering-knowledge/implementation.md:274`).
- **Shipped text:** "Continuing would put a guarantee at risk."
- **Consequence:** an unreachable game position fits the shipped row exactly, yet nobody can reliably recognise one. The row therefore recommends another check in the very case the chapter uses as a warning.
- **What limits it:** the saved-game section just below explains the difficulty. A reader who stops at the table misses it.
- **Possible repair:** "You can recognise the condition, and continuing would put a guarantee at risk."

### 2. A refusal can break a different promise, and the table doesn't prompt that check
**Credible risk, low to medium.** `methods/implement.md:266-276`

- **What I tried:** I made rootpoint refuse a named text style whose size is `<= 0`. This is the natural reading of the "Refuse" row.
- **Result:** the model and protocol suites passed both before and after. A version 7 file that loads today was then refused with no migration step, against `design@rootpoint@saved-presentations-stay-loadable`.
- **What limits it:** line 257 says to check the project's promises, and line 282 keeps commitments in force. A careful reader would catch this. However, line 257 is framed around the original failure, not around the response being chosen.
- **Possible repair:** ask which existing uses or promises each response would itself break.

### 3. The replay suggestion omits changes to the rules
**Credible risk, medium.** `methods/implement.md:302-307`

- **The passage:** replaying moves "could establish reachability by construction". It names two things to check: random outcomes, and imports without a move history.
- **What is missing:** a game update can make old moves illegal or give them a different result. Players could then lose saves that a stored position would have preserved.
- **Evidence:** thaum saves games as logs. Its design makes replay return an error when the current engine wouldn't accept an answer (`design@thaum-engine@replay-refuses-rather-than-diverges`). It also says an edited log can replay as a valid but different game.
- **Randomness wording:** "Reproduce random outcomes" could suggest storing a seed. Thaum rejected seeds and records each outcome.
- **Uncertainty:** I found no reported save loss caused by this.
- **Possible repair:** also ask whether old histories must survive rule changes, and mention recording outcomes.

### 4. The lasting rationale leaves out useful evidence and the owner's caveats
**Knowledge at risk, low to medium.** `design@methodology@adverse-conditions`

- **Not named:** the subject says "a game project", so a maintainer can't trace the example to thaum.
- **Missing caveats:** the owner said they might be overstating the story. They also said they would have removed the feature even without the validation problem.
- **Missing cause:** the owner attributed the growth partly to the goal's wording and to encouragement from adversarial reviewers. The second point is the main reason for changing the reviewer roles.
- **Where it survives:** the transcript at L42361, and plan material citing 327 refusal sites across 30 files. That material warns that the counts can't establish the cause.
- **Consequence:** once the plan retires, a maintainer could overstate the example or drop the role guidance without knowing what prompted it.

### 5. The Architecture role doesn't say what to do with its conclusion
**Opportunity, low.** `roles/architecture.md`, "What drives the accumulation of special cases?"

- Q1185 agreed that reviewers should treat accumulating defences as a reason to challenge the capability.
- The section investigates this well, then ends: "A long list of checks alone gives little reason to weaken a promise." It never says that accumulation can justify asking the owner to reconsider.
- The shared reviewer text does say to explain conflicts to the owner, so the route exists. A short link to it would help.

## What held up

| Challenge | Result |
| --- | --- |
| Failed import with unsaved work | I opened a truncated file in rootpoint. It was refused and the unsaved work survived. The method's suggested experiment was practical and informative. |
| Correctness advice to try a case that passes every guard | It worked. After my `<= 0` guard, NaN and infinity still loaded, and both still printed options the parser refuses. |
| One convincing case is enough | Correctness says to show the conflict "even on the first attempt", so nobody must wait for repeated failures. |
| Defect or changed promise | Correctness keeps them separate, and the method keeps commitments in force until they change. |
| Useful snapshot imports | The rationale protects position editors and says the example is no general case against snapshots. |
| Q1186, no universal minimum | No universal floor is imposed. The text asks who could lose what, and whether the project accepts it. |
| Removed paragraph | Its main points survive. Mandatory checks now have their own heading, so they no longer read as part of adverse conditions. |

## Difficulties with the assignment and tools

- **Interruption:** the first run stopped during the guard experiment and left no result. I reran it from a fresh clone, and only the rerun supports finding 2.
- **Transcript range:** the suggested lines 1–100 show an unrelated early discussion. The relevant exchange is at L88762–88800. Earlier reviewers reported the same problem.
- **Truncated role file:** printing the Correctness role was cut short by the output limit. I then read its role-specific sections in full.

## Coverage and limits

- I read the full handbook, design and plan diff, the complete Implementation method, the role-specific parts of both roles, the Q1183–1186 exchange, and the owner's original account. I compared the bundled sources only through their diff summary and a short excerpt.
- `cargo klarch check` passed in the reviewed checkout. I ran neither the full gates nor the methodology tests.
- The experiment covered one named style on rootpoint's model and protocol crates. I didn't run its other crates, and I read thaum's design without running it.
- I didn't generate an adopter project or watch another agent use the guidance. These findings show what the text permits, not how often readers go wrong.
- The guard patch and the probe for nearby sizes are in `supplements/`. The truncated-file probe wasn't kept. I removed my clones and transcript extracts. The checkout and rootpoint are unchanged, nothing is still running, and I launched no paid work.
