# What adopters receive once local principles retire

**Subject:** `2d84916a6` compared with `6f00a7d4f`. Line numbers are at the subject revision. `bundle/` means `crates/knowledge/methodology/src/handbook/bundle/`.

## Conclusion

The relocation is largely sound, and I found no local policy newly imposed on adopters. Most retired principles have a real equivalent on a route an adopter would follow.

Five gaps deserve attention before the reader switch:

- Findings 1–3 are places where the retired principle said more, or reached more readers, than its replacement.
- Finding 4 is a narrower permission rule than the plan claims.
- Finding 5 is an ambiguity in this repository's own merge permission.

Findings 6 and 7 are smaller.

| # | Finding | Affects | Status |
| --- | --- | --- | --- |
| 1 | The automation guidance misses the documentation editor who prompted it | Adopters and us | Demonstrated routing gap |
| 2 | The test for requirements imposed by tools has no destination | Us | Demonstrated loss |
| 3 | Reviewers can discard a soundness defect at the shared filter | Adopters and us | Credible risk |
| 4 | "Permission is not authority" is narrower than the principle it replaces | Adopters and us | Credible risk |
| 5 | An unanswered proposal has two readings at merge | Us | Credible risk |
| 6 | Local pointers do not lead to the new homes | Us | Demonstrated, small |
| 7 | Author and Design grew further past the preview limit | Adopters and us | Demonstrated, partly mitigated |

## Findings

### 1. The automation guidance misses the reader who motivated it

**Where:** "Will someone have to devise this operation again?" at `bundle/implement.md` (published `implement.md:52`). It replaces much of `principle@tools-and-judgement`, which applied to `*`.

**Case:** A contributor renames an entry and re-points citations across 95 files with a throwaway script.

- That is a documentation edit. `record.md:41` says such an edit "can proceed without the implementation method".
- The entry instructions require Investigate, Design and Record before any change. They do not require Implement.
- The new Design passage asks what callers of a proposed feature must build. It does not ask about the contributor's own script.
- Record, Plan and Contribute have no equivalent prompt.

**Why it matters:** This is the plan's own evidence. `docs/open-issues/no-command-renames-or-moves-an-entry-or-a-component.md` lists record migrations done with `sed` and scripts, and says two scripts "rewrote a quotation, a plan argument and a line of code". The people doing that work are the least likely to open Implement.

**Contrary evidence:**
- Investigate asks "What did I have to piece together?", which may lead to a recorded finding. It never suggests a maintained tool.
- Someone may class writing the script as "automation" and open Implement.
- For adopters the passage is still a gain, since they never had the principle.

**What would settle it:** follow a bulk record edit from `AGENTS.md` and see whether the prompt appears before the script is discarded. A one-line cue in a method that reader already has open might be enough.

### 2. The test for requirements imposed by tools has no destination

**Where:** `docs/principles.md:459`, in `responsibilities-and-techniques`: "Demand stronger reasons as recurring cost or restrictions on judgement increase. Apply this test to requirements imposed by tools too."

**Evidence:**
- Neither sentence survives in those words outside the register and plans. I also read the likely destinations for the same idea.
- Author carries the first sentence's reasoning, but its stated occasion is standing instructions. Someone adding a checker rule, a mandatory flag or a refusal has no reason to open it.
- The plan first listed this as a product choice to keep locally: "Which outcomes and actions should the product require across different projects?" Q1255 then retired it because Author teaches it. The owner agreed to that summary, which did not mention the tool clause.

**Partial cover:**

| Draft | What it covers |
| --- | --- |
| `principle:structure-for-judgement` | Required fields, classifications and relationships |
| `principle:conventions-for-modelled-knowledge` | Restrictions on spelling |
| `principle:preserve-opportunities-for-judgement` | Confirmation flags |

None covers a new gate, a refusal or a compulsory operation.

**Consequence:** a checker author can add a rule every adopter must satisfy without meeting the question of whether its recurring cost is justified. This is the additional local choice that `principle:additional-local-choice` says to keep.

