I found four problems the old design had solved with evidence. The current design has dropped or weakened the protection for all four, and nothing in `now/` addresses the evidence behind three of them (the fourth is a deliberate trade-off). In the points below, **Obs** means I read it in the files and **Inf** means it is my inference.

**1. Pipefail went from a setting back to a rule, which the old evidence showed fails.**
- **Obs:** `project-configuration` `##harness-shell-fails-on-a-pipe` explains why setup writes `SHELLOPTS=pipefail` into the harness settings. The rule "don't chain on a piped verdict" alone did not hold. In one adopting project, sessions chained a push or commit on a piped verdict in 5 of 9 sessions, and 3 times pushed a commit that failed the gate. This repo had 5 more cases in a single session.
- **Obs:** `middle/.../guidance/setup.txt:17` still says "merge SHELLOPTS=pipefail". `now/.../references/setup.md` has no pipefail. The only trace left is this repo's own Rust addition, `methods/implement.md:92` ("Run cargo x gates with stdout unpiped"), which is not shipped to adopters.
- **Recover it.** This is the clearest case of a measured fix lost in delivery.

**2. The current design relies on pointers, which the old record measured being skipped.**
- **Obs:** `shipped-set` `##shared-text-fragment` gives the cost of a pointer. Where a pointer stood in for the tripwire standard, about 35 tripwires in this repo and thaum broke its rule. `##one-home-for-head-rules` found about 10 hand restatements with 9 inconsistencies. `##context-cost-of-agent-text` says a pointer costs more than text delivered at the act, and `##rule-home-at-its-act` adds that the primer gets diluted over a long session.
- **Obs:** `now/crates/methodology/docs/design.md` `##guidance-selection` chooses "describe when each method helps and link to it". `AGENTS.md` is a short list of links with "Read the relevant method". Searching `now/` for pointer, skip or dilute finds nothing that engages that evidence. Fragments survive (`references/handbook.md`), so the drift problem stays covered.
- **Inf:** The skip risk is back and nobody has argued it away. The old `##installed-skills` list named the moment to load each skill ("before writing into a design home"). The new index lines say what a method is for, not when to use it.

**3. The end-of-turn record of decisions and side findings disappeared between `middle/` and `now/`.**
- **Obs:** `##decisions-reported-to-the-owner`, `##a-goal-reading-is-reported` and `##met-outside-the-task-outcomes` rest on two points:
  - a decision made and reverted within one session never reaches a commit;
  - the owner saw small findings get lost as one-line mentions inside long reports.
- **Obs:** `middle/.../session.txt:32` kept both sections. `now/` has no "Decided" and no "Met outside the task" anywhere. All that remains is `AGENTS.md:10-11`, "report consequential choices".
- **Recover at least the structural rule** that each item is listed with its outcome, because "a mention inside other prose does not count".

**4. The machine-local file moved and lost both automatic loading and its admission test.**
- **Obs:** `##local-file-machine-facts` limits the file to facts no commit can make false, and says such a fact is never the ground of a decision. The case that started it: a session on the owner's machine followed harness instructions written for cloud sessions. `##local-file-one-per-main-checkout` measured that nested worktrees load the main checkout's `CLAUDE.local.md`.
- **Obs:** Now the file is `.knowledge-architect/local.md`, which no harness loads by itself. `AGENTS.md:59` points to it "if present", and the reader has to find it via `git worktree list`. `references/setup.md` says only "record machine-specific information in the ignored local file named in AGENTS.md". `middle/.../setup.txt:5` shows the migration.
- **Inf:** This trades automatic loading for working the same under any harness, and that is a reasonable choice. But the admission test and "never a decision's ground" were dropped along the way. The test is short, works for any harness, and is worth bringing back.

**Survived in good shape (Obs):** `##installed-skill-takes-precedence` became `##configured-workflow`. The question-authority routing became the Authority section of `middle/.../session.txt`, where the old counterexample of thaum questions answered by the rules text justified it.

**Can safely go:**
- The opt-level heads (`##workspace-opt-recheck`, `##release-maintenance-build`) and `##project-name-prefix`, `##installed-text-omits-the-prefix-collision`, `##saved-workflow-name-is-its-file-stem`, `##no-routing-table`. These are Claude-skill packaging mechanics that the new catalog makes unnecessary. Setup in `middle/` already compresses the opt-level heads to one paragraph.
- The `primer@checker-model` grammar dump, as long as the principle in `##rarer-checker-rules-by-findings` stays. That principle is to teach the model up front and leave uncommon rules to the checker's findings, which name the repair. `##primer-limit` explicitly rejected a size cap in favour of a content test, and that is worth keeping as the criterion for what goes in `AGENTS.md`.

One check I couldn't do: `.knowledge-architect/guide.md` and `development.md`, which `now/AGENTS.md` links to, are not in this corpus. The protections in points 1 and 3 might live there.
