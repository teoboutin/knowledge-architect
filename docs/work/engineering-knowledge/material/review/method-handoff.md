**Verdict:** the changed chapters work together, and I found nothing that blocks continuing. The main weakness is at the edges of a handoff. Design and Planning explain what the next contributor must understand, but not how they reach the plan or whether they have authority to finish. Findings 1–3 deserve attention before you rely on an unattended handoff.

I tried this in a throwaway project created with `klarch init --docs-only`, using the binary built from this checkout. Handbook paths below are relative to `.knowledge-architect/handbook/`.

## Findings

### 1. A handoff can leave the plan where the next contributor cannot see it
**Demonstrated gap, medium.** `methods/plan.md:306-347`, `AGENTS.md:173-184`

- **What the text says:** the handoff section covers commitments, premises and aged instructions. It never says to commit the plan or name its branch. The nearest cue is at line 407, under retirement: "A plan on another branch can be invisible here."
- **What I tried:** I wrote a plan in one feature worktree. As a second contributor, I followed AGENTS.md and ran `klarch worktree feature pick-up --at main`. `klarch show register@plans@plan` listed 0 entries there, both before and after the first worktree committed its plan.
- **Consequence:** the successor sees an empty inventory and may conclude that no plan exists. An uncommitted plan can also be lost with its worktree.
- **Interaction between chapters:** "Preserve progress as you work" appears only in `methods/implement.md:214`. Implementation is no longer required for documentation edits, so someone writing only a plan may never read it.
- **What limits it:** this repository's guide says to push a branch once it has a commit. An assigned worktree also avoids the problem. An adopter's default instructions have no push rule.

### 2. Autonomous readiness omits the authority needed to finish
**Credible risk, medium.** `methods/design.md:543` and `:579-583`, `methods/plan.md:68-91`

- **Case:** the owner approves the design and leaves. The implementer finishes, then meets three separate requirements:
  - independent review before integration (`AGENTS.md:211`)
  - authority for paid worker launches (`AGENTS.md:150`)
  - authority to integrate and publish (`methods/contribute.md`, essential responsibilities)
- **Gap:** the readiness row lists behaviour, architecture, verification, discretion and reasons to return. Neither chapter prompts anyone to settle these permissions before the owner leaves.
- **Consequence:** finished work stalls, or the implementer treats design approval as permission to spend or merge. `design.md:49` warns that authority for irreversible actions is separate, but far from the handoff advice.
- **History:** `material/planning/critique.md`, concern 4, already asked what may be integrated or published during an absence. I found no recorded answer in the parts of the planning notes I read or searched.
- **Why it is easy to miss here:** this repository's Contribute page grants standing permission to merge. The default adopter procedure does not.

### 3. Early review of a live draft can examine the wrong text
**Credible risk, medium. The tool behaviour is demonstrated.** `methods/review.md:91-93` and `:132-147`, `methods/plan.md:278-304`

- **Case:** Planning recommends a cold reading while the plan can still change. I edited a committed plan and previewed a managed `cold` review with `--subject HEAD`. The preview named the commit and did not mention that the plan had uncommitted changes.
- **Consequence:** a paid reader could assess the earlier draft, and the author could apply its verdict to the current one.
- **What limits it:** `review.md:146` says working tree changes are outside the review. That comes after the command and the `--launch` advice. `--material` can supply a draft, but this passage does not mention it.
- **Related decision:** at L87973 the owner adopted reviewing committed work, suggested shipping that approach, and stressed committing often. The published chapters predate that exchange. Teaching it would address much of findings 1 and 3.

### 4. Is transcript review required after every design discussion?
**Credible risk, low to medium.** `methods/design.md:556-563`, `methods/review.md:175-178`

Both passages say "arrange" it, even when only a record changes. Neither lists it as an essential responsibility.

- **Reading A:** one owner answer about rounding in a small repair requires a separate reader.
- **Reading B:** this is guidance, scaled to the consequences.

The AGENTS.md table tells readers to look for "explicit requirements", which favours A. Design's advice that an ordinary correction can need no discussion favours B. The readings differ in cost, and also in whether an autonomous start waits for the result. The working notes support keeping the review for record-only changes. I found no stated minimum size or timing, so the owner's intent would settle this.

### 5. Project additions to Implementation no longer reach documentation-only work
**Demonstrated route gap, low here.** `methods/implement.md:227-229`, `methods/record.md:35-40`

- **Case:** this repository's addition says to check changes to "delivered guidance directly". Someone editing only guidance is now told they can skip the page containing that direction.
- **What limits it:** Recording separately says to check the published result, and the repository guide says to inspect every affected role.
- **Knowledge at risk:** `docs/plans/engineering-knowledge/implementation.md` advises checking which readers will open a method before attaching an addition. The adopter's guide, `references/handbook.md`, does not. That lesson could disappear with the plan.

### 6. Mandatory reading before a small edit has grown
**Opportunity, low.** `AGENTS.md:153-158`

Investigation, Design and Recording are required before any change, including a documentation edit.

| Text | At the comparison revision | Now |
| --- | ---: | ---: |
| Design | 13,522 bytes | 30,345 bytes |
| All three chapters | 71,071 bytes | 88,788 bytes |

Design has reached the "around 30 KB" point at which `methods/author.md:270` suggests looking for a split. It opened completely in one direct read, so I saw no delivery failure. Splitting it could also hide the cues that make early participation work.

## Challenges the work withstood

| Trial | Result |
| --- | --- |
| Owner unavailable, reserved choice appears | Design and Planning agree: pause dependent work and continue the rest. The forty-link example makes this usable. |
| Accepted risk endorsed by a reviewer | Design says a reviewer's agreement gives no extra authority. |
| Ambiguous example in a plan | Design, Planning and Implementation now give compatible advice on what may change. |
| Documentation repair uncovers a generator defect | AGENTS.md, Review and Contribute all lead to Implementation before the code edit. |
| Reviewer proposes a plausible but wrong repair | Separating observation, explanation and remedy exposes the policy choice. |
| Early integration or one long branch | Planning supports both and keeps review of the combined result. |
| Plan abandoned or delivering less than expected | Retirement covers temporary mechanisms and dependent plans. |

Comparing editions, I found no further consequential loss in the three chapters. Earlier reviews had caught several, and those repairs are present.

**Publication:** the three published chapters match their sources after expected substitutions, apart from the project addition. `cargo klarch check` passed with no findings.

## Difficulties with this assignment and its tools

- **Transcript range:** the suggested lines 1–100 returned an unrelated discussion from 15 December. The relevant exchanges were around lines 86000–87974. I had to request a very wide range to find them. Supplying the relevant range would help.
- **Worker history:** `./journal list --kind worker` does not show the recent direct Claude reviews. The session says there were 16. I relied on the reports saved in `material/`.
- **Scratch directories:** `inputs/` and `supplements/` did not exist, although the briefing mentions both.

## Coverage and limits

- **Read in full:** the published Design, Planning, Implementation, Recording, Review and Contribute chapters, plus AGENTS.md. I read most of Investigation, and the changed parts of Author and the architecture reference.
- **Read in part:** design records, plan notes, saved reports and the late owner exchanges. Some long outputs were truncated, so I cannot rule out an answer to finding 2 elsewhere.
- **Order:** I read the published chapters before the rationale, but had already seen commit subjects and file names.
- **Evidence:** apart from the commands above, the trials are one reader's reasoning. They do not show how often agents would misread the text.
- **Not run:** the full gates, focused tests and any paid worker.
- **State left behind:** the checkout has no source changes. I removed the throwaway project, and nothing I started is still running.