**Remaining choice:** the owner may accept the loss. The exchange I read does not show that it was put to them.

### 3. Reviewers can discard a soundness defect at the shared filter

**Where:** the shared fragment `bundle/findings.md`, "Test your own finding": "If your example falls outside supported conditions, could an ordinary use still reach it?"

**Case:** A general reviewer finds that an unusual sequence of safe calls causes undefined behaviour. No ordinary use reaches it. Followed literally, the question points towards dropping the finding.

- The retired `judge-failures-in-context` gave every reader the exception: some guarantees hold independently of expected use.
- The exception is now in Implement (`:432`) and the correctness role (`:49`) only.
- The general, architecture and fitness roles receive the filter without the exception.
- Review says one reader can cover a small fix, so correctness may never be assigned.

**Design has a related timing gap.** The plan says to give "designers and reviewers" the three-way distinction. Design teaches neither the distinction nor a pointer to it. Implement sends doubtful commitments back to Design, which cannot explain them.

**Contrary evidence:**
- Roles tell reviewers to read the methods governing the work, so a careful code reviewer would reach Implement.
- Q1264 deliberately chose Implement and the correctness reviewer.
- I have no observed miss.

**What would settle it:** give a general reviewer an unsound safe API and see whether it is reported. One qualifying clause in the shared fragment would reach every role that receives it.

### 4. "Permission is not authority" is narrower than claimed

**Claim:** the plan (Q1274–1277) says "the shared introduction and Design already distinguish execution permission from authority".

| Text | What it covers |
| --- | --- |
| Retired principle, `docs/principles.md:716` | Any operation. Permission to run a command settles only whether it can run. |
| Shared introduction, `bundle/project.md` | Paid launches, irreversible actions and "project direction" |
| Design | Choosing a solution versus publishing it or discarding work |

**Case:** An agent has working GitHub credentials and considers closing a colleague's issue or commenting on an upstream one. Neither is paid, clearly irreversible or a matter of project direction. The old wording prompts "who decides?". The new wording can be read as leaving it open.

**Contrary evidence:**
- The introduction text did not change in this range. Adopters lose nothing they had.
- Contribute covers integration and publication. Retrospective covers sharing reports externally.
- `design@methodology@routine-tool-permissions` states the general rule, but only maintainers read it.

**Consequence:** a slightly wider permission here, and an existing gap for adopters. If the narrower scope is intended, record it as a decision.

### 5. An unanswered proposal has two readings at merge

**Passages:**
- Shared Design (`:52`): "Within your discretion you can adopt the proposal on its merits."
- Local `integration.md:17`: proceed through the merge, but "Wait … if a question put to them remains open."

**Case:** During autonomous work the agent asks about a delegated choice. The owner answers other points only. The agent adopts its own proposal and finishes.

- **Reading A:** discretion settled the choice, so merge.
- **Reading B:** the owner never answered, so the question is still open and the merge waits.

This range also removed a sentence supporting B from `docs/assumptions.md`: "An unanswered question remains open regardless of why the answer is missing." The draft in `participation.md:131` still says silence "leaves the owner's position open".

**Consequence:** one reader merges something the owner expected to discuss. Another stalls finished work. Adopters are unaffected, because the default integration text has no such condition.

**What would settle it:** the owner saying whether the wait covers every unanswered question or only reserved choices.

### 6. Local pointers do not lead to the new homes

- **Root design map.** `docs/design/README.md:23` describes `tools-and-workflow` as "where a printed path is spelled, and when an ask the checker does not check is read". That file now holds 12 of the 23 drafts, including `protect-project-work` and `incomplete-verification`. Investigate sends readers to these maps, and this entry gives them no reason to open the file. The planned collected reading would reduce the harm, but not for someone following the maps.
- **Audit addition.** `.knowledge-architect/handbook-src/additions/checker-rules.md` tells auditors to include "root principles constraining check". After the switch the drafts sit in several components and have no component list, so the phrase no longer identifies a set.

