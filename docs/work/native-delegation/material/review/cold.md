# Cold reading of docs/plans/native-delegation/README.md at d2f24a6da

Line numbers without a file are in the plan. I received the owner's own messages (copied by the
harness), the user's CLAUDE.md and AGENTS.md at startup. I saw no reply, reasoning or tool call of
the authoring session. The owner's messages already told me that all roles stay, that an MCP query
route is welcome and that the journal is disliked, so I cannot say a stranger would find those
points unaided. All three are in the plan.
I formed findings 1 to 7 from the plan, its material and the project. I opened the archived
discussion once afterwards, only for Q551 (finding 8).

## Can someone start?

| Step | Can I start with plan and project? | Where I had to stop or guess |
| --- | --- | --- |
| 1 | Partly | Goal removal contradicts line 16. The list of things to settle is incomplete. |
| 2 | No | Ownership, where definitions are installed, role ids, base of links, working conditions |
| 3 | Partly | Text the trial depends on is written in step 5. No pass criterion. |
| 4 | Yes for export. Interface is openly open. | |
| 5 | Yes, from the inventory | Depends on names and Q1459 |
| 6 | Mostly | Fate of [agents], of cited records and of saved local data |

## Defects in the plan

### 1. The proposed ownership rule reverses a standing decision that the plan does not mention
Lines 198-203 propose returning to v0.12's prefix rule (delete every file under the prefix that we
do not ship) and send the reader to the v0.12.0 argument only. The current record rejected that rule.
- design@create@setup-ownership: "A name in an old installer namespace is insufficient evidence of
  ownership. The project may have adapted an instruction or added a sibling file." "Only the owner
  can decide to discard unique work."
- design@check@installed-files-outside-the-walk: "The old installer went further and deleted anything
  under those names that it no longer shipped. A project could have adapted a file there or added one."
- principle@protect-project-work: if ownership is unclear, preserve and surface.
- crates/cli/tests/setup.rs `missing_entry_never_reactivates_installation` puts "Preserve my work." in
  .claude/agents/knowledge-architect-mine.md and asserts that `check --fix` leaves it.
Consequence: a contributor following the plan deletes adapted files on upgrade, breaks that test, and
may treat the test as obsolete. The owner is asked to accept "return to that rule" without hearing
why it was left. A rule based on the prefix may still be right. The plan has to answer this argument.

"It also clears the old agents out" is also incomplete. `setup --migrate` owns that job today, by
digest, for agents, skills and workflows. Two proposed names, spec-first-reviewer and
transcript-reviewer, are paths in its fingerprint list (crates/create/src/setup/fingerprints.rs).
Demonstrated: with a new file at .claude/agents/knowledge-architect-spec-first-reviewer.md,
`setup --migrate` stops with "inspect changed legacy file ... preserve local content before
migration". An adopter who generates before migrating is blocked by our own output.

### 2. Slimming relies on AGENTS.md reaching every reviewer. The plan states that without its conditions
Line 177 says "Yes" for Claude. Its source says otherwise:
- AGENTS.md is read when no CLAUDE.md or CLAUDE.local.md is in cwd or above
  (material/harness-capabilities.md section 2). The same section: "My probe sessions did NOT receive
  AGENTS.md", with a likely cause "I did not isolate". A clean probe is listed as "Free but not done".
- For Codex the plan gives the 32 KiB cut and draws no consequence. The project map and the method and
  reference catalogues are at the end of AGENTS.md, so they are what a cut removes. Here the file is
  23,922 bytes. thaum's CLAUDE.md alone is 36,078 bytes, and adoption moves project prose into the
  introduction (crates/cli/tests/setup.rs `handbook_adoption`). Inference: if thaum adopts
  without trimming, its Codex reviewers lose the map and catalogues without notice.
Today each role carries that context itself. This is the owner's most important requirement (complete
brief, Q1451), so the gap matters. The trial does not cover it: item 1 compares "what the agent
received with the generated definition", not with AGENTS.md, and only in this repository.

