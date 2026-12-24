# What is still open in the engineering-knowledge plan (part A)

Read at main 5e0b63a21, 2026-12-22. Paths without a directory are under docs/plans/engineering-knowledge/.
"HB" is .knowledge-architect/handbook. "archive L…" means native message locators in the archived discussions
(retrieval commands in README.md:75-105). O = observed by me, R = reported in a document, I = my inference.

Read whole: README, first-contact, authoring, implementation, implementation-gaps, managed-review, review, smoke-test,
audit, foundations, across-methods. Also contribute, integration, setup, handbook, retrospective, release.md, guide.md, roadmap.
Read partly: implement, review, plan, several issues. Skimmed: archived discussions (keyword search plus the passages cited).
Not run: builds, tests, operations, a trial of any method.

## A. Needs a discussion with the owner

A1 Orchestration ownership.
 - Plan source: smoke-test.md:259 "Defer the wider orchestration question"; foundations.md:186; audit.md:33.
 - Issue: issue@orchestration@orchestration-ownership ("No goal has been withdrawn").
 - Owner, archive L100405: "implementing our own orchestration manager might have been quite excessive... a simple native harness
   agent instructed to read the roles is fairly reasonnable"; L100450 Q1361: "yes, though I'd park it for now, we should keep the
   focus on knowledge". The stated condition (knowledge migration) has since merged in PR 175. (I) The parking reason has lapsed.
 - Touches `former goal independent-agent-delegation` and `former goal compose-agent-and-mechanical-operations` separately.
 - Contrary weight inside the same archive: agent table at L100443 rates preparing independent working environments "Stronger".
   Owner at L101125 and L101184 gives RAM and build cost as motivation for permanent reviewer worktree slots. That is an argument for
   the pool, separable from the manager.

A2 Contribute, branch preparation and history editing.
 - README.md:311 "remain a later subject"; first-contact.md:600, 616-617, 810-826; managed-review.md:124-125; implementation.md:489.
 - Owner Q936 (line 60964 of the archived file at 9f2fed3d1): "branch and history preparation are completely undesigned yet".
 - Partly done: contribute.md now has "Prepare a history others can follow" (working vs contribution history, retrieving
   retired documents). No procedure for rebasing, folding, rewording.
 - Still missing, checked in crates/knowledge/methodology/src/handbook/bundle/integration.md: nothing asks about an earlier
   integration that fast-forwarded and failed to publish (first-contact.md:819-823).
 - Hosted adopter's stale base (first-contact.md:815-818): partly addressed by setup.md "Check what starting revision a fresh
   task will see after a merge on the host". The handbook reference's replacement section still gives no matching prompt.
 - Issues: the-workflow-has-no-skill-for-branch-work-or-releasing (knowledge-architect),
   the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow (methodology, reads largely as pre-redesign),
   which-historical-checks-justify-their-cost, when-should-a-refactor-share-one-branch.

A3 Sanitising code comments.
 - README.md:109-114, implementation.md:538-562. Owner L103269: "sanitising code comments is important... It has to be discussed."
   Q1367 owner against recipes in comments; Q1394 leaves extent and timing open.
 - Guidance for new tests is DONE (implement.md, "If nearby tests describe exact mutations").
 - O: `git grep -ciE 'mutations? checked' -- '*.rs'` gives 673 matching lines in 133 files.
 - Held by design@methodology@reasoning-behind-tests ("The appropriate scope and timing remain open") and, narrowly, by
   issue@knowledge-architect@no-command-finds-a-recorded-mutation-whose-code-left-the-source. No issue holds the cleanup itself.

A4 Setup as a method.
 - first-contact.md:780-784, README.md:26,376. Agreed: Setup is a method, host instructions are references. Marked
   tag:implementation-gap in design@methodology@guidance-selection. HB/references/setup.md is still a reference.
 - The split of content is undesigned. Owner sequence, archive L89640: after the migration "mainly setup and audit, and then the smaller ones".
   Audit is done, so Setup is next in that sequence.
 - Related: issues explain-ci-setup-and-tradeoffs (owner: "can be parked for now"), a-one-time-technical-setup-has-no-place,
   init-rust-into-an-existing-cargo-workspace.

