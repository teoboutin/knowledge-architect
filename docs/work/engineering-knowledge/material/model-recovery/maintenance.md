# Maintenance across change: how earlier designs carried a change to everything affected, and what survives

Input revision: 9fc1055f8 ("Recover what readers could find through older record conventions").
Eras compared: early thaum-imported history (Aug 2026), v0.12.0 (496e6a506), executable guidance at
0f0fe26db, the foundations refactor (a93779630 … 3cf8078f3), and the current branch (e4fadd213 … 9fc1055f8).

Classification used throughout:
- **Incident**: an event recorded in a commit, retrospective analysis or issue with named instances.
- **Mechanism**: a proposed or suspected explanation stated by the record.
- **Inference**: my own reading, not stated by the sources.
- **Owner report**: an account attributed to the owner.

## 1. Summary of main findings

1. **"Identifier survives, meaning changes" was a known, incident-backed problem with a specific remedy at v0.12.0, which the current handbook weakens.** The 0.6.0 release retrospective (analysed in 6b4743a2a, 2026-10-12) recorded an edit of `design@knowledge-architect@versioning-policy` that kept its slug and left two citing texts false. The remedy was a step that applied **whatever the edit**: run `show` on every edited head and reread each citing text, "since an edit that keeps the slug dangles no reference". The current record method makes this conditional on noticing "a change of meaning". The incident is not in the maintained record.
2. **Reversal used to force a revisit mechanically. It no longer does.** At v0.12.0 a changed decision got a new slug (title-misleads-bar), and the reversed head moved to `rejected` under its own slug, which changed its reference kind. Both made every citation dangle, so `check` listed every affected site. The foundations discussion (Q486–490, 1f6f6a209) deliberately reversed this: keep the slug through a reversal. That plan acknowledged that "a checker can resolve every link even when a caller's inference is now false". The reasoning lives only in the deleted working design and knowledge-recording plan (parent of 3cf8078f3). Nothing in the methodology design register records it.
3. **Real incidents of reversal repairs missing restatements were closed without preservation.** `reversal-repairs-miss-texts-in-several-sessions` recorded 10 instances (2026-12-04..07). It was closed in 1c50685b4 as "specific to retired obligations", though the problem is not tied to any retired mechanism. The suspected mechanism: grep on the slug and recalled wording misses restatements in other words. The search techniques it relied on are absent from the current handbook: grep by statement, `git log -G`, recording search terms in the commit, and `rg --hidden` (a pruning lesson).
4. **The "fidelity of relocation" review question was dropped at the handbook transition despite incidents.** The question was "where content moved, was anything lost? A reason dropped, a number changed, an argument compressed to an assertion". It existed in v0.12.0 and 0f0fe26db and is absent from the current review roles. Incidents: fe3a3f3bf (pruning moves lost reasons, caught by that axis); the primer loss already known to the plan. Also `code-change-reads-its-record` and the real-use reason for the `check --fix` primer note: both were in the same "distribute" inventory line as `checker-model-in-primer`.
5. **The tripwire evidence kept today is only the cost side.** `workflow-experience.md` and `model-recovery.md` keep "about 45 of 64 watched failures caught anyway". That census predates the October standard. The benefit side was lost:
   - 8 of 49 firings needed the tripwire.
   - 5 of 6 useful thaum firings were found by the standing-state reviewer reading the list.

   Both are in the spec deleted at 79c923922. Several firings after the standard landed were recorded: ae41d55ac (11-01), c06a8adc6 (11-11), ef3fede7b and 471d7f334 (12-07). The owner's report in 89f876617 says they had seen no tripwire fire since the refinement. The firings above contradict that recollection, or at least qualify it.
6. **Warnings named reconsideration occasions in the past, and now nothing reads them.** Integrated warnings keep occasion text, for example "The review of the migration that follows a grammar change looks for such spans", but no method delivers that duty. About 25 current issues carry "When to revisit"/"Re-entry" sections that no step reads. Two incidents had already shown occasions being missed. The issue recording them was closed in 1c50685b4.
7. **Issue and plan closure removed a large body of real-use evidence with no pointer from HEAD.**
   - 1c50685b4 deleted 76 issues, including instance lists (bundling 18, reversal misses 10, re-entry 2, the restatement drift in an adopter (ventus)) and the pruning lessons.
   - 3cf8078f3 deleted 19,730 lines of foundations plans and the working design. Nothing at HEAD cites that commit or its parent.
