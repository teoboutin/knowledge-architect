# General review of step 5 (7940725fb..3cd356adf)

## Assignment

Examined at 3cd356adf in pool slot 3. Questions:

1. Does it serve its users without breaking a promise, adopters included?
2. Can someone change the affected parts later without understanding everything around them?
3. Which conclusions elsewhere no longer hold? Managed operations and the journal still exist.

Code correctness and the wording of agent instructions belong to other readers.
I started fresh. The harness gave me the owner's personal CLAUDE.md, AGENTS.md
and one background line of unestablished author ("Q1477 I see some of them but
not all. I think the current show should be right"). I did not rely on it. If it
is the owner's, it answers part of
`issue@transcript@show-leaves-out-progress-messages`. A restart interrupted the
review. I reran the reads that were lost.

## Conclusion

The direction is sound, and nothing calls for a redesign. Finding 1 breaks a
route that still ships. Finding 2 limits what the new view can be trusted for.
Finding 3 lists records and shipped text that are now false. All have small repairs.

## Findings

### 1. A managed worker is now told two different places for its full report (defect, medium)

The published role now includes agent-conditions.md. Before this change it held
no reporting or working conditions: the correctness role at 7940725fb has no
occurrence of "report.md" or "scratch". Managed workers get the published role
verbatim (`committed_role`, crates/cli/src/cli/operation.rs:217), then the Rust
prompt (crates/agents/src/lib.rs:117-155).

| Subject | Role | Rust prompt |
| --- | --- | --- |
| Full report | `report.md` in scratch, with a short summary as the reply. "The caller needs this file even if your other instructions discourage writing reports." | "Keep the main findings in your reply." |
| Collected files | None named | Only `supplements/` in scratch |

Case: `operation start --role correctness`. A worker that follows its role
replies with a summary and writes scratch/report.md. Execution stores the reply
and `supplements/` (crates/execution/src/supervision/checkout.rs:149-183), so
`operation show` and the journal keep only the summary. The full report stays in
a scratch directory until someone prunes it. The role claims precedence over
other instructions, so the loss is likely.

The prompt also says "Use the role's project context and handbook catalogue. If
absent, consult ... AGENTS.md" (line 132). They are now always absent. The
fallback works, so this half is only stale.

Evidence: read in the code. I launched no paid worker, so how a model resolves
the conflict is not observed.
Possible repair: in the Rust prompt, say that the reply carries the complete
report, or name supplements/report.md, and that this replaces the role's
delivery section. Send readers to AGENTS.md directly. Accepting the defect until
step 7 is also possible. The plan should then say so, since steps 6 and 7 may
be later contributions and a release is allowed after step 5.

### 2. `--conversation` silently drops owner words given while refusing or answering a tool call (gap, medium to low)

The view keeps `owner-answer` because a list of names "would lose both, and
nothing in the output would say so" (`design@transcript@conversation-view`).
The same happens to two other exchanges that the reader labels `tool`:

- a plan presented through ExitPlanMode, which is the proposal itself
- the owner's text when refusing a tool call or a plan

I wrote a five-line Claude session with a plan, a refusal saying "keep the gaps"
and the agent's "Understood.". `transcript show abcdabcd --conversation` printed
"Plan the export", "Here is a plan." and "Understood.". The proposal and the
owner's words were gone, and no "left out" line appeared, because tool lines are
filtered before the count. `--tools` shows both. The fixture is under cfg/
beside this report.

Limits: I wrote the record from my knowledge of the format. A search of this
machine's Claude transcripts found no use of ExitPlanMode and no such refusal,
so this project has not lost anything this way. Plain `show` had the same gap
before. What is new is that Recording and Review now make this view the route
for saving a discussion and for checking what the owner agreed to. An adopter
who uses plan mode would meet it.
Possible repair: count omitted tool lines too, or record the limit in the
subject and tell a transcript reviewer to look at `--tools` around an agreement.
Labelling these texts as the owner's would be the complete answer. It could be an issue.

### 3. Statements that no longer hold (question 3)

Shipped to users:

- **Investigate**, bundle/investigate.md:57. "Use the project map in your role or
  AGENTS.md". No role holds the map. An investigator is its main reader.
- **crates/cli/README.md:388-390.** "Move context and standards that workers also
  need to project.md beside it. Inspect the root page and a generated role." The
  role no longer shows project.md. Setup and handbook.md were corrected, this was not.
- **crates/agents/src/lib.rs:132.** See finding 1.

Record:

- **delivering-instructions.md:382**, under
  "Knowing that a method exists is only the start". "The catalogue in a worker
  role can tell someone that a method exists." The catalogue is in AGENTS.md
  only. The argument survives with that word changed. This is in a file the change edited.
- **`former design launching-routes-say-so (cli)`.** "Adoption guidance explains the same
  costs". Setup lost "Preview assignments before a paid launch" along with the
  notes on authentication and the user service manager, and the managed sections
  that said a launch spends quota are gone. The command help and
  crates/cli/README.md still say it. Drop the sentence or point to the README.
- **The plan, "Order of work", lines 817-820.** "Published roles stay whole until
  the trial passes, because managed workers run with AGENTS.md disabled and read
  only the role." Step 5 did the opposite before the Codex trial, as agreed at
  Q1476. A reader who enters here gets the old rule and its reason. Say what
  replaced it, and that managed workers now depend on reading AGENTS.md.

Checked and still valid, or already assigned to a later step:
`assumption@main-session-coordination`, `design@knowledge-architect@work-coordination`
and the journal and execution components (step 6 or 7);
`design@knowledge-architect@supported-clients`;
`design@methodology@independent-judgement`;
`design@methodology@worker-lifetime-delivery`;
`issue@cli@transcript-tool-discovery`; `issue@methodology@startup-instructions-by-role`;
the root README, whose text on managed workers is still true;
introduction.txt and its fixtures, which reproduce an older edition.

### 4. A saved discussion mixes its own headings with those of the messages (minor)

The archive command writes raw message text, so headings inside replies become
headings of README.md. The export of one long Codex session had well over 100 such
level-one lines. Diagnostics are level-one headings too. The export of
c751a0e2 opened with "# files read" and nine "# cut by the harness" lines. The
method says to add a title at the top and does not mention these lines. The
labels `[L12 owner ...]` still show who speaks, so nothing is lost.
Option: tell the reader to remove or keep the lines above "# session".

## Questions 1 and 2, what withstood examination

- **Adopters.** A project role gets the frame, keeps its title first and keeps
  working links. Roles went from 20-30 KB to 6-16 KB, and AGENTS.md did not
  change. Both changelogs tell someone who hands a role to a worker without
  AGENTS.md what to do. The role says the same.
- **Techniques.** The diff of the role sources touches only sentences on
  context, the journal and operations. No reviewer technique was lost.
- **Replacement for the journal's export.** I ran the archive command on a
  Claude session and a Codex one. Both worked, redacted and ended with counts by
  kind. Questions put through a dialog keep their options beside the answer.
  The new route no longer refuses to overwrite, and no longer adds the
  "historical evidence only" notice itself. The method asks for that by hand.
- **Maintainability.** One frame now serves the page and the definitions, and
  they differ by one sentence on links. This removes the second assembly of
  project context. Renaming `[definition]` to `[frame]` matches the wider use,
  and a project cannot declare it. `in_conversation` puts the choice of lines in
  one place with its reason. A new injected kind is left out by default, and
  counted, so the reader is told.
- **The cost of slim roles** is recorded in `design@methodology@root-introduction`
  with what was given up.

`cargo klarch check` passes with no findings. The 24 methodology tests and the
7 transcript classification tests pass. `generate` leaves the tree unchanged.

## Not established

- No managed worker or native agent was launched.
- I did not run the whole gate suite or look for bugs in the Rust change.
- Codex delivery is untried, as the plan says.

## Knowledge at risk

The setup notes on local authentication and the systemd user manager now exist
only in crates/cli/README.md and the root README. That suffices until step 7.