A5 Retrospective as a method.
 - first-contact.md:775-782, README.md:153-155,399. Owner (line 65658 of that file, just before native L81997): it "could become a method about how to identify opportunities to improve
   how we work". design@methodology@guidance-selection: "Revisit the status of retrospectives when redesigning that activity".
 - HB/references/retrospective.md is a 2.5 KB reference. Material waiting: recording-foundations.md:437-441 and 647-650,
   migration-report.md:130-131 and 385-387, issue the-review-cost-counts-are-not-compared-yet. No issue holds the redesign.

A6 Smoke study, what remains.
 - The owner already discussed investigation, design participation and tests (Q1358-1369) and approved the outcomes. Review coverage
   (smoke-test.md:179-219) was written after that, during autonomous work, and was not discussed with the owner in what I found.
 - Remaining question with a reservation: should a one-word agreement warrant transcript review. Q1389 kept the rule and put the exception
   in "our later examination of the smoke test". design@methodology@check-the-account-the-owner-received keeps it open and names the evidence needed.
 - Q1361 orchestration (A1). Q1394 comments (A3).
 - Three trials in smoke-test.md:250-259 are ordinary experiments, none done.
 - (I) The study is no longer one discussion. Its live content is A1, A3 and the transcript review exception.

A7 Release methodology.
 - Prerequisites the roadmap states (docs/roadmap.md "Before the next release"): working-documents, custom-subject-registers, goal-context.
   Proposed: generic path lookup fix (issue@query@show-answers-otherwise-than-the-check-on-some-references).
   Explicitly NOT a blocker as proposed: validate-record-for-exploration.
 - Plan leads: implementation.md:515-536 (compare with last release, one major workflow entry), across-methods.md:35-40, review.md:388-394, 651-653.
 - DEFECT, O: .knowledge-architect/release.md step 9 names `standards` and `basis.additional.changelog`. `operation start --help` offers neither.
   Known since the study and reported in three saved reports. No issue holds it.
 - Owner (line 74231 of the archived file at 9f2fed3d1): "this won't be released very soon in any case".

A8 docs/work/ rename. Q1439-1440 settled name and separateness. issue@knowledge@working-documents, roadmap. Citation forms still need design.
   Mixed: directory agreed, citation forms for discussion. Due before release.

A9 Goal context and the goal register's shape.
 - foundations.md:132-140 delivery: agreed direction plus three open alternatives, issue@knowledge@goal-context, before release.
 - foundations.md:142-154 whether the register is the right shape: owner suggested "later", no issue. Would be lost at retirement.
 - foundations.md:457 "The specific cues remain open" (when to discuss a purpose): no issue. Design now carries a cue; needs use, low urgency.

A10 Local guide review.
 - first-contact.md:224-287 lists rows of owner annotations. Done: Rust additions, duplicate review directions, contribute text, where-knowledge-goes
   retirement column, Rust duplicate directions. Still present in .knowledge-architect/guide.md, O: "Language, tone and style", the self-pin
   explanation, the instruction to list retrospective reports before diagnosis, the full Git section, "Release status".
 - "The owner favours substantial removal" of Git precautions (first-contact.md:276). Only drift is held by
   issue@agent-config@the-root-git-section-restates-its-heads-in-more-than-one-sentence. The removal question has no issue.
 - Fits naturally with A2.

A11 Independent perspectives in design. audit.md:84 "Broader design delegation remains open". Related: issue@methodology@cost-of-implementation-delegation,
   how-parallel-work-is-partitioned-among-agents. Depends on A1.

A12 Guidance for projects designing their own methods. README.md:408-410; issue@methodology@help-projects-design-their-own-methods.
   Author and handbook references cover much. The issue says to revisit after using the redesigned handbook.

