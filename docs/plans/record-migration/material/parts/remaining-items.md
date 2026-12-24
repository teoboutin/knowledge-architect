# What is left before 0.13, and what an upgrading project receives

Read at 767ec17aa (slot 20), 24 December 2026, with the later 8671f5ae1 compared where it touched the changelogs.

**Questions given.** Apart from migrating the design record, what is left before 0.13? Check the open items of
three plans, say what can retire and what must be kept first. Is the material an upgrading project receives correct
and usable: missing breaking changes, entries about things never released, contradictions, the order a reader needs?

Labels: **Tried** means I ran it. **Read** means a document, source or transcript says it. **Inferred** is mine.
`history-commands` was not assessed.

## 1. Answer

1. Seven things are left before the release. Three were asked for by the owner in their own words. One of
   those, the lessons on invented arguments, is a condition they set and is only partly delivered.
2. The upgrade works. A small project of 0.12 reached a passing `check` with today's program, and the
   `xtask` that 0.12 generated compiles and runs unchanged against today's libraries.
3. The changelog is not usable in the order it is written. Steps that need the old program come after steps that
   replace it. The README sends an upgrader to a changelog that lacks the warning the owner requires.
4. The smoke tests no longer hold the release (section 2).

## 2. What the owner said, with the question answered

Session c751a0e2 unless noted. Line numbers are those of `transcript show`.

| Subject | Words | Answering |
| --- | --- | --- |
| Custom registers (Codex session 01a27ad6, L96481) | "agreed on these three points, but we do not need to handle them on this branch I think. Should be handled before next release though" | Q1315 retire heading registers gradually, Q1316 warnings, reliance and headings for custom subjects, Q1317 keep project classifications separate |
| Goal context (same, L105187) | "This can be left open in an issue scheduled to before next release" | Q1413, and their own ideas: introductions in `show register@goal`, reading goals directly, or titles in AGENTS.md |
| docs/work (same, L106204) | "q1439 yes I think this is better", and on citations "both read quite strangely, I'd consider taking the opportunity to improve that" | Q1439 the name, Q1440 a separate branch. **They did not say before the release.** The roadmap and the issue do. |
| Lessons (L6040) | "Those lessons about manufactured tests and records, with the why, must be transmitted to migrating projects properly at release" | Unprompted |
| `legacy-records` (L5155) | "I am starting to consider dropping legacy records before release too" | Unprompted. Q1480 asked directly at L5479. The reply (L5481) was to migrate our record first, so it is **unanswered**. |
| Order (L5751) | "once everything is mostly ready for release, when other items of engineering knowledge open plan have also been handled" | Q1487 |
| Date (L10895, corrected at L10952) | "The best scenario would be releasing v0.14 by the end of today", then "I meant v0.13" | Unprompted |
| Smoke tests (L11084) | "I am fine releasing 0.13 with limited testing of behaviour of agents, and fine tune the instructions over the next version" | Unprompted. It replaces Q1487 as a condition. In the same message: "Do not take that as a reason not to report to me for significant changes and ask questions." |
| Teaching that quality precedes rules (L6525) | "Shipping it can come later on" | Q1492 as a principle. Not a condition of 0.13. |

"Handled" in Q1487 does not say which items must be built. A same-day release and all of them cannot
both hold. The owner has to choose for rows 3 and 4 below.

## 3. The corrected list

### Before the release

| # | Item | State and evidence | Depends on | Owner? |
| --- | --- | --- | --- | --- |
| 1 | Decide `legacy-records` | Open, Q1480. It sets the text of five entries of the cli changelog, setup.md line 259, two READMEs, and whether `migration` and `tripwires` ship. | none | **Yes** |
| 2 | Say what to do with an old rejected.md or tripwires.md | Open. **Tried:** without the mode, `check` says "move it there, or delete it". Once the slug is stripped the file passes in silence. | Needed if 1 is yes, useful anyway | No |
| 3 | Custom subject registers | Open. **Tried:** a warning is refused ("misplaced or unsupported marker") and so is reliance ("rely on a design or grounding subject, principle or assumption"). Largest item. Model, check, query, handbook. | none | **Yes, to defer.** They asked for it before the release. |
| 4 | docs/work and its citation forms | Open, docs/work does not exist. Every adopter must move plans in 0.13. Deferring makes them move twice. | Before 7. Citation forms need a design | **Yes**, do or defer |
| 5 | Goal context | Open. **Tried:** `show goal@targeted-mutation-testing` omits the promise of its group. No migration depends on it, so a patch release could carry it. | none | To defer |
| 6 | Two small defects | **Tried**, both reproduce. (a) `show` of a path cited generically says "referenced by nothing", and the generic form says "no anchor is named *". (b) On an old plans directory `check` says "rename the directory" for `specs` and `milestones`, against the changelog. Its issue says "Before release". | (b) before 7 | No |
| 7 | The upgrade material | Sections 4 to 6 | 1, 3, 4, 6 | They required the lessons |
| 8 | Release steps | `methodology` is at its placeholder (read, main-today.md). The trusted publisher, the macOS run and the opt-level check of release.md step 9 remain. | all | **Yes**, publisher and approval |

