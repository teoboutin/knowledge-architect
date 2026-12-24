# Plan B: what is still open in the recording, migration, investigation, design and planning files

Tree: main 5e0b63a21, 2026-12-22. EK = docs/plans/engineering-knowledge/. Read in full: the 14 assigned
files, EK README, EK audit.md, the history-commands README, docs/roadmap.md, release.md.
Tags: [obs] observed here, [rep] stated by a document, [inf] inference.

## A. Needs a discussion with the owner

1. **Orchestration ownership.** investigation.md:1220-1224; migration-method.md:41; migration-report.md:166-171;
   The EK README never mentions it. Parked by the owner "while migrating knowledge" [rep]. That migration
   landed (PR 175), so the reason for parking has gone [inf]. Issue: issue@orchestration@orchestration-ownership,
   which keeps `former goal independent-agent-delegation` and `former goal compose-agent-and-mechanical-operations` separate.
   Not on docs/roadmap.md [obs]. Many items in section F depend on it.
2. **Smoke study and short exchanges.** README.md:26, 63-65; migration-report.md:28-29, 55-57, 238-242.
   Q1387-1390 kept transcript review for concluded design discussions and the handbook delivers it
   (methods/review.md "Protect what the owner understands"). What remains is whether very short exchanges
   change that, plus the three trials in smoke-test.md "What to try next". No issue holds it.
3. **Sanitising code comments.** README.md:109-114; migration-report.md:40-42; implementation.md "Sanitising code
   comments". Owner calls it important; extent, timing and whether verification evidence sits beside code are open.
   No issue holds it: it would be lost if the plan retired.
4. **Working documents: docs/plans to docs/work and citation forms.** audit.md:105-117, roadmap.md:10-12,
   issue@knowledge@working-documents. Directory agreed Q1439-1440 [rep]; citation forms, collisions and treatment
   of headings/material still need design. Before release.
5. **Goal context.** roadmap.md:19-23, issue@knowledge@goal-context, gap at
   crates/knowledge/docs/design/project-knowledge/finding-an-explanation.md:229. The lookup including group context
   is agreed; inventory content, entry advice and titles in AGENTS.md are open. Before release. Observed:
   `show goal@targeted-mutation-testing` prints the entry alone, no group introduction.
6. **Custom registers, the undecided part.** issue@knowledge@custom-subject-registers "What remains a project
   decision": metadata such as Thaum's ambiguous/chosen status; when to drop heading-based custom registers.
7. **Setup as a method.** Gap at .../instruction-delivery/delivering-instructions.md:196; README.md:26. That setup is
   a method and host instructions a reference is agreed; the split and content are not designed. No dedicated issue.
8. **Retrospective.** README.md:154-155; recording-foundations.md:437-441; migration-report.md:128-131, 383-387;
   delivering-instructions.md:196-205 ("Revisit the status of retrospectives when redesigning that activity").
   Open: status as a method, warning signs of method failure, where an observation goes with no retrospective
   planned, what counts as improvement. Related issues: a-target-project-collects-no-feedback-from-use,
   the-review-cost-counts-are-not-compared-yet, help-projects-design-their-own-methods. No issue holds the redesign.
9. **Paged replies.** migration-report.md:48; gap design@methodology@bounded-answer. Agreement Q363-366 stands, but
   the author recommends a trial (opening cue vs ending alone) before changing MCP. Applies only to the MCP
   operation and journal pages (bounded-answer says so), so decide after 1.
10. **Legacy support.** migration-report.md:49; issue@model@retiring-legacy-records. Waits for Thaum's upgrade; no
    date. Also depends on migrating our own other components.
11. **Retiring Rust extensions.** migration-report.md:91-93; issue@knowledge-architect@distribution-without-rust-extensions.
    Owner leans that way; Thaum's verbatim citation checks are the known blocker. No release link stated.
12. **Relations and selection.** roadmap.md:43-47; issue@knowledge-architect@which-relations-should-guide-knowledge-selection.
    Roadmap priority 2. Later, needs real misses.
