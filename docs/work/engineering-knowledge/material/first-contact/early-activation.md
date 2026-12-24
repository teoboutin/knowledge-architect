I found four lessons worth recovering and a few things that can safely go. The recurring problem is the same in each case: in now/, a method takes effect only if the session has already judged that it applies. Old/ was redesigned specifically to stop relying on that judgement. Throughout, "Observed" means it's in the files and "Inferred" is my reading.

**1. The design entry trigger fell back into a pattern the old design had rejected.**
- Observed: old `design@agent-skills@settled-means-recorded` (old/crates/agent-skills/docs/design/design-skill-and-heads.md:97–136) rests on real sessions. In the cloud sessions behind pull requests 24 and 25, the design skill's full description was listed, yet neither session loaded it before building what the owner asked for. One recorded an addition to a decision with no grounding. The trigger they ran under, `rejected@agent-skills@trigger-judges-settled-design`, asked them a question only the skill answers. The fix made the exceptions things a session can see: a plan, a ruling, a decision entry, a failing test, or a change that decides nothing. Middle kept this (middle/crates/methodology/src/guidance/session.txt:4).
- Observed: now/AGENTS.md:13 says only "Read the relevant method when starting a substantive activity." The test for what needs discussion sits inside the design method (now/.knowledge-architect/handbook/methods/design.md:8–15).
- Inferred: a session has to read the method before it can tell whether it needed to read it. That is the failure seen in pull requests 24 and 25.
- Recover: a visible entry condition in AGENTS.md. For example: the owner asks for a change that no plan, ruling, decision or failing test already states.

**2. The rule "load recording before writing a decision" was lost.**
- Observed: old `design@agent-skills@design-home-write-loads-recording` (same file, :538–594) loads the recording skill with no condition, keyed on the file about to be edited. The evidence: in pull requests 106 and 114, review repairs split decisions and edited them without that load. Middle kept the rule (session.txt:6, bounded.txt:2).
- Observed: now/ has only one trigger of this kind left, and it is for Rust: "Read development.md before editing Rust, even inside another task" (now/.knowledge-architect/handbook/methods/implement.md:92). record.md is reached only through "[Preserve]" links in other methods' prose.
- Recover: the same pattern for writing into decision, principle, assumption or rejected-design files.

**3. Delegation's default was reversed without visible new evidence.**
- Observed: old `primer@dispatching-work` and `design@agent-skills@session-carries-its-own-work` let implementation run in a separate agent only where a plan carries the whole design. The rationale was the owner's report of unexpected behaviour and of slower work when the work was divided up (`rejected@agent-skills@work-divided-by-judgement`).
- Observed: now/crates/methodology/docs/design.md:356–364 frames delegation as useful and calls the cost "still uncertain". Handbook design.md:121–123 says "Settle those choices before delegation." The issue it cites, `issue@methodology@cost-of-implementation-delegation`, appears nowhere in now/ except that citation.
- Observed: the guard against "always dispatch X" rules spreading by analogy, `design@agent-skills@dispatch-fixed-only-on-a-step-property`, already has no counterpart in middle's design.md. Middle states only "where independence is owed" (session.txt:19).
- Recover: that guard, as a test for authors and reviewers. Then either write the missing issue or restore the old default.

**4. The bounded-versus-full test was replaced by a judgement about size.**
- Observed: old and middle classed work after grounding, by whether each affected component keeps its function and contract and the work fits one branch (`design@agent-skills@bounded-path-in-design`). That replaced `rejected@agent-skills@bounded-by-three-conditions`, under which two of three counted uses were misclassified. It also states that "a one-sentence reversal is the change that most needs the discussion" (:206).
- Observed: now's table has a "Routine implementation detail → proceed" row, but its rounding example (design.md:22–24) carries the old lesson.
- Inferred: the routine-detail row lets a session fall back on judging by size. Pairing it with a function-and-contract check would keep the lesson without the old procedure.

**Can safely go:**
- The old skill descriptions: single 150–200-word sentences of "MUST use…" triggers (old/.claude/skills/knowledge-architect-design/SKILL.md:3). The failure in finding 1 happened even with the description listed in full. What made the fix work was conditions a session can see.
- Middle's tool-chosen guidance (`guidance --activity` with conditions). now `##guidance-selection` argues well that the agent would have to keep re-describing the situation in a second form.
- The rules on decision titles (`title-misleads-bar`, `no-title-word-bound`), the "frontier-tier only" label, and the shared-fragment machinery.
- The old "one verification is a minimum" chain has been softened into "in proportion" (now design.md:203–213). The core still holds: check doubtful dismissals, and a verdict alone needs no further round. That softening looks safe.

**The common thread** (inferred): now/docs/principles.md:286 says to "describe an occasion the reader can recognize". The now/ methods mostly describe occasions a reader can only recognise after reading the method. The old evidence says triggers should be keyed on acts or files the session can see before it loads anything.