8. **Dependency declarations collapsed during conversion.** **Relies on** lists went from 638 (v0.12.0) to 358 (0f0fe26db) to 295 (HEAD). In the methodology design they went from 282 to 2. Principles went from 31 to 0. Running `show` at HEAD confirms that the uncited dependence recorded in `docs/open-issues/heads-stand-on-heads-they-do-not-cite.md` still holds.
9. **Smaller current discrepancies of the kind under study:**
   - The worktree-pool README and the doc comment of `made_then_failed` still describe unconditional removal after 1e0271968 made removal conditional.
   - The walked-count warning was restated in two components by one commit (47230a406), with different response instructions.
   - 22 of 44 current methodology subjects keep a v0.12.0 slug under a materially different title. Example: `record-searched-before-the-work` is now titled "Revisit the question as the work changes".
10. **Retained capabilities worth noting:**
    - References to retired registers are recognised explicitly. This risk was identified in baf17fbab and implemented in `crates/model/src/entity.rs` `candidate`.
    - Deleting an identity still dangles every citation (the issue-closure route).
    - `show` still lists incoming references.
    - The deferred redaction issue was migrated carefully into the design with its reconsideration condition.

## 2. How one change was meant to reach everything affected (reconstruction by era)

### 2.1 Early history (thaum import, Aug 2026): the problem checked references were built for
- 3a92ec9cb (2026-08-13) "Repairs 6 and 7: … the documentation sweep". Incidents found by a review sweep:
  - Dead references to deleted items (`Source::Random` in nine places, including two decision heads).
  - A doc comment citing an accessor that had been replaced.
  - `Perspective::questions` "describing the shape it exists to prevent, in present tense".
  - Duplicated, contradictory doc paragraphs.
  - 43 relative doc paths that did not resolve, which the checker missed.
  - Stale counts.
- a0fe46d7e (2026-08-14) "2b: the audit of what was reported and never recorded" found four findings relayed in a session but recorded nowhere, and five stale statements. It describes both as "a claim that reaches a person and not the tree". It also found:
  - A half-done `Roster`→`Setup` rename.
  - A positional pointer "§9" that had gone stale.
  - A tripwires file with no head.
- Implication: renames, deletions and positional pointers were the original stale-knowledge classes. Checked identities and dangling detection solved them well. Changes of meaning under a kept name were never solved mechanically.

### 2.2 v0.12.0: a layered propagation regime
1. **A reference is a claim of revisit.** `crates/agent-skills/docs/design/documents-point.md`, `##a-reference-claims-a-revisit`: "a reference is therefore a claim of dependence: this text is to be revisited when that entry is reversed, closed, fired, abandoned or renamed". The table there names who cites what, including:
   - Workaround → issue.
   - Tripwire → decision.
   - Restatement → home.
   - "An entry never lists what references it" (`show` computes incoming references).
2. **Renaming on a changed meaning.** `design-skill-and-heads.md` `##title-misleads-bar`: "a slug or a title that misleads is renamed, whatever references the rename rewrites". The reversal-check fragment (`crates/agent-skills/fragments/reversal-check.md`) says: "give the new statement its own slug when it is a new statement. Keep the old slug only where it still names the same decision … A rename is cheap, and the checker lists every reference it leaves dangling".
3. **Reversal changes the reference kind.** The PRIMER table (`content/PRIMER.md`, around line 521) says "a reversal moves the reversed decision into [rejected]". `documents-point.md` `##a-past-sentence-is-rewritten` speaks of "a head reversed into a `rejected` home under its own slug, cited by that kind". Inference: every `design@…` citation then dangled.
4. **The reversal check procedure** (fragment above):
   - "Search for the statement you are about to replace, not for a slug."
   - Grep design, rejected, scoped CLAUDE.md files and code comments.
   - Run `git log -G'<term>'`.
   - "Say in the commit message what you searched and what it returned".
   - Repair skills, agents, CLAUDE.md files, READMEs and generated headers. "Grep the behaviour's wording as well as the slug".
   - Re-argue each head whose **Relies on** names the incumbent.
   - Delete guarding tripwires.
   - Close the issue that asked the question.
5. **Edit without rename.** decision-recording SKILL.md, v0.12.0 lines 213–218: "for each head the change edits, whatever the edit, run `show` on it and read every text that cites it … an edit that keeps the slug dangles no reference, so no check reports a citing text it made false". The same section adds: "rewriting argued text is where fidelity gets lost".
6. **Plans list affected sites.** CHANGELOG 0.2.0/0.5.0 entries require that "a plan document names every text that references a decision its work reverses or rewrites, restatements in a `CLAUDE.md` or a skill included, with the step or the harvest that judges or updates each". Worked example: the tripwire-standard spec at 79c923922^ (`docs/plans/specs/tripwire-standard.md`, around lines 182–200), "as `cargo klarch show` lists them at commit 6da4781".
7. **Standing occasions.**
   - The standing-state reviewer read every tripwire and deferred trigger before every merge (`reviews.md` `##standing-state-review-before-every-merge`).
   - The design-record audit's application judge read every tripwire and issue citing a changed head (`audit-record-axes.md` `##application-judge-reads-tripwires`).
   - The record-search graph attached citing issues and tripwires to a cluster (`crates/query/src/graph.rs` header).
