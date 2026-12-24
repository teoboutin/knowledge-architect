# Review of module splits and moves (c9312615d against 695981fbb)

The increment is sound, and I found nothing that must block it. The Rust table is correct, and the text carries out what the owner agreed in Q1191–1195. I found one loss in the lasting rationale worth repairing and four smaller risks in the adopter text.

## Findings

### 1. The rationale omits why reach is a preference and what was known about its own example
**Demonstrated loss of knowledge, moderate**

*Location:* `planning-and-implementation.md`, `##module-split-guidelines`, "What can a successful move conceal?"

The subject cites 0ebccb3d3 and says "We have no evidence here of a resulting fault." The project had already examined that commit and concluded more. bd99f2577 added `split-reach-rule` to `crates/agent-skills/docs/design/development.md`, which argued that:

- The widened decoders "guard no invariant". The crate's invariant is that `Invocation` alone runs the process.
- A rule refusing every widening would therefore "make a harmless split a defect".
- Requiring child modules would refuse sibling splits that widen nothing.

I found neither this argument nor a citation of bd99f2577 in the current design record. At HEAD, `split-reach-rule` survives only as passing mentions in issues and old plan material.

*Consequence:* the record says "Prefer preserving reach" without saying what a prohibition would cost. A later editor could tighten the rule, or "fix" the Git module, using the cited commit as a cautionary tale. The project had used that same commit to argue for flexibility.

*Also missing:*
- The handbook says "Strongly prefer", as agreed in Q1193. The record says only "Prefer".
- Q1192–1193 replaced the older duty to explain every widened marker with explaining consequential changes. The record doesn't mention that change.

*Possible repair:* two or three sentences giving the harmless case and the rejected absolute rule, with a pointer to bd99f2577.

### 2. The suggested compile check can reassure falsely
**Demonstrated limitation, low to moderate**

*Location:* `references/architecture.md`, "Try compiling a direct call to the decoder from `report` too."

The table gives the importer's call but not the path `report` should try, or which failure counts as evidence. I compiled these variants:

| Probe from `report` | Result | What it shows |
| --- | --- | --- |
| Crate root sibling, tried at the old path `crate::import::decode` | E0425, not found | Nothing about access. `crate::format::decode` compiles. |
| `pub(crate)` decoder in the private child, re-exported with `pub(crate) use`, tried at `import::format::decode` | E0603, private | Misleading. `crate::import::decode` compiles. |

*Consequence:* someone who reuses the old path, or tries only the definition's path, can conclude that reach was preserved when it widened. Implementation does say to examine re-exports, but the worked example doesn't connect that advice to the probe. The plan notes that E0603 was the expected error, and adopters never see the plan.

*Possible repair:* say to try each path, including re-exports, and to check that the failure is about privacy.

### 3. "A line count alone cannot answer that question" now refers to the wrong question
**Demonstrated wording defect, low**

*Location:* `methods/design.md`, "Would a module split help with the change?"

The sentence before it asks "Who would own each effect, such as writing the file?" Read literally, the text says a line count cannot identify who owns an effect. The agreed point (Q1194, and the design subject) is that a line count cannot decide a split.

*Consequence:* an adopter with an 800-line rule finds nothing that clearly questions it. The table's last row helps only indirectly.

*Possible repair:* name the question, for example "A line count alone cannot tell you whether to split."

### 4. The Planning example checks only behaviour
**Credible risk, low**

*Location:* `methods/plan.md`, "What has to happen first?"

The example runs the input samples before and after extracting the parser. Those samples pass in all three layouts: I got identical results for a valid value, a wrong unit and a malformed number. "Say what should remain equivalent" leaves room for reach and interface, but nothing prompts for them, and the chapter has no link to Implementation.

*Consequence:* a plan modelled on the example could give its reviewer exactly the check this increment warns is insufficient. An implementer who reads Implementation would probably recover, but a reviewer working from the plan alone might not.

*Possible repair:* add a clause asking who can call the parser afterwards.

### 5. General advice now sits under a heading about moves
**Credible risk, low**

*Location:* `methods/implement.md`, "What should a move preserve?"

The opening paragraph predates the heading and applies to any change: "If the change reveals new coupling, decide whether to separate responsibilities…" and "Preserve worthwhile deferred improvements…". Someone who finds coupling midway through a feature isn't moving anything and may skip the section. That is the case the Q1191–1195 proposal wanted to keep: "Implementation can still discover a need that design missed."

*Limit:* contributors are told to read the whole method, so this mainly affects people returning to it or skimming.

*Possible repair:* leave that paragraph under "Adapt the design to the real code" and start the new heading after it.

### Knowledge at risk when the plan retires
The Q453–460 reasoning is that postponing a split can be sensible for each feature yet defer it forever. The plan states this fully. Design only hints at it, and the lasting subject says merely that restructuring "can look unrelated to the immediate fix". Carry the cumulative effect into the subject before retiring the plan.

## What held up

- **Rust table.** Under rustc 1.98.0, edition 2024, every row behaves as stated. A direct call from `report` fails with E0603 in the original and child layouts and compiles with the crate root sibling. Descendants of `import` keep access in the child layout.
- **Rationale on visibility markers.** `pub(super)` on a crate root module does reach `report`, so the same marker can change reach. A helper moved into a child does need parent visibility.
- **Historical evidence.** `nul_strings` was private in `git.rs` and became `pub(crate)` in the sibling `invocation.rs`. The record rightly claims only a change in access. The crate then had just those two modules, so the immediate widening was small.
- **Nearby cases.** The example says when to keep decoding and unit checks together, and handles a legitimate need for unchecked readings. It doesn't push readers towards always splitting.
- **Agreement with the owner.** The owner answered Q1191–1195 with "agreed on all of that". Competing signals, the three concerns, deliberate exceptions and reading difficulty without a threshold all reached the handbook. The preview-limit caution is a useful addition.
- **Replaced Design paragraph.** Its parser example and its question about unrelated concerns both survive in the new text.
- **Mechanical checks.** `cargo klarch check` passed with no findings, and `cargo klarch generate` left no changes in the checkout.

## Coverage and limits

- I tried the methods on small disposable programs, not a real adopter's codebase. This shows what the text permits, not how often readers would go wrong.
- I didn't run the full gates or test suite, or review the wider handbook.
- `design.md` grew from 30,492 to 31,412 bytes. Authoring suggests looking for a split around 30 KB. It was already past that, and my reader returned it whole, so this is only a prompt for later.

## Difficulties with the assignment

- **Conversation pointer.** Line 89100 falls after the discussion. The proposal is at L89079 and the owner's reply at L89088. From 89100 onwards I found only the agent's compilation report at L89116, so a reviewer starting there could wrongly conclude that the agreement was missing.
- **Journal location.** `./journal` works only from scratch, while project commands run in the checkout. My first journal call failed after I changed directory. An absolute path in the brief would avoid that.

All commands have finished. My experiments are in `ex/` under scratch. I left `supplements/` empty because the results are reported here.