13. **Site / explorer.** roadmap.md:48-53; issue@knowledge-architect@the-documents-do-not-render-as-a-site;
    goal@publish-documentation. Intended as a separate Codex design discussion that also trials the methods.
    EK recording files add no navigation work of their own beyond the issues named here.
14. **CLI list/show, and record queries through MCP.** investigation.md:1210-1219; recording-foundations.md:142-143;
    issue@cli@discover-and-read-project-knowledge. The MCP exposure and worktree-of-a-long-lived-server questions
    (investigation.md:1214-1219) are in no issue I found.
15. **Smaller design questions tied to later work.** Shape of the goal register (foundations.md, deferred by owner);
    declarations losing shared prose (issue@model@declarations-can-lose-shared-qualifications); pass not mentioning
    the migration window (recording.md:742-744, issue@check@visibility-of-deferred-checks); principle fragments
    (recording-reliance.md:147-149, issue@knowledge@handbook-principle-fragments); implementation delegation
    (migration-report.md:128-130, issue@methodology@cost-of-implementation-delegation); pure operations
    (design.md:247-249, issue@methodology@designing-pure-operations-around-typed-values); excess verification
    (investigation.md:1015, issue@methodology@verification-and-use-of-documented-tools); untracked handbook files at
    regeneration (migration-report.md:301-306, issue@check@handbook-edit-before-regeneration); whether every release
    has an entry (migration-report.md:326-332, issue@check@release-without-entries); foreign builds
    (migration-report.md:355-361, issue@check@where-to-refuse-foreign-builds); citations between plans, retained
    provisionally Q1386 (recording.md:691-699), natural companion of item 4.

## B. Agreed, awaiting implementation

1. **One validity verdict before exploration.** Settled Q1322-1325, 1375-1386. README.md:47-51, 63; recording.md:634-653,
   701-708. issue@knowledge@validate-record-for-exploration. It accounts for 12 of the 19 implementation-gap headings [inf, my
   grouping]: knowledge-architect model-crate; knowledge validity-for-exploration; check
   a-writer-refuses-over-an-incomplete-model; model what-the-model-represents, a-failed-parse-is-loud; query
   inventory-before-validation, reverse-lookup, id-lookup-command, anchors-listing-command, register-partitions,
   selection-by-tag, audit-inventory.
   Reproduced in a fresh docs-only project: a plan citing a missing design subject makes `check` exit 1 while
   `id` prints "free" and `anchors` lists homes, both exit 0. Not release-blocking per roadmap.md:32-37 (labelled
   "proposed", so the owner has not confirmed). Before coding, technical boundary trials remain: recovery during rebase,
   a deleted collection that is itself linked, planned paths, which Markdown links count, extension configuration.
   These look like implementer trials, with the rebase and planned-path results worth showing the owner.
2. **Custom subjects: warnings, reliance, headings in inventories.** recording.md:483-511. Two gaps
   (custom-registers, relies-on-list). Reproduced: checker rejects both a warning in a custom subject and a design
   relying on one. "Separately after this branch and before the next release".
3. **README links.** Two gaps in design@check@links-are-navigation-rows (climbing above the directory; reference
   definitions). migration-report.md:119-121, 259-263. First establish what split heading registers use. No issue found.
4. **Warning outline across revisions.** recording-navigation.md:223-286; issue@query@warning-outline-for-review.
   "Later branch".
5. **history-commands**: `split-by-path` and `prune-dead-paths` absent from `klarch history --help` [obs].
   Behaviour and C1-C6 claims are settled in its material; needs a check of old premises. roadmap.md:48-52 uses it
   as the trial of methods on real work, so it answers planning.md:356-384 too.

## C. Ordinary work, no discussion needed

- issue@query@show-answers-otherwise-than-the-check-on-some-references, generic path part: roadmap before release.
- issue@model@old-plan-collections-look-like-misnamed-plans: "Before release" in its body, absent from the roadmap.
  Its remedy text will change if docs/work lands, so do it with A4.