8. **Adopters.** `audit-method.md` `##audit-triggers`: a rule change names an audit section in its Migration entry; moving the pin opens an issue per such entry. The rejected rival `head-repaired-only-when-touched` notes: "a repair on touch never reaches a head no change touches".
9. **Delivery.** Shared fragments, filled at build, gave single-source instructions. `##restatement-size-test` limited hand restatement to one sentence with a pointer.

### 2.3 0f0fe26db (executable guidance)
`crates/methodology/src/guidance/recording.txt` line 4 compresses the reversal check: "search for the incumbent and contrary decisions by wording in design, rejected, local text, code comments and `git log -G`. Record terms and results even if empty in the commit … changing the slug for a changed decision … remove guarding tripwires and close questions answered. Search descriptions as well as references." Line 23: "Cite checked references wherever a change requires revisiting the text." `review.txt` line 13 keeps "relocation for moved or forked content". So the procedure survived compression to this point.

### 2.4 Foundations refactor and current handbook
- Slug policy reversed. 1f6f6a209 (working design Q486–490), later in the knowledge-recording plan: "Keep the slug while it identifies the subject accurately, even through a reversal … Keeping a slug lets readers follow the same links throughout the investigation. A checker can resolve every link even when a caller's inference is now false." Current `.knowledge-architect/handbook/methods/record.md` lines 111–118: "Keep a slug through a reversal while it still identifies the subject … On a change of meaning check the conclusions readers still draw, even when identifiers survive … A resolving link can still support a mistaken inference."
- The rejected and tripwire registers were retired: 47230a406 for technical components, 1c50685b4 for methodology. Alternatives and warnings moved beside choices.
- Current methodology design: `crates/methodology/docs/design/investigation-and-review.md` line 44 ("Inspect incoming references to the entry before changing its meaning or closing it") and lines 60–66 ("Changing a premise can invalidate its uses while every reference still resolves … a check cannot reveal a connection that nobody wrote down"). The knowledge role (`handbook/roles/knowledge.md`) asks for "callers still drawing conclusions that a change invalidated".
- Net: the duty is retained as judgement. Mechanical forcing (rename and kind change), the "whatever the edit" trigger, plan impact tables, standing occasions and the named search techniques are gone. No maintained subject explains why forcing was dropped.

## 3. Detailed findings

### F1. Edit that keeps its slug: the incident and the step that answered it (incident)
- 6b4743a2a (2026-10-12) "The analyses of the 0.6.0 release retrospective, with the owner's ruling". It added `docs/retrospective-reports/2026-10-12-knowledge-architect-release-0-6-0-klarch-workflow.md` (deleted later; read via `git show 6b4743a2a:<path>`). The session edited `design@knowledge-architect@versioning-policy` on the owner's word and ran no `show`. It left two texts false: the head's own closing paragraph and a sentence of `design@core@ne-minimal`. Three reviewers found them before merge.
- That analysis cites `issue@agent-skills@a-repair-that-edits-a-head-reads-no-entry-citing-it`: two issue entries were left false by audit edits. This was the third instance.
- Its diagnosis: "no step delivers the revisit except at a reversal or a rename, where the checker reports a dangling reference".
- Rival rejected there: "a checker command listing what cites an entry … would ease the step, and would not deliver it: a session still has to know to run it."
- Today: record.md triggers the check "on a change of meaning", which depends on the editor recognising the change. The incident is absent from `crates/methodology/docs/` (the term "slug" does not occur in `crates/methodology/docs/design/`).
- Implication: when deciding how to preserve relationships under a syntax change, and the reading-on-change duty, consider restoring the unconditional trigger ("before finishing an edit of a design subject, read its incoming references"). Keep the rival's argument: a lookup command alone does not deliver the act.