If 3 is deferred, a project with a file register can wait. **Tried:** a file register with a `status` key raised no finding of its
own in phase 2. Phases 3 and 4 did not run there. The project would move its register in a later version.

### After the release

| Item | State |
| --- | --- |
| One validity verdict before exploration | Open, 12 or so of 18 gaps. The roadmap proposes not to hold the release. The owner has not confirmed. |
| Record queries through MCP | Open question, issue in `query`. Owner favours trying it. |
| Setup as a method | Open, gap in `design@methodology@guidance-selection`. It would follow 1, 3 and 4. |
| Comment cleanup | Open, **no issue**. Owner calls it important and wants a discussion. 868 lines of Rust outside `mutate` mention a mutation. |
| Retrospective redesign | Open, **no issue** |
| Shape of the goal register | Open, **no issue**. Owner: "In the long term, it might be interesting to revise more deeply the structure of the goal register itself" (L105235) |
| Essential responsibilities in Implementation and Planning | Open, **no issue**. Neither page has the heading. Every other method has. |
| Smoke study, the three trials | Overtaken as a condition. Real work in consumer projects replaces them. |
| `partition`, keep or drop | Waits for use. Kept by the main session, not by the owner. |
| Placeholders of seven or eight removed crates | Owner only. Tracked in `issue@knowledge-architect@retired-crates-remain-on-crates-io`. Does not hold the release. |
| Teach that quality precedes a rule | Issue exists. Later, by the owner's word. |

### Done or no longer wanted, though a plan lists them as open

| Item | Evidence |
| --- | --- |
| Orchestration | Removed at 0745352ef, goals at ae10e5868 |
| Obsolete step 9 of release.md | Gone at 7598d777e. engineering-knowledge/README.md line 63 still lists it. |
| Git precautions to remove | Mostly done: 6b5339cb3, b76eddda2, ad420d202, 016848da7. No separate discussion of Contribute took place. Ask whether anything is left. |
| Paged replies | Went with the server. What it taught is in the MCP issue. |
| implementation-gaps.md "awaiting independent review and integration" | Integrated with PR 175 |
| `setup --migrate`, methodology.toml, managed block | Removed at db47cf250 and 429ab06a0 |
| native-delegation, "use history-commands as a first real use" | Overtaken by the owner's plan and then by L11084 |

## 4. Retiring the plans

**native-delegation** can retire first. All eight steps are done. Before that:

- `grounding-area@harnesses` text in headless-runs.md points at `material/removal/probes/`. It already gives a history
  command that survives removal. Drop the path.
- Open an issue, or decide against, for two ideas held only there: warn when AGENTS.md nears the 32 KiB at which Codex
  cuts it (ours is 24,660 bytes), and where to save a report or a brief when the work has no plan.
- Keep the sentence that `partition` waits for evidence, in its design.
- engineering-knowledge/README.md sends readers to its two inventories. Replace that link first.

**engineering-knowledge** cannot retire yet. It must first give a home to the four items marked "no issue" above, and to
two smaller ones: near misses of a declaration (section 6) and the eight undeclared reliances of roots.md section 7. That list
partly names subjects the root stages have replaced, so recheck it. Then:

- Move migration-method.md and the "what misled us" part of migration-report.md into the handbook's recovery reference (item 7).
- `issue@query@record-queries-through-mcp` cites the plan. Redirect it.
- Keep the archive commands of its README in one place that stays. They are the only pointers to the exchange up to Q1447.

**record-migration** stays until the release. Three places outside docs/plans cite it and need a new target first:
`design-area@knowledge@methodological-knowledge` in guidance.md line 340, `issue@model@retiring-legacy-records`, and
the root issue on the target ask. Its "What comes after?" still makes the owner's test step 3 and says the
owner "is considering" step 1. Update both.

## 5. The upgrade, tried

Project made by a 0.12.0 program built from the tag: two components, a goal, a principle, two designs, a rejected entry, a tripwire,
an old issue, a spec, a take of the pool. It passed 0.12's `check`. The final tree is in `trial/p`, the start in `trial/fresh`.
The program 0.12 is `klarch-0.12` beside this file.

