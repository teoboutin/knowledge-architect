# Instructions review: coherence, convergence and premortem

**Subject:** the index against `cb252175c`. It covers `84ac835c8` (reconsidering the whole) and the staged premortem change.

**Verdict:** The two sections work. A reader can reconsider the whole design and trace a credible failure without producing any document. I found no demonstrated defect that blocks integration. Finding 1 deserves a decision first because it touches an essential responsibility. The others are smaller.

## Findings

### 1. The accepted-risk passage never mentions the owner (credible risk, moderate)

**Where:** `methods/design.md:519-523`

**Case:** A design retries a paid worker when its answer is lost, accepting that some work may be paid for twice.
- The passage tells the designer to consider an independent reviewer of "why *you* would accept them", then stops.
- One reader gets a reviewer's agreement and proceeds. Another sees that the owner bears the cost and asks them.
- The table above it sends only "a misunderstood need" to the owner.

**What limits it:** The essential responsibilities (`:19-21`) and the authority table (`:44-47`) still require involving the owner. `review.md` also sends consequential priorities to them. The gap is at the point of use, where review could pass for authority to accept the risk.

**What would settle it:** whether accepting such a risk is meant to be within the designer's discretion.

### 2. An accepted risk no longer prompts "what would reopen this?" (lost guidance, low to moderate)

**Where:** the replaced paragraph offered "identify an observation that would justify reconsideration". The new section has no equivalent.

**Case:** In the retry example, the owner accepts occasional duplicate payment. Nothing here prompts anyone to say what frequency or cost would change that. "There is no need to prevent, record or monitor every possibility" (`:516-517`) is sound for imagined failures, but it is the nearest advice for an accepted one too.

**What limits it:**
- `:136` asks what would change the judgement while alternatives are being compared.
- `:551-552` asks which discoveries should return to the owner, but only for autonomous handoffs.
- `record.md:338-340` covers silent failures.

The design record points to `design@methodology@tripwire-admission-test`, but readers of the chapter don't see that pointer. The plan also dropped its "warning or follow-up if it will help someone act" clause without explaining why.

### 3. The worked estimate cannot support its own conclusion (demonstrated, low)

**Where:** `:500-503`

The reader is told to estimate reading time from **one sample report** and the number of readers. The next sentence depends on how much time goes into **reconciling overlapping accounts**. One report cannot show overlap, so the estimate favours shortening reports, the remedy the example argues against. Comparing two or more reports on the same question would reveal the overlap.

### 4. The premortem lost its proportionality condition (credible risk, low)

**Where:** `:482-484`

"When the stakes warrant it" became "as soon as a promising direction emerges". The next sentence says where the technique is "particularly useful", which does not say when to skip it. This chapter is read before every change, so a literal reader could run a premortem on a small correction.

**What limits it:** "Try" marks it as guidance, and `:18` says an ordinary correction can need no discussion.

### 5. The historical cases will lose their sources when the plan retires (knowledge at risk, low)

**Where:** `participation.md`, `design-premortem`

The record-search and retrospective cases are described as happening "here", with no locator. The locators (`8c994ace2^`, `9f2abcf47^`) exist only in the plan and its material. Neighbouring subjects cite theirs directly.

## Trials

**Ordinary use:** a `--json` option for a listing command, where the discussion then reveals that the only consumer wants a count.
- The changed premise triggers "Would we still propose this solution?".
- The questions lead to dropping the format or offering a count.
- "Check what else the existing solution does for its users" guards against removing too much.
- No written output is requested. The three-concern table helped separate following a premise from reconsidering the whole.

**Accepted risk:** the paid retry.
- The faithful-implementation framing moved me past coding mistakes to a user who is billed twice while everything works as designed.
- The table led to the premise about what evidence survives an interruption.
- Asking the reader to assess consequences before hearing the justification is usable and agrees with `review.md`.
- Findings 1 and 2 appeared at the next step, deciding what to do with the assessment.

## Challenges the work withstood

- **Reopening settled choices:** the triggers are specific, and `:118-121` still protects owner rulings.
- **Paperwork:** neither section asks for a ledger, a cadence or an outcome per cause. The history report blamed that procedure for most of the old burden.
- **Earlier content:** the supported-conditions advice survives as a table row, and "could two responsibilities now be one?" survives in the new section.
- **Record against evidence:** the deliberation supports the record-search case. The slips spec and history report support the claim that plan review reopened a risk the designer had already named. The record states that these cases do not show frequency.
- **Plan notes:** they match the chapter on occasions, no fixed cadence and no separate record, apart from the omission in finding 2.
- **Publication:** the published chapter matches its source once maintenance comments and link forms are accounted for. At 28.5 KB it is under the 30 KB prompt to look for a split.

## Coverage limits

- I had no transcript, so I could not check the plan's "agreed" statements for Q1129–1134 against the owner's words.
- Both trials were on paper by one reader. They say nothing about how reliably agents will notice or apply the sections.
- I read the diff before the full chapter, so I did not test unaided discovery. I had also seen the record's file names, but not its reasoning, before forming a view.
- I read selected passages of the historical specs and did not check the third case (`e31916807^`).
- I ran no gates or `cargo klarch check`, so citation resolution is unchecked, except that I confirmed the `tripwire-admission-test` heading exists. I made no edits, network requests or paid calls.