### F2. Slug stability: a deliberate reversal whose reasons live only in deleted plans (supersession)
- Old reasons for renaming: the slug "is often the only part of the head a reader sees, in a citing document or in code" (title-misleads-bar), and renaming forces dangling (reversal check).
- New reasons (1f6f6a209, Q486–490): links stay followable during investigation, and a subject name such as `feature-creation-recovery` can outlive changes of circumstance. The owner exchanges for Q486–490 are not committed. The text is in `docs/working-design.md` at 3cf8078f3^ and `docs/plans/project-foundations/knowledge-recording/README.md` (lines 185–220 at 34f0dd3dc^).
- Evidence that identifiers now survive large meaning changes. 22 of the 44 current subjects in `crates/methodology/docs/design/` keep v0.12.0 slugs under new titles:
  - `record-searched-before-the-work`: "The record search runs where design is discussed, before the work" became "Revisit the question as the work changes".
  - `tripwire-admission-test` became "Preserve signs of silent failure".
  - `no-security-axis` became "Choose checks for the failures that matter".
  - `module-split-guidelines` became "Identify preparation before the change".
  - `rejected-citation-direction` became "Explain a consequential alternative with the choice".
  - `review-repair-appended-or-folded` became "Reassess the repair".

  Most in-repo citers I sampled still draw valid conclusions. Examples:
  - `crates/transcript/src/redact.rs:386` and `crates/transcript/Cargo.toml` cite `no-security-axis` for "forbid unsafe". The subject still says "Here we forbid unsafe code".
  - Code comments citing `module-split-guidelines` for reading a file whole still find "Failure to read the whole file … is another signal".

  The risk lies mainly in external and historical pointers (commit messages, adopters, quoted "decision 'x'" text in 152 plain-text references in current issues) and in slugs that now misstate the subject.
- Inference: under the current rule ("Reconsider it if … it now implies a false answer"), `record-searched-before-the-work` is a candidate for reconsideration.
- Implication: record the slug policy and its rival (forced rename) as a maintained subject. Otherwise a future maintainer cannot weigh the trade-off.

### F3. Reversal repairs miss restatements in other words (incident, mechanism)
- `crates/methodology/docs/open-issues/reversal-repairs-miss-texts-in-several-sessions.md` (read at 0f0fe26db or 1c50685b4^). It lists 10 caught-before-merge slips from the intake of 79 retrospective files (471d7f334, 2026-12-07), for example:
  - "an installed paragraph still applied the replaced test"
  - "a touched head still cited the removed criterion"
  - "two restatements of the audit trigger were left without the exception"
  - "a grounding note quoting the old rule was missed"
  - "a narrowed head kept its old slug; the re-review caught it"
  - "the removal of a check also removed a general rule held in the same passage"
- Stated mechanism: "the grep runs on the slug and on the wording the writer recalls, and a restatement in other words escapes it, so the reviewers find what the grep did not; this is an assumption read from the instances".
- Closed in 1c50685b4 ("Close issues specific to retired obligations"). The problem outlives the installed skills. It is not in `workflow-experience.md`.
- Related pruning lesson, from the closed issue `an-audit-prunes-by-the-entry-tests-before-it-reads-wording.md` at 1c50685b4^: "`rg` skips `.claude/` unless given `--hidden`, so a judge that searched for a statement's other sites with it missed the installed copies".
- Implication: the current methods ask a reader to check conclusions but teach no technique for finding paraphrased uses. Preserve the incident list in `workflow-experience.md`, and name the techniques in record or investigate: statement search, history `-G`, hidden or generated directories, recording what was searched.

### F4. Relocation fidelity: an incident-backed review question dropped (capability dropped)
- v0.12.0 `content/skills/review/SKILL.md` line 40: "fidelity of relocation | where content moved, was anything lost? A reason dropped, a number changed, an argument compressed to an assertion". At 0f0fe26db `guidance/review.txt` line 13 still has "relocation for moved or forked content". The current `handbook/roles/*.md` and `methods/review.md` have no move or relocation question; grep finds none.
- Incidents:
  - fe3a3f3bf (2026-12-13), under "Content lost in the pruning's moves (fidelity)": the reason `check` re-exports `slashed`, two accepted losses, and items in a `%%` list. Two smaller compressions went to `reasons-the-pruning-moved-into-code-are-not-judged-by-the-record-gate`, since closed.
  - 418abc00c and 642afe21c (pruning) moved removed heads' reasons into `%%` lines and code. "The tests decided placement, not need."
  - Baseline inventory at 25ec38900^ (`crates/methodology/tests/baseline/setup.txt` line 57) distributes six subjects in one sentence: "Distribute primer-limit, checker-model-in-primer, rarer-checker-rules-by-findings, verification-in-primer, code-change-reads-its-record and goals-bind across short discovery, orientation, diagnostics, grounding and development. No wholesale import." `tests/port.rs` asserted only that each id appeared as a word.
  - Two of those six were later found lost: checker-model reasoning (already in the plan) and `code-change-reads-its-record`, restored in cdd06bb35.
  - A third looks lost (inference). `rarer-checker-rules-by-findings` (v0.12.0 `project-configuration.md` line 214) recorded that "sessions of an adopting project routed around [`check --fix`'s refusal] in real use, and the owner asked for a short explanation in the primer". `crates/check/docs/design/generated-files-and-fixes.md` `##fix-refusal-mixed-state` keeps the refusal design but not this real-use evidence. No handbook text explains the refusal.