- Ten root issues to reclassify: migration-report.md:88-91, material/migration/roots.md section 7. All ten still sit
  under docs/open-issues [obs]. Two closures and several moves are proposed there; not in any issue.
- Eight undeclared reliance pairs (roots.md section 7; issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite).
- .knowledge-architect/release.md:104-105 asks for `standards` and `basis.additional.changelog`. A search of tracked
  files outside plans and changelogs finds the field only there [obs]. Repair before a release.
- Declaration near misses (lists, capitalisation, indentation) and a second generator claiming one destination:
  recording.md:1216-1223. No issue found.
- Teaching candidate: last comparison of repairs with the actual reports (migration-report.md:383-385); not
  in methods/review.md [obs].
- issue@create@init-accepts-a-destination-git-ignores: roadmap.md:40-42, before recommending adoption.
- Defects found and deliberately left: issue@model@unstaged-link, issue@check@partial-output, issue@model@parser-startup,
  issue@query@premise-limit-summary, issue@check@ignored-subject-settings.

## D. Recovery migration beyond the five homes

Counted from `cargo klarch migration` and subject headings under docs/design [obs].

| Home | Subjects | Without an internal heading |
| --- | ---: | ---: |
| Five Knowledge homes | 289 | 0 |
| Root | 129 | 111 |
| transcript 33, worktree-pool 28, git 25, gates 22, history 36 | 144 | 141 |
| cli 15, create 15, mutate 13, xtask 8, cargo-reader 5, testing 3 | 59 | 55 |
| orchestration 4, agents 6, execution 8, harnesses 5, journal 2, local-state 2 | 27 | 27 |
| Total | 648 | 334 |

A missing heading shows a subject was not revisited; a present one does not show its reasoning was recovered.
Deferred deliberately: README.md:412-414 and investigation.md:531-536 (Q1007-1009). Follow-up is
issue@methodology@this-repository-s-heads-await-the-design-record-axis, to be done by small Assessments (roadmap 2).
The orchestration family's 27 subjects should wait for A1.

## E. Evaluation of methods

Nothing here has been evaluated on substantial work. Only smoke tests (reword, squash-scattered) and small fixtures
exist: recording.md:460-481 (four sessions, no difference seen, no control), audit.md:122-127 (Assessment never yet
carried out), smoke-test.md "What to try next". Planned evidence: roadmap.md:48-56. No measure of improvement chosen
(recording-foundations.md:437-441).

## F. Items depending on how workers, subagents and reviewers are launched or delivered to

- Delivery of project orientation in roles, G2: investigation.md:128-134; now met by generated roles that embed the
  introduction and map (handbook/roles/searcher.md) [obs]. Native definitions must carry the same assembly, including
  custom register discovery rows (recording.md:417-422).
- Role edition: the managed launcher takes the role from the reviewed commit (README.md:466-468; methods/review.md
  "Dispatching managed workers"). An installed definition comes from the session's checkout [inf]. Matters when a
  change edits the guidance under review.
- Shared method text: investigators read the whole method (Q1055-1058, investigation.md:916-924).
- Resources: journal helper and its default session (investigation.md:932-942), web tools (926-930),
  scratch supplements and report recovery (1069-1104), the 900 s deadline.
- Partitions given to workers and refusal before dispatch (validate-record issue; design@query@register-partitions).
- Paged MCP answers (A9), record queries over MCP (A14).
- Reviewer slots and memory pressure: migration-report.md:202-211.
- Transcript reviewer working from the exchange or from a summary: smoke-test.md, explicitly "Defer the wider
  orchestration question".
- Warning outline offered to reviewers (B4). Delegating implementation (A15).
- Issues: orchestration: visibility-of-investigator-context, worker-activity-beside-reports,
  additional-investigation-questions, review-input-can-exceed-a-workers-context,
  review-briefs-recur-against-the-review-invariants, a-failed-worker-s-error-names-neither...,
  dispatched-agents-write-their-report-as-they-work, a-dispatched-agent-can-hand-back-while-its-own-agents-run;
  execution: lost-launch-responses; claude: a-refused-stream...; cli: transcript-tool-discovery,
  the-workflow-commands-cost-more-typing...; local-state: disappearing-sqlite-journal; methodology:
  startup-instructions-by-role, how-parallel-work-is-partitioned-among-agents, cost-of-implementation-delegation.
  Several would vanish rather than need work if managed operations were retired [inf].
