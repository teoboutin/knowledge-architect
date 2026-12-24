I found five things worth your attention. Three are mechanisms that HEAD lost or weakened, one is a convention left orphaned, and one is obsolete by design. I only read the targeted files, so this is not a full catalogue.

**1. Issues no longer need a closing condition (weakened, and the checker no longer enforces it)**
- **Observed:** in v0.12.0, every issue had to say "What would close it", and an issue without one was "a wish" (`v0.12.0/crates/agent-skills/content/skills/issue-tracking/SKILL.md`:102-104). The checker enforced that section only for the old kinds (`HEAD/crates/model/src/manifest.rs`:123-136). HEAD's kinds `task` and `opportunity` pass with a single sentence ("Use an index.") (`HEAD/crates/check/src/check/registers/tests/entries.rs`:471-478). HEAD's handbook only says "Explain what resolved it" once an issue has been resolved (`HEAD/.../bundle/record.md`:155-158).
- **Why it mattered:** one recorded slip was an issue kept open on a closing condition that was just the branch's own review (`0f0fe26db/crates/methodology/docs/open-issues/reversal-repairs-miss-texts-in-several-sessions.md`:51-52).
- **Inference:** knowing in advance what would close an issue is what let it be deleted with confidence (SKILL.md:100-101). That has become optional.

**2. Code comments that point back at an issue (dropped from guidance, still used in code)**
- **Former rule:** a guard, workaround, stub or test that exists because of an issue names it in a comment, so closing the issue turns the comment into a broken reference the checker reports (SKILL.md:111-114, 246-249).
- **Observed:** HEAD's handbook only says to "search by concept" (record.md:93-94). The code still follows the old rule, for example `HEAD/crates/check/src/commands/history.rs`:454, `HEAD/crates/model/src/lib.rs`:144 and `HEAD/crates/model/src/manifest.rs`:262.
- **Inference:** this is a mechanical to-do list at closure time, and right now it survives only out of habit.

**3. "Re-entry point" lines are orphaned (the retirement was right, the leftovers mislead)**
- **Observed:** the owner reported that waiting triggers "bring unrelated work into scope at bad moments", with several cases (`0f0fe26db/.../a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment.md`:11-14, 50-118). HEAD dropped the issue kinds that carried a trigger or re-entry point (`deferred`, `design`) (manifest.rs:119-130). HEAD issues still have "Re-entry point:" lines, and one admits that "a re-entry point met at each intake orders nothing by itself" (`HEAD/crates/check/docs/open-issues/pointers-written-bare-to-clear-a-finding-reach-no-check.md`:90-91). Nothing in the HEAD handbook defines these lines or reads them.
- **Inference:** these lines are now ceremony that looks binding. HEAD's replacement is "Say what … affects timing" (record.md:150-151). I found no recorded decision that closes the owner's issue.

**4. Tripwire register: obsolete, with evidence**
- **Observed:** the tripwire register was dropped on purpose. "About 45 of 64 tripwires watched failures caught anyway", and the owner dropped 23 of 66 ruled causes (`HEAD/crates/methodology/docs/grounding/workflow-experience.md`:118-119). It was replaced by a warning kept next to the assumption it protects (`HEAD/crates/methodology/docs/design/project-knowledge.md` `##tripwire-admission-test`, lines 129-136).
- **Former capability:** reversing a decision made its tripwires fail the reference check automatically, and `tripwires --guarding` listed them (SKILL.md:199-201).
- **Inference:** because the warning now sits in the entry that gets reversed, little is lost. Treat this one as retired, not lost.

**5. Reversals: HEAD fixes the links but no longer re-checks what depended on them (weakened)**
- **Former rules:**
  - When a plan is retired, open a `question` on every plan that cited it: "does the citing plan still hold?" (SKILL.md:135-139).
  - When a sentence about the past ends up pointing at a renamed or deleted entry, rewrite it to state the present. Never point it at the new name, because that makes it false, and never turn it into plain text, because then the checker can't see it (SKILL.md:253-258).
- **Observed in HEAD:** plan retirement only asks to "repair incoming references" (`HEAD/.../bundle/plan.md`:99-103). HEAD also says "Redirect links by purpose" and warns generally that "a resolving link can still support a mistaken inference" (record.md:114-119).
- **Field evidence:** 10 caught slips where the search for the old decision's slug and recalled wording missed texts restating it in other words (reversal-repairs issue:35-53, 59-61).
- **Inference:** in HEAD, redirecting a link to a new target is encouraged, and nothing warns that doing so can make a historical sentence false. The duty to ask whether dependent plans still hold is gone. Restating a reversed decision in different words remains the gap that this field evidence actually shows.

**Ceremony versus consequence:** items 1, 2 and 5 had concrete consequences: the checker produced the to-do list or the slips were measured. Item 3 is now ceremony. I didn't check the owner's dropped causes in `rejected.md` one by one.