- Implication: during the migration of `register@methodology@design` and any heading or syntax change, reinstate a relocation-fidelity question for the reviewer. Audit the remaining ids in that inventory line.

### F5. Tripwires: what the retirement kept, dropped and possibly misread (evidence, counterevidence)
- Retirement plan: 89f876617 (working design Q505–509). It retires the register, horizons and the merge sweep, keeps the premortem, and puts warnings beside choices. Owner report: "The owner has seen no tripwire fire since that refinement."
- Counterevidence, recorded firings after the standard (79c923922, 2026-10-25):
  - ae41d55ac (2026-11-01): `goal-missed-though-graded` fired and opened an issue reopening search design. The tripwire was written before the standard, 48a5995b1.
  - c06a8adc6 (2026-11-11): `record-search-misses` fired. It was written 5d8199f45 on 2026-10-25.
  - ef3fede7b (2026-12-07): `premise-test-read-two-ways` fired and opened `two-heads-written-under-one-decision-per-head-were-split-as-two` "to reopen its decision".
  - 471d7f334 (2026-12-07): `caught-slip-reported-as-finding` fired. This came after the slip rule (fd7908778, 11-22).
- The benefit side was lost when the spec was deleted (`docs/plans/specs/tripwire-standard.md` at 79c923922^, lines 544–560, arg-20/21):
  - 49 firings: 8 needed the tripwire.
  - "in every useful firing the tests and gates passed and every review counted the fact as success or a repaired slip; the tripwire changed what the fact meant … 5 of 6 found by the standing-state reviewer reading the list".
  - Example: `member-beyond-the-argument`, where "each instance [was] repaired as a lapse, the third showing the premise false".
- The cost-side figure kept today (`crates/methodology/docs/grounding/workflow-experience.md` lines 118–119; `model-recovery.md` lines 100–105: "That evidence gives little reason to restore a universal sweep") is the pre-standard census of 64 standing tripwires. The standard was created to address exactly that census. Inference: it does not measure the value of reading a post-standard set.
- Retained: `crates/methodology/docs/design/project-knowledge.md` lines 129–136 (six lines). The v0.12.0 `premortem-and-tripwires.md` design was about 3,700 words.
- Dropped watch: `a-measure-protected-instruction-is-removed-as-unneeded` (methodology tripwires at 1c50685b4^). It watched for "a session that lacked an instruction which an earlier audit or review had removed on the need test". That is the failure class of the primer loss this plan studies.
- Also: `gate-kept-out-a-needed-statement` would fire when "a commit … writes again into the project's files a statement … that the gate kept out … and names the earlier judgement wrong". Inference: the restorations on this branch (cdd06bb35) are events of that class.
- Implication: correct the evidence basis in `model-recovery.md`. Add the benefit-side counts and the post-standard firings to `workflow-experience.md`. Decide on a reading occasion for warnings with the recurring-repair-to-premise conversion in view. Bring the recollection discrepancy to the owner.

### F6. Occasions for reconsideration with no reader (incidents, current gap)
- `an-issue-s-re-entry-point-is-read-by-no-review.md` (at 1c50685b4^) recorded two real cases:
  - A thaum slice on 0.6.0: an issue with re-entry "the next change to" two files; the branch changed both. Only the transcript reviewer caught it.
  - This repository, 2026-10-31: re-entry "the next change to the labels"; the branch was that change and wrote the occasion back. The standing-state reviewer caught it only because the entry was rewritten.
- `a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see.md`: re-entry points named reviewers who did not do the check ("Neither reviewer does the check").
- 0d8b79044 (Q510–514) retired the `deferred` kind because the owner reported such issues were hard to schedule. It asked to "Revisit `issue@methodology@an-issue-s-re-entry-point-is-read-by-no-review` when reconciling review". 1c50685b4 closed that issue without a recorded answer.
- At HEAD:
  - 25 issues carry `## Re-entry point`/`## Re-entry`/`## When to revisit`.
  - The 15 former deferred issues became opportunity or observation entries with "When to revisit".
  - No handbook method reads them at a change.
  - Integrated warnings name occasions: `crates/model/docs/design/reference-lints.md` lines 24–35 ("The gap is watched for good … The review of the migration that follows a grammar change looks for such spans"), with no delivery to that review.