| Step | Result |
| --- | --- |
| Today's `check`, nothing changed | Stops at phase 2 with 5 findings. Goals, rejected, tripwires and issues are not mentioned until later phases. |
| `setup --handbook` before component descriptions | Refused, with a clear message |
| `setup --handbook --apply` with design still old | **Works.** The handbook, which teaches the new formats, is available before any conversion. It writes both ignore lines itself. |
| `generate` with the old .claude files left | Refused, 233 findings, as the changelog says |
| Deleting without staging | 51 findings "git lists this file". Only one entry says to stage. |
| `migration registers --apply` | Works |
| Plans, design, goals, principles, issues | Each message named the repair, except the plans message (item 6b) |
| `commits` on the single upgrade commit | Passes. A message citing a retired entry fails with a usable repair. |
| 0.12's `xtask` against today's crates, by path | Compiles unchanged. `klarch check` and `worktree list` run. |
| `[history] base` left in place | "unknown field `base`, there are no fields". The changelog explains it, the message does not. |

Not tried: a real publication from crates.io, Windows, an extension with its own checks, clearing the old pool with 0.12
(a reader did that for the pilot), a large record.

## 6. The changelogs

### Placement

- README.md line 76 tells an upgrader to read the **cli** notes. The warning about invented arguments is in **methodology**. In
  the generated root file it comes at line 302, after about 290 lines on format. Someone following the README never meets it.
- The handbook does not have the lesson either. Neither setup.md nor recovery.md mentions it. The plan's own table lists it as to write.
- The worked example of the new design format is in the checker README. crates.io shows CRATES-IO.md for that crate, which links to it on GitHub.

### Entries that describe something never released

| Entry | Why |
| --- | --- |
| query, "Design partitions follow the area map ... now appears after 'under' instead of 'subject'" | `partition` is new since 0.12, so nobody saw the old form |
| cli, "Repair ... identifiers before using `partition`" as a major migration | Same. It is a new feature. |
| check, "Inspect `Migration` for design subjects" | The type is new |
| model, "the retired `design-group`" | Never in 0.12 |

### Entries for crates users are told not to depend on

The interface page says check, model, query and transcript are internal, and .knowledge-architect/changelog.md says to
exclude internal crates. Their next-release sections hold 12 entries, nearly all on Rust types: 3 in check, 6 in model, 1 in query, 2 in transcript.
The two for transcript give the same argument-struct advice that 8671f5ae1 has just removed from cli. Two facts deserve to survive, in cli:
components and locations need a description, and an extension can read `Manifest::harnesses`.

### Contradictions and repetitions

- "Move design in the same commit as the version pin" and "in the first upgrade commit" against the plan to recommend a long branch, squashed
  at the end. Say that the *merged* commit has to hold it all.
- "Only missing internal design headings can wait" against entries where old issues and rejected and tripwire files may wait too. Both are true of
  different registers. The reader cannot tell.
- "Setup creates the map" of grounding. **Tried:** it does not. `init` does.
- The ignore lines are given in two entries, the removal of old files in two.
- setup.md, "Finish active operations before an incompatible state change", refers to the removed manager.

### Missing

| Change since 0.12 | Suggested entry |
| --- | --- |
| Component CLAUDE.md files, which 0.12 wrote with "contracts and traps", are no longer created or read by us | Move what they say to the README or design, then delete. The cli README hints at it. |
| Syntax of a declared premise | The entry names `relies-on` without showing it. Show ``- `relies-on` `design@<component>@<id>` ``. **Tried:** `- relies-on: ...` passes `check` and declares nothing. |
| `Manifest::required_documents`, `Model::frozen` and `Model::set_frozen` are gone from types we re-export | One line, if they count as interface. I know of no user. |
| `agent-skills` and `create` get no further version | One line saying where their code went |

I compared the help of every command, the manifest, the finding types, the public paths, and the source of gates, mutate and testing.
The Next release sections of gates, mutate and testing are rightly empty as far as I saw. I did not walk all 576 commits, so release.md's
own changelog review is still owed. The memory figure for `transcript list` was not checked against 0.12.

### The order a reader needs

1. **Read first.** Why old records and tests may be invented, and what to look for.
2. **With 0.12 still pinned.** Git 2.43 on every machine. Clear the pool. Run the old `check` to find edited files of ours. Save them.
3. **On a long branch.** Move the pin. Give components and locations a description. Move `[history] base`. Set or skip `legacy-records`, per item 1.
4. **`setup --handbook --apply`.** Now the handbook can teach the rest. Remove the old .claude files, CLAUDE.md and CLAUDE.local.md. Stage the deletions.
5. **What blocks `check` first.** Plans, then the design layout, then goals.
6. **What needs judgement.** Read rejected designs and tripwires, move their reasoning, then delete. Principles, assumptions, reliances, issues, grounding, custom registers.
7. **Finish.** `generate`, `check`, squash, `commits`.
8. **Scripts and habits.** Changed commands: `generate`, `worktree take`, `transcript list`, `commits`, `history`. Then the Rust notes for extensions. Then new features.

A heading per step at the top of the cli section would do it, with entries kept short under each.

## 7. Gaps

- No request was sent to crates.io. The state of placeholders is from main-today.md.
- Effort is not estimated. Item 3 is the largest by the number of crates it touches.
- Section 3's "12 or so of 18" follows an earlier grouping that I did not redo.