- Handbook text to change: methods/investigate.md "Which resources should a managed search receive?",
  methods/review.md "Dispatching managed workers" and the `operation continue` row; README.md:491-512.
- Release: see G. Eight published crates are new since v0.12.0.

## G. What a release would need

Workspace version is still 0.12.0; 492 commits since the v0.12.0 tag [obs].
Named by the roadmap: working documents (A4), custom registers (A6/B2), goal context (A5), generic path lookup (C).
Named only in its issue: old plan collections. Not a blocker by proposal: the validity verdict.
Changelog: one major workflow entry, compared with v0.12.0, migration instructions separate by subject
(implementation.md "Lead for compatibility and release work").
Eight workspace crates marked publishable have no counterpart in v0.12.0's crates/: agents, methodology, claude,
codex, execution, local-state, journal, orchestration. Each needs an owner-published placeholder and trusted
publisher (release.md). Whether placeholders already exist on crates.io was not checked. Releasing first and
retiring orchestration later would publish crates only to abandon them, so A1 precedes release [inf].

## H. Already done though the plan reads as open

- investigation.md:149-151 G2 "still await delivery": done, roles generated with project context.
- investigation.md:241-242 "Implementation and migration are still ahead"; 589, 660-662 "Design still awaits the
  switch": done, recording.md:14-19.
- investigation.md:172-174 "design the grounding register now": done.
- investigation.md:898-899 Q1051 "still open": settled Q1055-1058 at 916.
- README.md:491-512 managed investigations discoverable: taught in methods/investigate.md.
- README.md:464-489 review split: roles exist.
- recording-foundations.md:14-17 aside, 163 "The current reader still expects separate registers": done.
- recording-foundations.md 344-346, 536-542 inventories: 15 principles and 8 assumptions now live.
- recording-tools.md:217-224 "still ahead of the delivery": delivered in Design and Implement (226-241).
- recording-examples.md:288 "Open after Q880": settled Q883-886 at 303.
- examples.md proposals (102-179): applied, 197-277.
- recording.md:775-819 "questions for discussion": settled Q1335-1357, implementation-gap tag exists.
- recording.md:460-481 trial of discovery guidance: done, inconclusive.

## I. Overtaken

- investigation.md:473-494 partial exploration: the text flags this itself (475-476).
- recording-navigation.md:168-221 alternative tag and levels 4-6, groups 109-151: removed at Q1356-1357 / Q966-974.
- recording-conversion.md: whole file historical, says so.
- migration-report.md:53-58 "Prepare for integration", "owner's proposals for Audit": integrated; Assessment exists.
- migration-report.md:285-286 "eventual audit discussion": held.
- README.md:280-312 earlier assignment; 416-441 "Until Stage II"; 363-368 stages: finished.

## J. Stale or misleading passages worth repairing first

- README.md:15-28 stops at PR 175. PR 176 (30 commits, tip = current main) merged Foundations and Assessment on 2026-12-22.
- README.md:47-50 names custom registers alone as due before release; the roadmap names four items.
- README.md:39 (287 subjects) and 374 (75 methodology subjects): now 289 and 77.
- migration-report.md:49-58 is the "Where to resume" that README.md:43 links to, and it points to integration.
- README.md:52-53 mutation trials that never finished: no owner or issue. Harmless unless someone reads a gap in review.
- Nothing in the README tells a reader that orchestration is the largest parked question.
- issue@methodology@this-repository-s-heads-await...: its third paragraph asks about level-two groupings, since retired.

## Not examined
Other plan files beyond targeted passages, the owner transcript, crates.io, the material reports other than
roots.md section 7-9, open PR state of remote branches, correctness of the 12-of-19 gap grouping by any reader but me.
