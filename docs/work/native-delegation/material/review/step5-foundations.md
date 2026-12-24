# Foundations review of `goal@independent-review`, 9a78468f9..e87c34b93

**Question given:** do the commitments still fit together, with each other and with the principles and operating
assumptions, and do they say what the owner wants? The goals on native delegation and orchestration are already due
for removal, so I did not judge them.

L<n> is a line of session c751a0e2. "Scrutiny design" is
crates/knowledge/methodology/docs/design/investigation-and-review/independent-scrutiny.md.

## Conclusion

The new paragraph carries the substance of Q1464, Q1471, Q1474 and Q1475. It contradicts no other goal, principle or
operating assumption. One question needs the owner: the goal can now be read as making examination of a plan mandatory,
while the design record says it is no duty (finding 1). The other findings are smaller.
The owner has been shown the final text (L2153). The transcript ends there, with no answer yet.

| Owner's statement | In the goal | Verdict |
| --- | --- | --- |
| Q1464 (L682, L683): exempt *opening* an issue that only records an observation. Closing raises a question (stated back at L712). | "An issue that only records an observation needs none." | Restored, slightly wider than agreed (finding 2) |
| Q1471 (L1546): each question answered, before integration, one answer required | Kept word for word | Matches |
| Q1474 (L1742): "yes looks safer" | "A plan and the work that carries it out are examined separately." | The sentence proposed. Can be read further than the rule behind it (finding 1) |
| Q1475 (L1742): yes, a general review can be enough if no question fits | "Any work beyond a trivial correction gets at least one such reader." | Matches. The condition about a general review is in the review method and the design, a suitable place |
| L782: one mandatory round, repairs left to the agent | Last two sentences, unchanged | Preserved |

## Findings

### 1. Is examining a plan now mandatory? The goal and the design record answer differently
Demonstrated tension in the text. Which answer the owner wants is uncertain. No effect on an agent was tested.

- docs/goals.md:207: "A plan and the work that carries it out are examined separately." The review method repeats it
  among its *essential responsibilities* (review.md:17), which are mandatory.
- Scrutiny design, lines 226-229, on having a plan examined before building on it: "It is strong advice and no duty.
  Nothing at integration requires it." Line 639 of the same file says "A plan is examined separately from the work".
- AGENTS.md states only one direction: "Reviews of a plan do not count for the work that carries it out."
- The owner's own words are that direction too: "the reviews done on a plan do not count for the same rounds as
  reviews done on the work itself" (L907). Q1474 called the new sentence "your rule". It did not say that it could
  also require a review of every plan.

Case. A session writes a two-page plan, implements it on the same branch, and gives one general reader the finished
range, plan included. By AGENTS.md and the design this can be integrated. By the goal and the method, the plan was never
examined separately, so an essential responsibility was missed and only the owner can excuse it.

The new minimum adds to this, since a plan is itself work beyond a trivial correction.

If the owner meant only that a plan's review cannot stand in for the work's, wording such as "A review of a plan does
not count for the work that carries it out" says so and leaves the design true. If they want every plan examined,
the goal stands and lines 226-229 are wrong. This is a change of purpose, so it is the owner's choice.

### 2. The exemption covers the issue, where the owner exempted opening it
Small difference in wording. AGENTS.md and the review method say "opening".

Case. Someone closes an observation issue, having concluded that the observation was harmless. The review method's table
asks who depended on it. The goal says an issue of that kind "needs none". The goal outranks the method, so it could be
cited to skip the reading. "Opening an issue that only records an observation needs none" would match what was agreed.
This is an editorial correction towards an existing agreement.

### 3. The integration step does not mention the new minimum
Demonstrated omission in an instruction that applies the goal.

contribute.md:23-27 and :68 ask the contributor to confirm that someone answered "each question the work raises".
Neither says that work with no apparent question still needs a reader. That is exactly the case Q1475 was about: an author
who believes nothing changed finds no question, and the check at integration passes. AGENTS.md and the review
method do state the minimum, so a session that reads them is covered. Contribute is the last place to catch the gap.

### 4. What would reopen the minimum is recorded only in the plan
Knowledge at risk, no defect today.

The plan (docs/plans/native-delegation/README.md:732-734) says to return to the owner if short edits to designs cost more to
review than the reviews find. The minimum makes such readings more frequent. The scrutiny design gives the
reason for the minimum but no sign that it costs too much. It gives one only for unreviewed repairs. The plan will be
retired. `goal@lifetime-economy` and `principle@lifetime-cost-of-work` are the commitments that would need this.

## Challenges the wording withstood

- **Does the minimum bring back rounds on repairs?** A substantial repair is work beyond a trivial correction. The
  goal then speaks of repairs specifically and leaves them to the contributor, as do the review and contribute methods. The
  specific sentence governs, and L782 is preserved.
- **Can one general reader still satisfy the goal when a transcript reading is due?** No. Each question still needs its
  answer, and the minimum adds to that.
- **An author who sees no question.** The gap reported by the previous foundations review is closed in the goal itself. It no longer depends on the method's table.
- **An issue that settles a design.** It does more than record an observation, so it still needs a reader.
- **Owner's authority.** The goal names no exception. The register opening puts the owner's authority first and AGENTS.md
  allows case and standing exceptions, so `goal@owner-direction-and-authority` holds.
- **`goal@extensive-agent-assistance` and `assumption@routine-agent-access`.** A mandatory reader would stall sessions
  if each launch needed permission. Q1473 removed that, and AGENTS.md says so.
- **`goal@supported-agent-harnesses`.** The goal names no harness mechanism.
- **`principle@preserve-opportunities-for-judgement`** asks what goes wrong without a mandatory step. The scrutiny design
  answers: the author's belief that nothing changed goes untested.
- **Earlier commitments.** Nothing in the previous text disappeared. The register opening, group introductions, other goals,
  principles and assumptions are unchanged in the range.

## Coverage and limits

I started without the author's conversation. My context held one owner message (Q1477), the owner's standing instructions
and a copy of AGENTS.md. My role was read from its file in the slot, in full.

Read in full: docs/goals.md, the review method, the foundations reference, AGENTS.md at this revision, and the
principles and assumptions, the scrutiny design except a stretch of its middle that my output skipped (part of the
disputed-instructions and transcript-review subjects), and the exchange from L1546 to its end at L2153. Read in part: the
native-delegation plan, the plan, record and contribute methods, and the earlier foundations and transcript reviews. I read those two before
finishing my own assessment, so agreement with them is not independent.

For earlier messages I read all owner messages the tool labels as such, the queued one at L907, and the agent messages
around Q1459 to Q1472. I did not read tool calls. `cargo klarch check` passed, which says nothing about meaning. I ran no
agent on the wording. I changed no tracked file.