- Good migration example: `redact-on-list-and-search` (deferred) became a sentence in `crates/transcript/docs/design.md` (04ff0c3a9). Its old trigger, a change to procedure that commits list or search output, may be made by someone who never reads transcript design (inference).
- Implication: decide whether occasions belong in a form a tool or review can surface, for example incoming references from the governing subject, or the subject a change touches. Otherwise accept the loss explicitly.

### F7. Closure deleted large evidence bodies without routes from HEAD
- 1c50685b4 deleted 76 open issues, the methodology `rejected.md` (916 lines) and `tripwires.md` (403 lines), and rewrote methodology design (35 subjects removed, 2 added). It added 163 lines to `workflow-experience.md`. Closed issues with real-use instance lists, by count of instance markers:
  - `caught-slips-are-tallied-by-instruction` (64 lines)
  - `heads-bundling-decisions-recur-as-caught-slips` (18)
  - `reversal-repairs-miss-texts` (10)
  - `a-review-run-by-a-workflow-keeps-no-report-in-the-transcript` (10)
  - `turns-omit-the-decided-section` (5)
  - `the-restatement-rule-names-no-reader-scope` (the adopter ventus case: a generated user document copying decisions)
- 3cf8078f3 deleted 19,730 lines: foundations plans, the 10,593-line transcript and `docs/working-design.md`. The message says "The parent retains…". No file at HEAD cites 3cf8078f3 or these plans (grep for the hash, subject, `register-transition`, `knowledge-recording` and `working-design` returns nothing).
- 79c923922 (2026-10-25) deleted the tripwire-standard spec. The v0.12.0 design itself admits "the judgements per firing were not kept".
- 5f883f650 retired Work. Its reason ("A membership check of a worksheet says nothing about the soundness of the answer") exists only in the commit message. Its retrieval measurements were moved "to the knowledge-recording plan", which was then deleted in 3cf8078f3.
- Implication: the plan method's "Before retiring a plan, ask what would become hard to recover tomorrow" is the right question. A closing commit should leave a findable route from maintained homes to retained parents. The `workflow-experience.md` convention of citing "the commit 'Migrate open issues…'" is a model to extend to 3cf8078f3^.

### F8. Dependency declarations lost in conversions (measurement)
- Counts of `**Relies on:**`, excluding tests: v0.12.0 638; 0f0fe26db 358; HEAD 295. Methodology/agent-skills design went 282 → 2 → 1. Principles went from 31 at 0f0fe26db to 0 at HEAD (single-file rewrite in b587c252d).
- Pruning had needed a backfill of 262 items into 206 entries (closed issue above: "Partial Relies on lists hid sites from test 2").
- Exercise at HEAD: `cargo klarch show design@model@git-supplies-the-walk` lists 26 incoming sites. It does not list the restatement in `crates/git/docs/design.md` lines 51–60 (`##per-user-ignore-file-pinned`), confirming the uncited reliance in `docs/open-issues/heads-stand-on-heads-they-do-not-cite.md`.
- Implication: on relationship decisions, the methodology's own internal dependencies are now almost undeclared. Prose citations remain.

### F9. Restatement drift (incidents and current cases)
- Retained: "At eee5176f about ten texts restated parts of the decision-recording skill with nine inconsistencies" (`workflow-experience.md`). Also `instruction-delivery.md` around line 178: "Restating part of a standard across several methods made them diverge".
- Lost: the adopter user-document case (`the-restatement-rule-names-no-reader-scope`, closed in 1c50685b4). It listed three shapes: a citation beside each copy, a generator copying at build, and no rule. This overlaps `issue@check@citation-regime-over-any-pinned-text`.
- Current case: 47230a406 wrote the walk warning twice.
  - `crates/model/docs/design/git-and-the-walk.md` lines 43–50: "If counts differ, compare Git versions and the two file lists … Check each clone's exclude file".
  - `crates/git/docs/design.md` lines 55–60: "a defect to open naming both counts and both git versions, until the check of …".

  Neither cites the other's account as the maintained claim. The responses already differ.

