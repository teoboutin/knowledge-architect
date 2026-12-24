# How the project came to run its own worker orchestration

Main at 5e0b63a21. O = observed in a file or commit I opened. R = reported there by someone else. I = my inference.

## How to open the sources

| Short name | Command or file |
| --- | --- |
| PLAN | `git show origin/plan-supported-harnesses:docs/plans/milestones/supported-harnesses/<file>` (tip 0b9eb7826) |
| T1 | PLAN `transcripts/1.txt` (L1-L64) |
| T2 | `git show b6ce331ed^:docs/plans/milestones/executable-methodology/transcripts/2.txt` (L92-L169) |
| EM | same directory, `README.md`, `deliberation.md` |
| AO | `git show 3cf8078f3^:docs/plans/agent-operations/{README,deliberation}.md` |
| ARCH | `git show 9f2fed3d1:.knowledge-architect/history/engineering-knowledge/README.md` (76k lines; I give line and L number) |
| v0.12.0 | `git show v0.12.0:<path>` |

Copies of these are beside this report (plan-t1.txt, em-t2.txt, em-*.md, ao-*.md, ek-archive.md).

## Chronology

| Date (2026) | Event |
| --- | --- |
| 10-10 | First saved Claude workflow ships (3fde06b66). Record search workflow follows 11-15 (5a857d219) |
| 12-14 | v0.12.0, the last release: 18 agents, 15 shipped skills, 4 workflows, primer, installed under .claude/. Nothing since is released |
| 12-15 | Owner opens multi-harness work (T1 L1) |
| 12-16 | Plan approved (T1 L64), committed 8a247cc7a, repaired 0b9eb7826. PR 160 green, held unmerged (T2 L94) |
| after L64 | Owner reopens it at T2 L92 |
| 12-17 02:59 | New milestone replaces it (4e35caffa) |
| 12-17 14:07 | 25ec38900 deletes installed agents, skills, workflows and agent-skills. a9dec4138 removed the installer 20 minutes earlier |
| 12-18 | Smoke test. Owner criticises procedure, tool-less workers, no resumption |
| 12-19 | Execution/journal/local-state built. Handbook committed (69b23fcee). Work and seeded dispatch retired (5f883f650) |
| 12-20 | Both plans closed (3cf8078f3) |
| 12-21 | Owner doubts the manager (ARCH 75073) and parks the review of it (75253) |
| 12-22 | Issue opened: crates/orchestration/docs/open-issues/orchestration-ownership.md (d088973c6) |

## 1. The plan branch's design

### What would be generated (PLAN project-adoption "Ownership after adoption")

