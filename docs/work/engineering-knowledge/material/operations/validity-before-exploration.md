# Validity before exploration

Operation `8fd696d4772e7bca0d6ea19b8a2a303f`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 6da4cfaca, compared with 9b691317e.

I found no defect in the record's structure. The checker passes at 6da4cfaca, and Q1322–1325 are written down faithfully. The problems are in how the outcome was reported to the owner and in earlier agreements that now conflict with the new principle without saying so.

**What I could check.** I read the owner and agent messages from Q1321 (L96921) through L97898, using `--latest` to reach past the review boundary. No final report to the owner exists yet. The last message is L97898, which says a Claude reviewer is checking the account. So my judgement of the account rests on L97797, L97807, L97860, L97868 and L97898. I read the full diff 9b691317e..6da4cfaca and opened the design subjects it cites. I also read worker reports 3515 and 3519 for earlier agreements.

## Findings

**1. The release assessment was promised but not done, and the owner wasn't told (omission in the account).**
- The owner's question at L97806 was: "We have to consider whether they block release though."
- At L97807 the agent said it would "assess what needs to happen before release". At L97860 it said: "I'll distinguish the two defects in the release assessment."
- What the commit actually does in `docs/roadmap.md` is add an item under "Before the next release" that only says "Assess two ways exploration can silently lose a caller…" and "Decide what protection must ship…". That is a reminder to assess later, not an assessment.
- The commit also moved `issue@query@show-answers-otherwise-than-the-check-on-some-references` out of "Unordered" and into that section. This changes the release priority.
- L97898 mentions neither the roadmap change nor that the release question is still open.
- **Consequence:** the owner could reasonably think release blocking was assessed and found unproblematic. In fact the question is still open.

**2. The design just delivered for Q1321 now conflicts with the principle and isn't marked as superseded (stale current promise).**
- `design@query@reverse-lookup` (`crates/knowledge/query/docs/design/general/what-the-commands-answer.md:120`) still says two things the principle now rules out:
  - "If a broken hierarchy prevents collecting declarations… report that limitation and retain the citation sites."
  - "When that fails, keep the command failure and give the available citation sites for manual investigation."
- The new principle requires the opposite for exploration: establish project-wide validity before answering even a local query, and otherwise send the caller to the checker.
- The owner approved that reverse-lookup behaviour only about 20 minutes earlier (L96996, L97407, L97422).
- L97898 says the agent "marked the older allowance for partial exploration as superseded". That is true for Q1003–1006, `run-phases.md`, `register-partitions` and `registers.md`. It is not true for the freshest instance: the new issue lists reverse-lookup only under "Revisit", and the subject itself has no qualifying note.
- The owner should hear that this part of the Q1321 work is reversed in direction.

**3. An existing open question about Model is now answered in direction, but it was left unlinked and still states the old rationale.**
- `crates/knowledge/model/docs/open-issues/the-structural-findings-might-be-checked-at-scan-time.md` asks essentially the Q1323 question.
- It still says `show` relies on reading a wrong model "since what it prints exists whatever else the model misses". The record now calls that argument flawed.
- The new `validate-record-for-exploration` issue doesn't cite it.
- **Consequence:** the later branch the owner deferred to could find two issues covering one decision, one of them arguing the rejected premise.

**4. Another worker-selection caller isn't named or qualified under Q1325.**
- `design@query@audit-inventory` builds assignment lists for audit workers. It requires validity only "through phase 3" (structural), and it deliberately keeps unresolved guards marked in its output.
- Under Q1325 it would need relational validity too, and that design isn't qualified. The issue's "Inspect both command and programmatic callers" may cover it, but only implicitly.
- Under the owner's operating conditions a dangling guard should already fail the checker, so the practical risk is low. This is a gap in the record, not a demonstrated defect.

**5. A tension with the owner's premise appears only in the roadmap.**
- The roadmap says to "Check the exposure during adoption and migration, when a contributor may consult a temporarily broken record." That questions the owner's L97678 premise: "A broken check is never a lasting state."
- Q1322 and the principle rest on that premise. The design subject only says "For the brief period of repair…" and doesn't mention adoption.
- This limit should have reached the owner as a qualification of Q1322, not just a roadmap note.
- I did not test whether adoption actually leaves the checker failing for long; `legacy-records` may make this moot. Settling it would need an adoption trial.

**6. Smaller issues with how things were presented**
- **The generic-path defect wasn't new.** L97860 says "I found a separate release concern", but the generic-path defect was already recorded in the query issue at the base revision. The plan text ("confirmed") is accurate; the chat message overstates the novelty.
- **The commit title suggests a behaviour change.** It reads "Require a sound record for exploration and separate diagnosis from lookup" and touches the `[model, query, cli]` scopes, but it changes documentation only. Someone reading `git log` could believe `show` now refuses over a broken record.
- **The principles copy drops the qualification.** The copy in `docs/principles.md` and `show principles` leaves out the design subject's "Adoption" section that keeps the gap visible. Because a principle is design guidance this is acceptable, but the "current gaps explicit" promise at L97868 is kept only in the design subject. `crates/cli/README.md` does now warn users to run `check` first, which covers the user-facing side.

## What holds up
- **The decisions are recorded faithfully.** Q1322 (whole-project scope, with the accepted cost), Q1323 (Model owns structural and relational validity), Q1324 (policy stays in Check, with the rejected-approach example) and Q1325 (worker selections) are all in `recording.md` and `design@knowledge@validity-for-exploration`.
- **Separate branch:** the owner's "later branch" instruction is respected; the work is a separate task issue.
- **The principle is usable:** it includes a way to apply it ("try leaving a source unreadable…").
- **The checker passes:** `cargo klarch check` reports no findings, 1143 entities.

**Not checked:** whether the commit was pushed (L97898 doesn't say), and transcripts from other sessions. I made no edits, and nothing I started is still running.