### F10. Adopters: from owed audits to impact guidance (supersession with reasons only in deleted plans)
- v0.12.0 `##audit-triggers` and 0f0fe26db `##audit-triggers`: "A change of rules can leave untouched decisions wrong indefinitely". The rejected rival `head-repaired-only-when-touched` adds: "a repair on touch never reaches a head no change touches" (the first audit sent 72 items to the owner).
- Replaced by "impact guidance" (202b1332b, 3923b048e; Q559–568) and removed from design in 1c50685b4. The current `handbook/references/setup.md` "Upgrade deliberately" says "Read intervening migration notes". The reasoning remains only in the deleted working design.

### F11. Worktree slot: a reversal not reaching every restatement (observation, minor)
- 1a88eac7c (2026-12-14) made a take remove a worktree git made before failing. 1e0271968 (2026-12-17) made removal conditional, through `rollback_worktree` in `crates/worktree-pool/src/unrecorded.rs` lines 57–66: hidden index and HEAD checks, then a non-forced `git worktree remove`.
- `crates/worktree-pool/docs/design.md` lines 312–316 were updated: "otherwise it keeps the worktree and reports it".
- Still unconditional in wording:
  - `crates/worktree-pool/README.md` line 75: "removes that worktree, or names why git refused its removal". The tool now refuses too.
  - Doc comment of `made_then_failed` in `crates/worktree-pool/src/take.rs` around lines 590–596: "so it is removed, as `feature` removes its own".
- This is a live small example for the plan's closure comparison.

### F12. The goal statement behind relocation cost: lost grounds after supersession (open issue at HEAD)
`crates/check/docs/open-issues/the-cost-of-a-relocation-is-bounded-by-no-argued-head.md`: heads such as `design@check@deepest-anchor-wins` and `design@model@register-home-reference` took a bound ("a relocation costs mechanical edits alone") from a goal text that was later removed. Mechanism: "the bound was held as a statement no argument had to defend". This bears on moving to design directories and group identities.

### F13. Retained or well-handled capabilities
- Retired register spellings are diagnosed ("this register has retired", `crates/model/src/entity.rs` around lines 1040–1046). The risk came from baf17fbab: "Today an unknown kind yields no candidate, so removing a register would silently drop the reference from every check". The register-transition plan at 3cf8078f3^ had planned it in step 5.
- Dangling detection on deletion (`design@model@an-unresolved-reference-is-never-dropped`). References are live in comments (`design@model@a-reference-is-live-in-every-prose`). The workaround-cites-issue route is retained in `investigation-and-review.md` lines 52–58.
- Positional reference repair in the directory move: 5b3a0ef6d ("replacing a reference to measurements above with their source").
- The claim-of-revisit idea is already recovered in `docs/open-issues/which-relations-should-guide-knowledge-selection.md` ("What ordinary citations used to promise").

### F14. A tension: "as if always so" versus preserving circumstances
v0.12.0 head-shape required a head to be "written as if the design had always been so". `a-past-sentence-is-rewritten` required present-tense rewriting. The closed `heads-bundling-decisions-recur…` issue records 18 slips against this. Current methodology subjects deliberately narrate history ("The owner once approved…", "Earlier review axes grew one failure at a time"). Inference: this reversal is intentional, but its old risk is that a reader mistakes past state for the current rule. No maintained subject weighs it.

## 4. Retained versus dropped capabilities

| Capability (v0.12.0 / 0f0fe26db) | HEAD | Evidence |
| --- | --- | --- |
| Rename on a changed decision forces every citer to dangle | Dropped by choice (slug kept through reversal) | title-misleads-bar; reversal-check fragment; record.md:111; 1f6f6a209 |
| Reversed head moves to `rejected`, changing its kind | Dropped (register retired) | PRIMER.md table; 47230a406, 1c50685b4 |
| "Whatever the edit" read incoming citers | Weakened to "on a change of meaning" | SKILL.md v0.12.0 213–218; 6b4743a2a |
| Reversal search by statement, `git log -G`, record terms in the commit | Present at 0f0fe26db, absent from handbook | recording.txt:4 |
| Plan lists every citing text of decisions it reverses | Dropped | CHANGELOG 0.2.0; tripwire-standard spec table |
| Fidelity-of-relocation review axis | Dropped at handbook | review SKILL.md:40; review.txt:13 |
| Standing reading of warnings and occasions at merge | Dropped deliberately; benefit evidence not kept | 89f876617; 79c923922^ arg-20/21 |
| Search clusters attach citing issues and warnings | Dropped (plan already notes) | graph.rs header v0.12.0 |
| Pin-move audit for rule changes | Replaced by impact guidance | audit-triggers; 202b1332b |
| Dangling detection on delete or rename; reverse lookup with `show` | Retained | entities-and-headings.md:237; show exercise |
| Retired-kind diagnosis | Added | entity.rs; baf17fbab |
| Shared single-source instruction text | Retained (`{{fragment:}}`) | crates/methodology/src/handbook/tests.rs |
| Relies-on dependency declarations | Optional; mostly gone in methodology | counts in F8 |

