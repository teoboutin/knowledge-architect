# Apply lighter methods to this project `##lighter-methods`

Read the milestone `plan@plans@project-foundations` first. This slice is phase 0a, the
first guidance checkpoint after the structural opening for project foundations and agent operations.
It assumes three things. Both plans have merged. The Claude trial fixes were integrated
separately. The harvested [structural migration](../material/harvested/structural-migration/README.md) stands. The
revised goals, principles, assumptions and introductions of phase 0b follow it, and the
foundations migration is the first real work under the lighter methods. The register transition supplies the new goal level and plan layout.

## Builds

The procedures under reconsideration should not dictate how we reconsider them. This slice
changes what a contributor actually receives in this project. It leaves the later handbook,
execution and journal work to agent operations. Preserve five responsibilities throughout.
They are investigation before action, owner participation in consequential choices,
knowledge worth keeping, verification and independent scrutiny. Each activity text can then
offer techniques for meeting them and let the contributor choose according to the risks of
the work.

1. Rewrite the managed block in `path@methodology@src/introduction.txt`. State the shared
   responsibilities and a short reason for them. Route a task to its activity guidance
   through the pinned command. Present ground, review, record, resolve and verify as
   available operations. The block must not require anyone to open or maintain Work.
   Keep the marker shape and the single comparison that setup and checking share in
   `path@methodology@src/introduction.rs`. Update this checkout's AGENTS.md in the same
   commit. The checker compares the block to the template, so changing either one alone
   fails verification.
2. Keep project conditions discoverable on a fresh start. The `repository` addition in
   `path@agent-config@methodology.toml` delivers the repository guide, release routing
   and the publication boundary through session guidance. If the introduction stops
   requiring the session read at start, move these conditions into the project prose after
   the managed block, where setup preserves project bytes. A contributor must know that
   publication needs separate owner authorization before deciding whether to consult the
   release instructions.
3. Rewrite the orientation units in `OrientArgs::run` in `path@cli@src/cli/ground.rs` and
   the session guidance in `path@methodology@src/guidance/session.txt`. Today both tell the
   agent to open obligations with evidence and run verify. End the general duty to maintain
   Work, including manual obligations and dispositions. Keep authority, owner escalation,
   evidence handling, delegation, Git safety and the checkout exit. Name the checks a reader
   can run directly, namely `cargo klarch check`, `cargo klarch commits` and the project's
   gates. The MCP verify tool still requires a Work id, so readers who do not use Work need
   the direct commands.
4. Revise the main activity texts under `path@methodology@src/guidance/` that a fresh
   contributor reaches, at least design, bounded, planning, execution, development,
   recording, issues and review. Make binding responsibilities distinguishable from
   techniques. A record search is one way to investigate. The review operation is one way
   to obtain independent scrutiny. Dispatching an independent reader directly is another.
   Scale scrutiny to consequences. One independent reader checking the substance of an
   issue may cover an issue-only branch. Comparing a whole goal draft with the owner's
   original reasoning can replace a boundary report for each goal. Leave the in-depth
   redesign of each method, and the retirement of bounded work as a separate method, to
   phase 5.
5. Keep the internal contracts of each operation for whenever a contributor selects it.
   `Basis::axes` in `path@methodology@src/review.rs` still requires session evidence at
   merge and still always includes consistency, standing state and closing transcript
   review. Ground still stores its investigation in Work. Only the decision about when to
   use each operation changes.
6. Revise `path@agent-config@guide.md` and the `standards` addition. Keep review before
   merge, linear history, the pull request, CI and gates, and separate owner authority for
   publication. Point 4 of the guide's Git section should accept direct independent review
   as well as the review operation.
7. Update the decisions the transition changes. Candidates are
   `design@methodology@root-introduction`, `design@methodology@configured-workflow`,
   `design@methodology@review-axes`, `design@methodology@record-searched-before-the-work`,
   `design@methodology@transcript-review-last-before-merge` and
   `design@methodology@review-repair-appended-or-folded`. Record why an operation's
   requirements bind only once it runs. Keep these four sources of authority distinct.
   They are project requirements, shared instructions, operation contracts and mechanical
   integration checks.