| Destination | Content | Why it exists |
| --- | --- | --- |
| .agents/agents/*.md | canonical assembled Markdown agents | agents |
| .claude/agents | relative symlink to ../.agents/agents, or copies with `claude-links = false` | agents, Claude |
| .codex/agents/*.toml | rendered from the same assembled definition | agents, Codex |
| .agents/skills, .claude/skills | skills and link | skills only |
| .claude/workflows/ | bundled names only | workflows only |
| .knowledge-architect/PRIMER.md, root AGENTS.md | explicit read, generated root | instructions; superseded by today's generated AGENTS.md and handbook |

- Scope: project only, committed. No user-scope install appears anywhere in the plan (O). The v0.12.0 ground for committing: a fresh clone, web session or review worktree has the files without a build (`installed-files-committed`).
- Selection: `[agents] harness`. Absent table = Claude; empty list = none; any subset otherwise (PLAN README mapping table).
- Versions: expected bytes come from the pinned bundle plus project sources. Working and staged trees are compared with a fresh assembly. A commit is read from its own blobs and never regenerated (PLAN installed-snapshots "Resolution and currency").
- Drift: `check`/`--staged` compare; CRLF normalised for text; link target checked separately.
- Precedence and customisation: additive only. `extensions/agents/<target>.md` appends brief text; it may not replace identity, permissions, model or rules (PLAN project-sources). Replacing shipped text stayed an open issue.
- Collisions: an occupied destination is a refusal of the whole install. Generated directories are pruned wholesale after adoption.
- Harness precedence between user and project agents of one name was not examined (O: not found in the plan).

### Needed for agent definitions alone

Needed: one assembled source per role, two renderers (Markdown+YAML, TOML), project selection, currency check in working and staged trees, collision refusal, pruning, a decision on links or copies, metadata per harness.
Only for skills or workflows: skill tree and link, `additional-triggers`, skill extensions, extraction of briefs from JavaScript, shared manual audit protocol and counting command, .claude/workflows ownership.
Largely gone or already built since (I): the shared configuration crate and `%%`/fragment authoring exist in another form as handbook assembly; historical agent identities matter only if definitions become citable again, and citations of native instructions were removed; transcripts, pool move and AGENTS.md generation landed on main.
Simplification to examine (I): committed roles already exist in .knowledge-architect/handbook/roles/. A definition could be a thin file that names the role to read. That avoids most drift and rendering, at the cost of one read.

### Probes

| Claim | Status | Version |
| --- | --- | --- |
| Codex loads root and component AGENTS.md by start directory | probed, `codex debug prompt-input` (T1 L5) | Codex 0.177.4 |
| Codex does not expand `@primer.md` | probed (T1 L5) | 0.177.4 |
| Codex 32 KiB instruction default; TOML custom agents; .agents/skills | documentation only (T1 L5) | - |
| `omitClaudeMd` in Claude subagents | documentation only (T1 L9) | - |
| Claude loads AGENTS.md with no CLAUDE.md | probed (T2 L123) | Claude 2.1.347 |
| CLAUDE.local.md suppresses AGENTS.md | documentation only (T1 L5) | - |
| Codex dispatch inherits the conversation unless `fork_turns="none"` | session's own interface (T1 L37) | not stated |

No probe ever installed and dispatched a custom agent on Codex, or a shared definition on both. Slice 7 left that to implementation. This is the largest factual gap for the owner's current proposal.
Installed today on this machine: Claude 2.1.354, Codex 0.179.0 (O).

### Agreed or proposed

- Owner proposed: .agents as the one directory with symlinks for skills and agents (T1 L1), extending installed subagents (L38), project assembly for everything (L41).
- Session proposed, owner accepted: native TOML rendering, ownership table (L44), capability floor (L38), D1-D4 (L64 "agreed on the 4 defaults and the current plan. send review").
- Many threads became "approved" only through that single batch approval. It approved one plan covering skills, workflows and agents together. It is not a ruling on agents alone (I).
- The floor table put "Named custom agent definitions: Optional, if equivalent dispatch is possible" (T1 L37), so installed definitions were never held to be necessary.

## 2. Why the direction changed

Owner, T2 L92:
> "under current design, it is our project that is adapting to the harnesses we'd choose to support. This means that we become reliant on the quirks of each of those harnesses, and each one we take in is an additional burden"
> "we have to make compromises on tools such as the claude dynamic workflow, and compensate by adding more methodological instructions to our skills"
> "implementing our own version of 'claude dynamic workflows', potentially with more capabilities such as the ability to act on the filesystem directly"

Sequence:
1. L92 owner proposes a customised harness built on Pi.
2. L95 owner: subscription use of Claude is a constraint, external harnesses must stay.
3. L97 session separates the interactive harness from workflow execution.
4. L103 owner: "The Rust orchestration engine with replaceable agent execution backends is very compelling indeed".
5. L115 owner: "maybe providing the capabilities of skills and subagents only as mcp tools for every harness might be the simplest".
6. L118 session: "Subagents could disappear from the installation entirely". L119 owner agrees, and "implementing a model of .agents directory now seems much less useful, even not at all".
7. L163/L169 agreed and written. EM deliberation: "Delivery supersedes directory links, native renderers, primer loading ... and per-harness workflow installation."

Alternatives set aside:

| Alternative | Premise of its defeat | Today |
| --- | --- | --- |
| Native installation per harness (PR 160) | must carry skills, primer, workflows and manual fallbacks for each harness | premise mostly gone: methods are committed Markdown, no workflows |
| Own harness on Pi | subscription terms, remote control, UI maintenance (AO "Losing alternatives") | still holds |
| MCP only | excludes shell-only access | unaffected |
| Manual fallback beside saved workflows | duplicates procedure | moot without workflows |

Later restatements by the owner:
- ARCH 32488-32490 (L38706, 12-18): "if we cannot reliably provide the same level of operating quality and features as a subagent managed by the harness itself, I think going back to a different endeavor might be better. The important capability we wanted to achieve was something equivalent to claude code dynamic workflows, with two additions: harness agnostic within what we support, and with the orchestration being able to act on filesystem for intermediate mechanical operations."
- Q198-Q201 agreed at L38820. They became `former goal independent-agent-delegation` and `former goal compose-agent-and-mechanical-operations` (docs/goals.md:198, :206).
- ARCH 37802 (L41169, 12-19): "we should avoid taking onto ourselves more responsibilities on orchestration and worker related aspects than what common harnesses themselves provide. I even favor taking less of those upon us."
- ARCH 53806 (L67788, 12-20): "there is something we might have lost ... they were naturally well aware of the exact surface of the investigation ... Now we are mostly hiding all of that under our own context builder." Issue visibility-of-investigator-context.
- ARCH 75073-75076 (L100405, 12-21): "implementing our own orchestration manager might have been quite excessive. The idea of dispatching a simple native harness agent instructed to read the roles is fairly reasonnable for harness portability. And we now have a much rarer need for dispatching large amounts of subagents at once ... The whole orchestration thing is a very large committment for this project."
- ARCH 75253 (L100450), to Q1361 on reopening it from first principles: "yes, though I'd park it for now".

## 3. Which reasons still hold

| Reason | Depended on | Holds today? | Check now |
| --- | --- | --- | --- |
| Reproduce dynamic workflows on every harness | workflows being prescribed | No for the prescribed case. The composition goal is separate and unwithdrawn | Name real operations that need steps between workers |
| Filesystem steps between agents (Claude scripts had no shell) | workflows, harness limit | Weakened: a main session can run klarch commands between dispatches | Re-read the current Claude workflow limits only if workflows return |
| Avoid rendering skills, primer, triggers per harness | skills installed | No: handbook is plain Markdown | - |
| Agent formats differ (MD/YAML, TOML) | harness limit | Reported then; applies to definitions alone | Load one definition on 2.1.354 and 0.179.0 |
| Role delivery with project context | independent | Need holds, managed workers are not the only answer: roles are committed files | Does a native agent reliably read the full role? |
| Role at the reviewed revision | independent | Holds; native definitions load at session start | Thin definition reading the role from the assigned checkout |
| Independent reviewer context | independent | Holds, and native dispatch is weaker, see 4 | Exactly what each harness injects |
| Resuming a worker with its context | harness feature | Native ability exists in the CLIs (probed 2.1.347/0.179.0). For native subagents not established here | Resume a finished native subagent on both |
| Cross-harness workers (Claude main, Codex worker) | independent | Lost with purely native agents | Does the owner still use it? They asked for it on 12-18 for quota (ARCH 24539) |
| Evidence and transcript review | independent | Transcript readers work without orchestration. Journal of assignments does not | Are native subagent transcripts attached on Codex? |
| Isolated checkouts | independent | Pool is a separate component | Native agents reset their directory between calls (Claude 2.1.337) |
| Recovery, supervision, capacity, leases | created by owning processes | Mostly self-inflicted: needed because we launch processes | Incidents in issue a-dispatched-agent-can-hand-back-while-its-own-agents-run predate it and concern native agents |
| Prompt cache sharing | workflows | Owner: "it's a small optinisation" (ARCH 33061) | - |
| Subscription terms | independent | Bears on `claude -p` workers, not native subagents | Provider terms if managed workers stay |

## 4. Failures that would return with installed definitions

1. Stale definition after install or edit. The harness runs the definition registered at session start. Real case: four goal reviewers ran on 0.9.0 text after a move to 0.10.0 until the owner noticed (e9b5a0483).
2. Main branch's copy used from a feature worktree. Measured on Claude 2.1.337: after `cd` or EnterWorktree, agent and skill copies stay those of the launch directory (v0.12.0 crates/agent-skills/docs/grounding/claude-code-worktrees.md). This repository worked around it by a general-purpose agent whose brief opened with the branch's file (v0.12.0 CLAUDE.md `repository-skills`). The shipped text offered adopters no remedy, on the owner's choice (`no-remedy-for-the-main-branch-copies`). All work here happens in feature worktrees, so this is the routine case. For Codex: unknown.
3. Startup text by role. Claude subagents load the project instruction hierarchy (documentation, 12-05); reviewers paid for the whole primer. Today's roles embed about 16 KB of project introduction and catalogues, and AGENTS.md is 24 KB. Installing roles verbatim would probably deliver that twice (I). `omitClaudeMd` would drop user and local instructions too. Managed Claude workers set CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 (O, crates/harnesses/claude/src/lib.rs:53), so their role file has to carry the introduction (I).
4. Independence. In the 12-22 smoke test both native reviewers received the owner's earlier messages, injected by Claude Code (docs/plans/engineering-knowledge/smoke-test.md, "What did independent review actually cover?"). Codex forks by default (T1 L37).
5. Name collisions and ownership. Prefix ownership meant deletion rights in a shared directory. Workflow names could collide unnoticed (issue at v0.12.0). For agents the checker held name = file name.
6. Drift machinery. Byte comparison, staged comparison and self-hosting defects (issue a-staged-check-compares-installed-files-with-unstaged-shipped-text) were deleted in a9dec4138.
7. Copies relisted per slot: seen for skills, not established for agents.
8. Write tool refused reports: "Subagents should return findings as text, not write report files" (Claude 2.1.337). Shell redirect worked.
9. Reports returned whole filled the main context (v0.12.0 issue a-review-run-by-a-workflow-keeps-no-report-in-the-transcript).

"Agent type not visible until restart": the record shows definitions fixed at session start, and a skill present only in the worktree not listed. New workflows were listed mid-session in two sessions. I found no direct probe of a new agent added mid-session.

What native agents gave that ours first lost: ordinary tools (the first adapter gave Claude only Read/Glob/Grep, owner ARCH 26279), native continuation, live inspection, completion notices, a dispatcher who knows its own brief.

## 5. When dynamic workflows stopped

Two separate events:
- Mechanism: 12-17. T2 L92-L119 decided replacement by our own engine; 25ec38900 deleted the four scripts. The need was still thought to exist.
- Need: 12-18 to 12-19. Owner, ARCH 24799 (L32151): "I now favor 'lighter' orchestration based tools that make use of less agents, with less mechanical specification of what to read". Same message: design audits "always get pushed back because the entry token cost is too high"; a brute-force record search "becomes much less relevant". 5f883f650 (12-19 23:41) retired worklists and seeded dispatch. ARCH 75075 confirms rarer mass dispatch.
Qualification: the same 12-18 message wants whole-record reading preserved ("can still be quite useful"). The owner's global CLAUDE.md still authorises workflows as an option. Later that night they still described the engine's aim as an equivalent of dynamic workflows (L38706), so retirement of the need was gradual.

## Limits

- PLAN `search/discussion-1.txt` (649 lines of generated verdicts): opening and a term search only.
- T2: owner messages in full; session messages L94, L97, L102, L118, L123 in full, L108 nearly so, the others by search.
- ARCH: searched for orchestration, native, subagent, workflow terms in owner messages; read the passages cited. A relevant remark in other words could be missed.
- project-foundations transcript 1 was only searched.
- I ran no harness probe. Harness behaviour above is as recorded for the versions named.