## B. Agreed, awaiting implementation
B1 One verdict before exploration. README.md:47-49, 63; issue@knowledge@validate-record-for-exploration; most of the 19 marked gaps. The issue still has
   boundary trials to run first. Another branch, no fixed date.
B2 Custom subject registers. README.md:50; issue@knowledge@custom-subject-registers; before release; metadata question open inside it.
B3 Goal lookup context (A9, first part). B4 docs/work directory (A8, first part). B5 Setup reclassification (A4).

## C. Ordinary work, no discussion needed
C1 Repair release.md step 9 (A7) or open an issue.
C2 journal call ID discovery, issue@cli@transcript-tool-discovery. managed-review.md:138 deferred it to orchestration work (Q1178). Moot or reshaped by A1.
C3 Mutation run reading zero tests as SURVIVED, issue in mutate. Manifest precautions, issue@mutate@target-specific-mutation-precautions.
C4 handbook-edit-before-regeneration, observation, wait for recurrence (across-methods.md:134-138).
C5 Implementation and Planning have no essential-responsibilities heading (across-methods.md:221-224). O: still true. No issue. Identify the obligations first.
C6 anchors indentation (first-contact.md:442). O: register rows still print flush left under nested components. No issue. Could join issue@cli@discover-and-read-project-knowledge.
C7 Local-notes lookup command from a linked worktree (first-contact.md:90-93). O: AGENTS.md gives the manual route, no command. No issue. Low value.
C8 Trials: reviewer roles, Assessment, smoke next steps (section D).

## D. Never tried in practice
D1 Reviewer roles. R1-R3 trials (review.md:301-308, 616-623). First trial read historical commits with prose roles handed over directly and "did not test
   managed delivery, run a comparison with the old roles" (review.md:162-168). A later managed run used Instructions, Knowledge and Transcript
   (managed-review.md:52-57). managed-review.md:83-85 says there was "no equivalent trial of the whole set of specialist roles". I found no saved report of a trial of
   Fitness, Architecture, Correctness, Specification or Foundations as roles. Searched only material/review names and role links, so a weak negative.
D2 Assessment. audit.md:124 "We have yet to observe an assessment". No commit since shows one. issue@methodology@audit-axes-beyond-the-design-record and roadmap item 2 hold it.
   audit.md:33 itself offers worker orchestration as the example subject, so A1 could be the first trial.
D3 The approval / ruling wording. material/assessment/judgement.md: "Nobody has yet observed agents using the new guidance".
D4 smoke-test.md:252-259, three trials. One reader with the actual exchange, one with a summary.

## E. Already done though the plan reads as open
 - implementation-gaps.md:10 "awaiting independent review and integration": merged with PR 175. Lines 7-8 and 118-121 too.
 - README.md:42-43 and 62-65 "return to the smoke study afterwards", 116-117: integration has happened.
 - README.md:313, 159-175: progress list of Q numbers, all settled.
 - README.md:491-512 discoverability of managed investigations: investigate.md now has the worked preview, --journal, supplements. Largely done.
 - first-contact.md:475-483, 551-590, 606: shared procedures and replacement built (methodology.toml [replace], handbook reference).
 - first-contact.md:518-520: init default is the Rust workspace with --docs-only. Done.
 - first-contact.md:498-503 grounding scope: grounding is a built-in register (model/src/manifest/registers.rs:197). Done.
 - first-contact.md:757-789 nested reference ids: done. Audit became Assessment. Setup and Retrospective remain (A4, A5).
 - first-contact.md:344-370 custom register discovery table: done (handbook reference).
 - managed-review.md:154-163 both cases: plan.md "Commit a plan that another checkout needs", contribute.md "Follow the pointers".
 - review.md:157-158 project context in roles: done (Q1080-1087, same file 192-206).
 - authoring.md:59-60 scope of transcript review: done. authoring.md:260-262 old lapse rule: reassessed in 7c3b35829.
 - implementation.md:357-358 "constraint on checker changes until we revisit the commits gate": Q1332-1334 settled it; guide no longer has it.
 - foundations.md:369-370, 459-462: Audit left for discussion; Assessment shipped.

