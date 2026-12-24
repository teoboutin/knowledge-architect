## Instructions review: technical design guidance, staged against HEAD

**Verdict:** The walkthrough and the owner-understanding table work, and improve on HEAD. The part about commitments in examples needs repair. A designer or implementer can still follow it faithfully and lose an agreed interface. I'd fix findings 1–3 before relying on this for a handoff. No findings block the structure itself.

### Findings

**1. Consequential gaps no longer have to be settled before delegation (demonstrated loss)**
- **Passage:** `.knowledge-architect/handbook/methods/design.md:439-444`. HEAD said "Settle those choices before delegation." The replacement covers a technical premise, a changed commitment and a choice the owner reserved. Everything else falls under "Make the remaining discretion clear."
- **Case:** A new command's `--json` fields were never discussed. Two implementers would produce incompatible output. No premise is in doubt, no commitment changes, and the owner reserved nothing. The designer can declare it discretionary and hand off.
- **Evidence:** This is close to the W2 failure the plan cites. The received report lists the flags, `--json` fields, take-id format and state location among its gaps.
- **What still helps:** The Participation row asks for discussion of consequential choices, and "Prepare for autonomous implementation" says to work through behaviour and architecture. Neither is repeated at this last check.
- **Record:** I found no reason given for the removal. The working document still says unattended implementation needs "settled behaviour and architecture" (`docs/plans/engineering-knowledge/design.md:238-242`).
- **Possible repair:** Keep the new routes and add the missing case: settle other consequential differences with the owner or by explicit delegation.

**2. The example ties a commitment to existing users (credible risk)**
- **Passage:** `design.md:317-324`: "If scripts already use the agreed flag to retrieve a particular attempt, preserve both the spelling and the selection rule."
- **Two readings for a new command with no scripts yet:**
  - The agreement itself binds the implementer.
  - Nothing depends on the spelling, so renaming it is an implementation detail.
- **Consequence:** New interfaces are the usual subject of a design discussion, and W2 concerned one. The only worked example leaves that case open.
- **What still helps:** The plan chapter says a command "may promise an exact flag spelling", but gives no way to tell when it does.
- **Possible repair:** Separate the two grounds. One is what participants agreed for a new interface, the other is what existing callers rely on.

**3. An unmarked example has lost its default, and the implementer's chapter was not updated (credible risk)**
- **Passages:**
  - `methods/plan.md:80-84` drops "A working example in the plan is illustrative." It asks authors to mark agreed choices, but doesn't say how to treat an example they left unmarked.
  - `methods/implement.md:11-15` is unchanged. It lists "suggested implementation and examples" apart from the chosen design, and says "Adapt a mistaken example while preserving intent."
- **Case:** A plan shows `report --attempt 42` with no note. The real parser already uses `--attempt` for something else.
  - One implementer renames the flag as a mistaken example.
  - Another treats the spelling as agreed and returns to the owner.
  - A third forces a mistaken sketch into the code.
- **Record:** `design@methodology@technical-understanding` says a reader can "recognise when a discovery instead calls the agreement into question". The implementation chapter never gives that cue for an example. The same subject notes that an example can be the only expression of a commitment, which is exactly when a missing note matters.
- **Possible repair:** In the implementation chapter, distinguish correcting an incidental detail from changing an agreed property. When the status is unclear and the difference matters, check the agreement or ask.

**4. The plan's account of W2 omits the ruling that followed it (demonstrated gap in the record)**
- **Passage:** `docs/plans/engineering-knowledge/design.md:155-160` presents W2 as a reason to qualify the advice. It doesn't say the project had already done so.
- **Evidence:** At v0.12.0, `crates/agent-skills/content/skills/planning/SKILL.md:232-236` says a decided interface, "such as a command line, its flags or an output format, is no snippet: it is stated as text in the decided design." The 0.12.0 changelog has the matching entry. The cited intake analysis records the owner's agreement to that outcome.
- **Consequences:**
  - This is recovery of a qualification lost in the handbook transition, which is this undertaking's own subject. The note reads as a new discovery.
  - The new plan example says "the sample output merely illustrates the information to return." That is legitimate for some commands. But it uses output, one of the ruling's named interfaces, as the example of what can vary, and never mentions the opposite case.
- **Possible repair:** Cite the earlier rule and the ruling. In the example, say when output is itself agreed, for instance when scripts parse it.

**5. The README sends the owner to the wrong question (demonstrated defect)**
- **Passage:** `docs/plans/engineering-knowledge/README.md:45` now labels the row D2 but keeps the question "How would an owner change the comparison before being asked to choose?"
- **Evidence:** In `design.md:340-348`, D1 is the export dialogue, which matches that question. D2 asks when naming a distinction improves technical work. Q1117–1120 already covered vocabulary, and the README says separating responsibilities comes next. Neither label leads there.
- **Possible repair:** Add a question about separating responsibilities and point the row to it.

### Smaller points

- **Source description:** The plan says "See the report under docs/retrospective-reports". At that revision the file is an intake analysis of the report. It supports the claim of eleven points. The detailed list of gaps is in the received file, which I found only in the owner's local archive.
- **Knowledge at risk:** The lasting design subject explains the example problem without its evidence. W2 and the owner's ruling should be reachable from there before the plan retires. The neighbouring vocabulary subject already does this for its own case.
- **Opportunity:** The record warns that a test can supply "a simulated observation that the real system has no way to make." The design chapter says to test the real effect separately, but not to ask whether the backend can supply that observation at all. One question in the interruption example would carry it.

### What the change withstood

| Trial | Result |
| --- | --- |
| Lost answer from a paid worker | The questions separate a surviving report, a possibly running worker and an unknown outcome. They agree with `former design conditional-launch (execution)`: a lost reply alone doesn't justify a second launch. |
| Interface revised after a failure | The text sends the revised interface back through both the ordinary request and the interruption. |
| Scientific calculation | The negative-variance case gives the owner something real to judge and asks for an independent calculation. The plan's fuller numerical reasoning isn't needed for that. |
| Burden | "Use the example to decide where to go deeper" keeps the subject table from becoming a required inventory. |
| Removed walkthrough advice | Responsibilities, interfaces, representations, algorithms and verification all survive in the new sections. |
| Design record | It explains why both extremes fail: treating every detail as binding, and treating the whole example as illustrative. |
| Published copies | Both chapters match their sources by comparison, apart from maintenance comments and expected link and command substitution. |

### Coverage limits

- I read the staged diff, both changed chapters, the implementation, architecture and test-oracle chapters, the changed design record, the design working document and the W2 sources. I read selected parts of the reviewer roles, the plan's README, and the planning and implementation working documents.
- I had no transcript of Q1121–1124. I can't confirm what the owner agreed there, including whether they approved the change in finding 1.
- The trials are my own reasoning, not observed agent behaviour. They show possible misreadings, not how often they would happen.
- I ran no gates, record checks or generator, and changed no files.