Slimming also reverses design@methodology@root-introduction ("Which parts should reach an assigned
reader?"), which says "Directing every worker to the whole root page and copying that page into every
role both expose them to the same problem": reviewers read instructions meant for a main session,
such as creating a feature worktree or arranging review. The inventory (section 4) names this subject.
The plan does not, and no replacement text tells a reviewer which parts of AGENTS.md are not theirs.

### 3. The order contradicts the plan's own rules
- Line 16: "Nothing is removed before that trial succeeds." Step 1 removes the two goals, the trial is
  step 3. If the trial fails, the project has withdrawn the commitments that the manager still serves.
  Two contributors would do different things here.
- Trial item 2 asks whether Codex passes `fork_turns: none` "when the method asks". Step 5 writes the
  method. Until then review.md tells the session to use `operation start`. The capability study adds
  that Codex's tool text says to omit agent_type unless explicitly asked, so the wording is the thing
  under test. It needs to exist before step 3.
- "Keep a working route to an independent review at every step": step 2 slims the published roles, and
  managed workers load the role from there with AGENTS.md disabled (CLAUDE_CODE_DISABLE_CLAUDE_MDS=1,
  project_doc_max_bytes=0). The worker prompt does say to open AGENTS.md if context is absent
  (crates/agents/src/lib.rs:131), so the route degrades rather than breaks. It becomes the
  "read it yourself" delivery that lines 147-160 reject. Say whether that is accepted during steps 2-6.
- Goal removal makes `check` fail with 6 findings (tried): crates/orchestration/docs/open-issues/
  orchestration-ownership.md:14-15, docs/plans/engineering-knowledge/investigation.md:1223-1224 and
  this plan:93, 96. Step 6 is where issues are revisited, so step 1 needs to include that issue.

### 4. Generated definitions: consequential choices that are neither made nor listed as open
See the paper trial below. Missing from "To design":
a. Which projects and harnesses get files. Always both directories, or according to `[agents] harness`?
   That table today enables managed workers, a missing table means Claude, and an empty list enables
   none (design@check@agents-table). The plan removes its only live consumer and never mentions it.
   One contributor deletes the table and writes both directories everywhere. Another keeps it as the
   selector, and existing projects with no table get no Codex files.
b. Does "names" mean the definitions only, or the role ids and pages too? Lines 189-191 say one text for
   every route and line 249 pairs "current role" with a new name. Role ids are targets for adopters'
   additions (references/handbook.md, "When changing an id, revisit links and additions that name it").
   Renaming them makes `assemble` fail with "unknown target" in such a project.
c. What relative links resolve against. The published roles link to `../methods/...`. The sentence that
   gives the base ("Resolve links from this file in the assigned checkout") belongs to the tail that
   slimming removes, and it is wrong for a copy in .claude/agents/.
d. Which checker treatment the files get. `classify` in crates/knowledge/model/src/edition.rs owns only
   AGENTS.md and the handbook. Tried: a slim investigator in .claude/agents/ gives 2 findings ("linked
   from a file that is not a navigation home"). The cold role passes only because it has no links.
   The TOML file is not looked at. The inventory (section 6, item 5) warns of this. The plan does not.
   Check comparison, staged comparison, `commits` and stale-file removal all follow from this choice.
e. Codex loads project agents only in a trusted project. Untrusted gives "unknown agent_type"
   (capability study section 1). An adopter would meet this first. It is absent from the plan.

### 5. The trial has no criterion for success
Removal of about 5,900 production lines depends on "succeeds". The plan gives four questions, no
number of runs, no judge and no consequence per item. If Codex passes `fork_turns: none` in one run of
three, is that success for a principle promised "on every supported harness"? If only the short reply
fails, does the design reopen? One launch per harness cannot support "Codex does this". Item 3
needs a deliberate fork, which item 1 does not produce. Say who decides, and what each failure means.
Item 1 also omits how to see what the agent received. On Codex the brief is encrypted in local
rollouts (line 362), so name a method. The study's local scripted server is free and showed request bodies.

### 6. "Settle" in step 1 covers two groups. At least five more proposals have no step or decider
Step 1 names "To design" and how binding the conditions are. Also unsettled and needed before step 2:
the names (Q1456 agrees to prefix and clarify, the table is "proposed"), the text of the reporting
instruction and its open points (what to do without a named directory), and the wording of the
principle. Needed later: `klarch partition`, the empty MCP server, the transcript interface.
"This needs the owner" appears only for bindingness (line 291). For the five items under "To design" a
contributor cannot tell which are theirs. Ownership and project-role prefixes affect adopters' files, so
they look like the owner's. Working conditions look like the contributor's.
Line 312 also asks to "Try the table on a few recent contributions and count before adopting it". No
step contains that, and step 5 adopts the table.

### 7. Removing crates leaves knowledge and data with no stated destination
- Outside the removed crates, the plans and the generated handbook, 28 lines cite their records
  (refs.txt beside this report). Some support parts that stay:
  transcript relies on grounding@harnesses@claude-worktree-transcript, worktree-pool relies on
  grounding@harnesses@claude-worktree-entry, methodology uses grounding@harnesses@worker-web-access and
  design@execution@conditional-launch. Step 6 speaks of issues only. "Remove ... records" read
  literally deletes findings about the harnesses that this plan now depends on more, not less. Neither
  plan nor inventory names a new home for harness grounding, or for this plan's capability study.
- Issues "describe native agents and still matter" (step 6). Which component receives them? The
  inventory marks two as native (hand-back while agents run, the hung stdin command).
- The 4,628 local journal entries and the operation reports in ignored state: keep, export or leave
  orphaned? Every reader of them goes away with the crates.
- The pool's `lease`, `release_take` and `worker_leases` lose their consumers (inventory section 1).
  "Keep" for worktree-pool does not say whether these go.
- .github/workflows/release.yml:44 and :90 list the crates to publish and CHANGELOG.md announces them
  under "Next release". Neither is in the plan. The changelog is in the inventory as a fact only.
  "Check crates.io for placeholders" has no pointer to release.md "A new crate's placeholder", which
  says what to do after removing such a crate.

### 8. The reviewed-revision choice omits what the owner already said
Lines 206-211 present "keep that or start the session in the worktree" as open and cite Q551 only for
a recollection. Q551 asked whether to default to the reviewed revision for reviewer guidance, and the
owner answered "yes". (Archive at 9f2fed3d1, .knowledge-architect/history/engineering-knowledge/
README.md, L43570.) A cold reader cannot tell that one side already has the owner's agreement. The
first option also restores reading the role by hand, which lines 147-160 say cannot be guaranteed.
That trade-off is the actual question and is not stated.
The inventory adds that managed runs took the role from the subject commit, so this protection is
lost too. The table at lines 52-59 lists what the manager gave us and does not include it.

## Passages two contributors would carry out differently

- Line 71 with 77 and `[agents]`: finding 4a.
- Line 134 "can see the implementer's conversation at the start stops". Is a compaction summary, a brief
  quoting the author's defence, or a scratch file listing visible at startup included? The working
  conditions of this very review had a clearer version (replies, reasoning or tool calls already in
  context. The owner's messages are acceptable). Use it.
- Line 186 "report a missing tool" and line 184 "no tool limits": v0.12.0 definitions had a `tools:`
  line. Omitting the field is the reading I would choose. Say so, since "nearest agent" invites copying.
- Line 278 to 287 conditions. "changes how code, tests or automation behave" makes correctness owed for
  every code change, and the general reviewer "never replaces" only transcript, cold and spec-first. For
  a small code fix, is correctness owed, or does general suffice? Lines 302 and 306-309 support both.
  Similarly every edit to an issue triggers project-record-reviewer.
- Line 57 "A pool slot taken at that commit". On Claude and Codex a native child starts in the parent's
  directory, not in the slot. The brief has to name the slot, and nobody releases it automatically.
  No text is proposed for either.

## Paper trial: one review role on each harness

Role: cold. Drafts: drafts/cold.md and drafts/cold.toml.

| Question | My answer | Settled by the plan? |
| --- | --- | --- |
| Source | bundle/cold.md, bundle/findings.md and the `[[role]]` row in bundle/methodology.toml, through `assemble` in crates/knowledge/methodology/src/handbook.rs. The worker_context tail is no longer appended. | Text yes. Generator location not stated, easy to find. |
| Size | 5,759 characters. The TOML is valid and needs no escaping for the roles I checked. Other roles run 3.2 to 12.4 KB, as the plan says. | Yes |
| Claude path | .claude/agents/knowledge-architect-cold-reader-reviewer.md with `name`, `description`, no `tools` | Name proposed |
| Codex path | .codex/agents/<same>.toml with `name`, `description`, `developer_instructions` | Field names only in material |
| Description | Rewritten from line 283. The catalogue row says "Use a document independently of its authors". | Open, stated. Whether the catalogue row changes too is not. |
| Working conditions | Guess. Rust says "You start in your scratch directory", which is false for a native child. I dropped it, the target directory and supplements, kept no shared Git changes, no push, no nested agents, finish commands. | Open, stated |
| Stop rule, reporting text | Lines 134 and 327-331. Shared fragment or per role? "Every role" suggests findings.md, but the investigator does not include it. | Partly |
| Committed? | I assume yes, like the handbook. | Not stated |
| How do I know it is right? | `generate` then `check` compares bytes, tests on both renderers, then the trial. | Only the trial is stated |

## Paper trial: removing one crate

Crate: local-state. Its consumers are execution, orchestration, journal and cli, and testing reaches it
through journal. The plan's order (last consumer first) is right and "check for one" has an answer
already in the inventory: none remains once the others go. I would remove orchestration, claude and
codex, then execution and agents, then journal with capture.rs and the six MCP tools, then local-state.
Edits: Cargo.toml members, crates/cli/Cargo.toml, knowledge-architect.toml components, release.yml,
docs/design/components.md, changelog, the cited records in refs.txt, then `cargo klarch generate`.
Success: `check`, the gates, and no match for the component names outside history. The incoming
citations make `check` a good detector. It will not detect lost grounding if someone repairs a citation
by deleting it. The guesses are those of finding 7. I did not perform the removal or build it.

## What held up

- The direction, the reasons and the owner's priority (complete role, no implementer conversation) are
  clear without the discussion. The status table separates agreed, proposed and open well at that level.
- Size figures (largest role 28,784 bytes, 16 KB shared, 3 to 12 KB specific) match the files.
- The names for "nearest" v0.12 agents exist at the tag.
- The warning that all six investigators had seen the owner's opening message is useful and honest.
- The Codex `fork_turns` limit is stated plainly and its consequence is in the trial.

## Risks and knowledge that could be lost

- Q1448-Q1458 rest on a local Claude session (c751a0e2). The capability study says such sessions are
  deleted after 30 days by default. material/ holds no saved exchange, and no step asks for one. The
  planning method asks for an archived selection or a link. Another machine cannot open it today.
- "Lower numbers belong to the conversation behind plan@plans@engineering-knowledge" (line 30) does not
  say where that is. It is in history at 9f2fed3d1, named only in material/history.md.
- History section 4 lists failures that would return with installed definitions, including four
  reviewers that ran on 0.9.0 text after a move to 0.10.0. The plan covers the worktree case only and
  not a session left open across `generate`. (The study says Claude watches the directory, which may
  settle it.)

## Choices I would have made differently (not defects)

- Leave the goal removal to the end of step 3.
- Run the free checks first: AGENTS.md in a clean Claude probe, a new Codex role file in a live session.
- Drop the general reviewer's row from a table of conditions, since its condition is of another kind.

## Coverage

Read in full: the plan, inventory, capability study, usage, plan method, review method, cold role,
setup-ownership, agent-configuration (check). History in large part, with long lines cut.
Not opened: the two engineering-knowledge reports. Not examined: whether either harness behaves as the
study says, crates.io, other machines' projects beyond the size of their CLAUDE.md, whether the crates
build after removal. Experiments ran in slot 1 and were reverted. Outputs: check0.txt, check-goals.txt,
check-def.txt, check-links.txt, refs.txt. No process is left running.