## 5. Implications for the open decisions in docs/plans/engineering-knowledge

- **Preserving relationships when changing syntax** (README "Next…"): keep the incoming-reference observation for both spans and links, as recording.md already says. Also restore an unconditional moment to read incoming references (F1). A link that still resolves is exactly the failure F1 recorded.
- **Heading requirement and outline:** group headings are lookup text, and identity is decoupled from title. F2 shows that titles drift far from slugs under this policy. An outline helps readers only if a mismatch between title and slug is treated as a review question.
- **Record method (shared maintenance reference):** add the concrete search techniques (F3), the relocation-fidelity question (F4) and the treatment of occasion text (F6). Make the slug-policy trade-off a maintained subject (F2).
- **Evidence register:** extend `workflow-experience.md` with:
  - The F1 incident.
  - The F3 instances.
  - The tripwire benefit side and the post-standard firings (F5).
  - The pruning lessons and the 0.6.0 analysis.
  - A route to 3cf8078f3^ (F7).
- **Owner discussion:** the discrepancy between the recorded firings and the owner's report (F5). Whether occasion text should have any reader (F6). Whether restatements across components (F9) need a designated maintained claim.

## 6. Counterevidence and qualifications
- Many v0.12.0 mechanisms had high costs, which the record documents. Examples: the 8 MB search output, 72-item audits, 7 stale watches found by one merge review (`stale-watches-and-triggers-a-merge-review-found-await-judgement`, 2026-12-17), deferred issues hard to schedule (owner report). Restoring them wholesale would reintroduce these.
- The reversal-miss and bundling slips were all caught before merge. They show the cost of reliance on review, not escaped defects.
- Several identifier-surviving slugs still support their citers' inferences (F2). The harm is in principle and lies with external pointers more than with demonstrated in-repo errors.
- The slug-stability reversal was argued, not accidental. Its argument (followable links) is sound. The gap is only that the trade-off is not in the maintained record.
- The integrated warnings for model and git (47230a406) preserve the substance well. The loss there is the occasion, not the content.

## 7. Uncertainties and coverage gaps
- The owner exchanges for Q486–490, Q505–509 and Q510–514 are not in the repository. Only the working-design summaries were read.
- I did not read the adopter repositories (thaum, rootpoint, ventus), the native transcripts, or most deleted retrospective reports beyond 6b4743a2a.
- I sampled about 10 of the 76 issues closed in 1c50685b4, about 10 of the 22 identifier-surviving subjects for citer validity, and about 6 of the 35 removed methodology subjects.
- Post-standard firings were found by grepping commit messages. The list is likely incomplete, and their usefulness was not judged.
- Two items are inferences. F11's README wording may be judged acceptable, since git refuses some cases itself. F4's `rarer-checker-rules-by-findings` loss assumes that no checker finding text now carries the explanation; I did not check the finding text.
- The earlier session used another checkout (worktrees/3) at the same revision 9fc1055f8. No commands are running.

## 8. Reproduction
- `git show v0.12.0:crates/agent-skills/fragments/reversal-check.md`
- `git show v0.12.0:crates/agent-skills/content/skills/decision-recording/SKILL.md | sed -n 205,222p`
- `git show 6b4743a2a:docs/retrospective-reports/2026-10-12-knowledge-architect-release-0-6-0-klarch-workflow.md | sed -n 20,50p`
- `git show 1c50685b4^:crates/methodology/docs/open-issues/reversal-repairs-miss-texts-in-several-sessions.md`
- `git show 1c50685b4^:crates/methodology/docs/open-issues/an-issue-s-re-entry-point-is-read-by-no-review.md`
- `git show 1c50685b4^:crates/methodology/docs/open-issues/an-audit-prunes-by-the-entry-tests-before-it-reads-wording.md`
- `git show 79c923922^:docs/plans/specs/tripwire-standard.md | sed -n 540,575p`
- `git show 25ec38900^:crates/methodology/tests/baseline/setup.txt | sed -n 55,60p`
- `git show -s fe3a3f3bf ef3fede7b 471d7f334 ae41d55ac c06a8adc6`
- `git grep -c '^\*\*Relies on:\*\*' <rev> -- '*.md' ':!*/tests/*'`
- `cargo klarch show design@model@git-supplies-the-walk`