### 7. Author and Design grew further past the preview limit

Six retirements lean mainly on these two chapters.

| Published chapter | Base | Subject |
| --- | --- | --- |
| Author | 32,319 bytes | 33,468 bytes |
| Design | 31,678 bytes | 33,040 bytes |

`grounding@methodology@handbook-file-reads` records Claude Bash returning only a preview above 30,000 bytes. I hit this too: `cat` on the source of either chapter returned about 2 KB, while Implement arrived whole.

Both chapters were already over the limit at the base. The introduction warns about previews and recommends a direct reader. Author sets 30 KB as a prompt to look for a split, so this is an occasion to look, not a breach.

## What withstood challenge

**Local policy leaking to adopters.** I generated a fresh `--docs-only` project and searched its handbook.
- It contained no citation to one of our own entries.
- The 0.x ranking, the rejection of converters, the `klarch-` scratch rule and our refusal to widen interfaces for tests all stay local.
- Implement tells adopters to check their own versioning policy.
- The `xtask` mention is conditional on a Rust workspace.

**Retired principles with a sound destination**

| Principle | Where the reader meets it |
| --- | --- |
| `judge-design-and-timing-separately` | Design, before alternatives are compared. The architecture role repeats it. |
| `scope-of-a-decision` | Design separates intention, preference and premise, and now covers silence. |
| `preserve-knowledge-for-future-decisions`, `preserve-uncertainty` | Record's essential responsibilities, which are stronger than the old guidance |
| `recover-the-problem` | Design, Record, Author and the knowledge role |
| `verify-claims-before-reliance` | Investigate, including reuse of earlier results |
| `distinguish-review-findings` | The shared findings fragment and Review |
| `test-observable-behaviour` | Implement, before a test is written |
| `actionable-guidance`, `economy-of-delivery`, `evidence-for-methods` | Author, for its stated audience |
| `reliable-explanations`, `purpose-of-structure-and-citations` | Record and the organisation reference. The product half of the second stays local. |

**Bookkeeping**
- The arithmetic holds: 30 active principles, 13 kept, 17 retired, 2 new, 15 drafts, plus 8 assumptions.
- No maintained document outside the plans cites a retiring identity.
- `cargo klarch check` passed, and every generated page was current.

**Force of the shared text.** The new passages read as guidance. I found no optional technique turned into a duty.

## Knowledge at risk at the switch

- **The register introductions have no draft home.** The plan says to preserve them. They explain when a departure is justified, when one counterexample undermines a principle, and which assumptions are necessary rather than merely common. Foundations covers much of this, but a reader who opens a single draft will not see it.
- **Shared text that names the old registers** must change with the readers:
  - the "Where knowledge goes" table in `bundle/project.md`
  - `setup.md`, "Make the first contribution possible"
  - `investigate.md:62` and `implement.md:141`
  - the starter text in `crates/create/src/command.rs:573-586`, which still asks for an "Applies to" list
- **Record tells adopters to give a principle a home but not how to declare one inside a design subject.** They will need that at the same moment.

## Coverage and limits

- **Read:** both registers, the shared handbook sources, this repository's additions, all 23 drafts, and the repository guide. I read surrounding design selectively.
- **Order:** I compared the principles with the handbook before opening the plan. Commit subjects and the diff had already shown me the direction, so this was not a blind reading. Findings 2 and 5 were sharpened by the plan and the owner exchange.
- **Owner exchange:** I read the discussion for Q1251–1289 except part of Q1266–1273. I did not trace Q1015–1050 to the original messages.
- **Earlier reports:** I opened part of one worker report (observation 1958) and did not compare the others.
- **Not tested:** whether agents act on any of this. Findings 3–5 rest on plausible readings, with no observed failures.
- **State left behind:** the trial project was removed, the checkout has no edits, and no process I started is still running.
