I compared the issue-closure, reopening, harvest and migration rules across `old/`, `middle/` and `now/`. None of the three trees contains actual `open-issues/` entry files, so the real historical examples come only from rejected entries and the measurement notes. Labels: **[count]** recorded figure, **[judged]** an agent's reading, **[reported]** the owner's account, **[hypothesis]** my inference.

**Closing and reopening**
- **Old** (`old/.claude/skills/knowledge-architect-issue-tracking/SKILL.md##movement-instruction`): a fixed defect is deleted, not marked resolved, and its history lives only in the fix's commit message. Anything still live must move to its proper home first. Dangling references are the work list a deletion creates.
- **Now** (`now/.knowledge-architect/handbook/methods/record.md` "Track unfinished work") keeps the move-then-delete order. It adds that another solution can meet the need or the concern can lose its purpose, and says to explain what resolved it. It doesn't say where that explanation goes.
- **Contradiction:**
  - `middle/.../guidance/issues.txt`: close a `todo` once the plan that schedules it is committed.
  - `now/.../methods/plan.md:93-94` and `record.md:158`: a defect stays open even when a repair is planned.
  - These differ in kind (todo vs defect), but the rule for "planned work" changed direction.
- **Issue kinds changed.** `deferred` (with its trigger test) and `design` are gone; `opportunity` and `task` are new. The trigger test's reasoning (a size threshold "fires on whoever happened to add the last line") has no visible home in `now/` [hypothesis: lost].
- **Reopening:** `middle/crates/methodology/docs/design.md##late-execution-gap` says to hold dependent changes and reopen; `now/crates/methodology/docs/design.md:229` keeps this.

**Tripwires: why most can retire**
- **Evidence:** the owner dropped 23 of 66 ruled causes [count]. About 45 of 64 tripwires watched failures that a review, test, the checker or the owner caught anyway [judged]. Source: `rejected@agent-skills@owner-rules-each-tripwire`, carried into `now/crates/methodology/docs/grounding/workflow-experience.md`.
- **The old workflow caused this:** the owner had to rule on every premortem cause.
- **Now:** `now/.../design.md##tripwire-admission-test` replaces the four conditions and the exits with brief prose. Its claim that "an arbitrary release horizon could expire" without observing anything has no count behind it in this material [hypothesis].

**Harvest and plan retirement (kept well)**
- **Evidence:** `rejected@...@plan-document-deleted-with-its-harvest` records that review briefs named the deleting commit's parent, and a history edit then removed that commit from the branch.
- This survives in `now/.../design.md##plan-lifetime` and `plan.md:97-103`.
- `old/crates/agent-skills/docs/design/audit-method.md##recorded-finding-waits-only-on-a-reason` (an audit repair closes the recorded issue unless the entry holds a reason to wait) has no counterpart in `now/`.

**Reasons across migrations: the main risk**
- `now/` has no `rejected.md`. Alternatives now go beside the choice (`##rejected-citation-direction`), and `now/.../references/setup.md:90-94` says to inventory old rejected entries.
- **Hypothesis:** many middle "kept on a doubt" entries point to tripwires as the condition for bringing them back (e.g. `##session-rereads-every-draft` → `verifier-refutes-a-true-finding`). Without the rejected register and the movement rule, that link is easy to lose.
- `workflow-experience.md` cites `rejected.md, <slug>` as plain text pinned to the commit "Migrate open issues and separate leads from commitments". These citations are only reachable through history and aren't checked.
- `now/docs/principles.md##preserve-knowledge-for-future-decisions` keeps the reasoning for issues living in the repository (offline access, one less service), not a missing tracker.

**What can retire**
- **Because the old workflow caused the problem:** `owner-rules-each-tripwire`, `owner-rules-each-intake-finding` (305 of 356 outcomes approved or accepted [count]), `one-repair-per-finding` (about 25 interaction findings at pass 3, a figure from auditors' returns), and `decision-lined-in-the-commit-that-writes-its-head` (27 of 37 findings repaired by history edit [count]).
- **Because conditions changed:** the record-search entries (`whole-record-search`, `reviewer-additions-as-seeds`) and `one-agent-reads-every-standing-entry` (thaum's standing entries at 318,947 bytes).
- **Because they cost little to lose:** generated `index.md` and the `--staged` index steps; `thread-slug-is-entry-id` (that the rule caused the observed findings is "not traced").

**Strongest alternatives worth keeping visible:** `retrospective-finding-straight-to-issue` (14 of 40 findings mishandled [count]), `finding-reported-not-recorded` [reported], and `work-divided-by-judgement`. Its costs are suspected but not measured, and it is still open as `issue@methodology@cost-of-implementation-delegation`.