## Claims

- The tests in `path@methodology@src/introduction.rs` still pass with the new block.
  `refuses_ambiguous_ownership` currently mutates the block by replacing `orient`. If that
  word disappears, the case stops changing the text and the test fails for the wrong
  reason. Mutate a word the new block contains. Update the matching assertion in
  `path@cli@tests/setup.rs` and the fixture AGENTS.md in the core test project.
- `path@check@src/check/agents.rs` reports the introduction finding when only the template
  or only this checkout's block changes, and reports nothing when both change together.
  Exercise an existing prefix followed by project prose, an edited block and duplicate
  markers.
- The existing review selector tests stay unchanged and pass. A merge basis with no session
  evidence still fails with "required transcript review lacks session evidence" when
  someone selects the review operation.
- Read the actual output a fresh contributor receives as the main role, including
  continuations and project additions. That output covers the root introduction, orient
  and guidance for every main activity. Nothing in it makes opening Work, grounding or
  the review operation a precondition for an ordinary change. The repository guide,
  release conditions and publication boundary remain reachable from the entry.
- Have an independent reader start from the actual entry instructions and trace two paths.
  The first is a small correction to an existing decision. The author must be able to run
  the relevant checks without a Work ledger, and a reader must be able to inspect the
  correction against its source. The second changes the meaning of a goal that many
  decisions depend on. The reader must be able to reuse an earlier investigation for
  unchanged questions, recheck changed premises and explore newly affected callers. Report
  anything that still forces a declaration or loses a necessary check.
- `cargo x gates` and `cargo klarch commits` pass over the branch range at this checkpoint.
  Save the initial diagnostics so later checkpoints can tell expected migration failures
  from new regressions.

## Fixtures

Use this checkout's own entry block, `path@agent-config@methodology.toml` and
`path@agent-config@guide.md`, with the previous block kept as a before copy for the
agent-text comparison. Use the core test project's AGENTS.md and the in-memory cases already
in `path@methodology@src/introduction.rs`. Mechanical tests need no authenticated harness.
For an optional smoke test on real work, the main session prepares a prompt for the owner to
send to a fresh session in its own checkout with the matching binary. The prompt names the
task, the checkout and the limits on publication and integration. It leaves out the
behaviour under investigation. No checkpoint requires such a trial.

## Audit subjects

Compare the delivered text with the decisions listed under Builds and with
`design@methodology@project-additions` and `design@methodology@instruction-admission`.
Check that a project addition still cannot be read as silently removing a shared duty,
since additions append to shared guidance and cannot suppress earlier text. Check the
guidance assembly in `path@methodology@src/guidance.rs` for role and continuation effects.
Judge the result by the phase's question. Can a new contributor find the responsibilities
and choose appropriate techniques without losing owner participation or verification?

## Fails alone on

A new introduction combined with unchanged session guidance still tells a fresh contributor
to open Work with evidence. A guide that still mandates the review operation makes an
issue-only branch fail its merge preview for lack of session evidence. A startup read
dropped before the repository addition has moved silently loses the release authorization
boundary. Each failure shows on a fresh checkout without any later phase.

## Premises that expire

- This introduction is interim. Handbook delivery replaces it with a map of
  responsibilities, activities and capabilities, removes mandatory orientation and session
  calls, and adds optional environment diagnosis.
- Setup recognizes only the exact current prefix, so an adopter with the previous block gets
  a request for investigation. Adopters receive nothing from this branch until release.
  The delivery work adds a preview that replaces a known old prefix without rewriting
  project text.
- Bounded work, the Work ledger, MCP verify's Work id and the review selector keep their
  current shape until the method redesign and the removal of obsolete Work interfaces.
- The shared Claude adapter affects ground, review and audit. Before relying on that path,
  recheck the trial fix for a worker reply discarded after a same-session system notice
  and its regression test.
- A separate merge of 0a to main becomes worth reconsidering if another line of work needs
  the lighter method on main, the change stands on its own and verification quality
  survives without the old procedural cost.