## F. Overtaken
 - review.md:222-308 standing passage, assignment and "Discussion groups"; README.md:189-204 "Try this question first".
 - implementation.md:494-500 suggested discussion order; 84-98 earlier draft.
 - authoring.md:18-20 three independent readers per step: trial guidance for the recovery, now finished.
 - README.md:280-312 earlier investigation assignment, labelled as earlier but long.
 - README.md:473-489 Stage II: carried out.

## G. Code and Rust guidance
In my files the topic appears as finished work: local Rust addition removed after Q1200 (implementation.md:353-372), examples placed in
the architecture and oracles references. A promised home for "worked technical solutions" exists only as the nested-id mechanism
(first-contact.md:759-771). No such reference was written. Issues hold neighbours: designing-pure-operations-around-typed-values,
testing-infrastructure-guidance, a-one-time-technical-setup. No explicit deferral of a Rust reference found in my files.

## H. "Smaller methods"
README.md:26 and 376 never say which. The owner's words (L89640) are "the smaller ones". (I) Retrospective, plus the parts of Contribute not
designed. Worth asking the owner.

## I. Before retirement
 - README.md:396-401: revisit subjects outside the four stages (dynamic answers, implementation guidance, retrospectives) and check that the
   account supports the next redesign. No evidence that this closing pass took place. The migration report covers the Knowledge homes.
 - README.md:440-441 and plan.md "What must survive when a plan retires?": move unresolved leads out.
 - Leads with no issue today: comment cleanup scope, Retrospective redesign, goal register shape, release.md step 9, removal of
   Git precautions, unpublished-integration gap, responsibilities headings, reviewer role trial, anchors display.
 - No file outside the plan links to it (git grep). Issues and design cite nothing in it, so retirement breaks no reference.
 - roadmap.md already takes the release items.
 - Old branches engineering-knowledge (250 commits off main by identity) and implementation-gaps (14) and their feature worktrees remain.
   README.md:131-132 says the first is kept for comparison.

## J. Where launch or delivery of workers matters
 1 A1 itself.
 2 HB/methods/review.md "Dispatching managed workers"; "What would resolve the remaining uncertainty?" names `operation continue`.
 3 HB/methods/investigate.md "Which resources should a managed search receive?".
 4 HB/references/setup.md [agents] harness, pipefail test for managed workers, AGENTS.md delivery.
 5 handbook-src/integration.md "use the managed review operation"; release.md step 9.
 6 HB/methods/author.md capability table and the dispatch example; authoring.md:339-364 (what a worker receives).
 7 review.md:320-335: 900 s limit hidden from the worker, still true: crates/cli/src/cli/operation/processes.rs:97 fixes 900 s and no
   preview or brief text I searched mentions it. Preview omits runtime directions. issue visibility-of-investigator-context.
 8 README.md:466-471 premise that a dispatcher forwards nothing. The complete published role is what makes a native subagent told to read it workable.
 9 managed-review.md:80-101 needs committed input, feature-branch visibility, supplement directories. Native agents can read a working tree,
   which returns the moving-tree risk at managed-review.md:78-85.
10 smoke-test.md:181-209: the one real case of native agents. One general-purpose agent per task, told to read three role pages, both found
   actionable defects. But owner messages were injected as background, so isolation was incomplete.
11 Orchestration-side issues: startup-instructions-by-role (asks which startup text subagents load), review-briefs-recur,
   review-input-can-exceed, dispatched-agents-write-their-report, a-dispatched-agent-can-hand-back, worker-activity-beside-reports,
   transcript-tool-discovery. Their meaning changes with A1, so decide A1 before working on any.
12 D1 role trials: what is tested depends on the delivery route.
13 A2: independent review before integration names both routes.
