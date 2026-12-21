# Instructions review: method occasions and the reference catalogue

**Reviewed:** staged index against `724c07024`. No unstaged changes were present.

**Verdict:** the narrower scopes are sound, and the reference descriptions match their chapters. I would fix findings 1–3 before committing. Finding 4 is a one-line correction. These are gaps in the text; I observed no agent failing because of them. Bundle paths are under `crates/knowledge/methodology/src/handbook/bundle/`.

## Findings

**1. The documentation exemption misses comments that run or become program output (ambiguity shown on real cases, most consequential).**
- `record.md` says a documentation edit can skip Implementation "even inside a source file", unless it changes "executable behaviour, including a test".
- **Doctest:** the example at `crates/cargo-reader/src/lib.rs:30` contains an `assert_eq!`. One reader sees an API comment, another sees a test. The first never reaches the advice on whether a test would catch a mistake.
- **Command help:** the `///` text on the clap types in `crates/cli/src/cli/worktree.rs` is user-facing help. It warns, for example, that release discards a slot's contents. "Documentation alone" fits the edit, but it changes what the program prints.
- This repository has a backstop, because its guide requires the full Rust checks for any Rust source change. Adopters get only "follow project standards".
- *Possible repair:* name both cases and make the test "does anything compile, run or display this text?" Rewording help could stay in Recording, with a check of the rendered output.

**2. Someone resolving an integration conflict loses the lead to the repair guidance (credible risk).**
- The old Implementation trigger named "failed checks or integration conflicts". The new one drops both, and Contribute now claims "resolving integration failures".
- Contribute has no link to Implementation, in either the shared page or this project's integration text.
- Implementation's repair section still says a conflict "can introduce a new design choice", and `design@methodology@repair-decisions` makes the same argument.
- **Scenario:** a rebase conflict combines two parsing policies. The reader opens Contribute, resolves it and reruns the gates, with no cue to the observation, explanation and repair questions. "Repairing code" in the catalogue may still catch some readers.
- `method-occasions` does not explain the removal, so it looks accidental.
- *Possible repair:* add a pointer in Contribute where conflicts and failed checks are resolved.

**3. The Author boundary leaves some assignments without a route and conflicts with older rationale (demonstrated in the text).**
- `author.md` sends every "individual assignment" to Investigation or Review. That works for a search or a review. A one-off implementation assignment fits neither, and the plan handoff guidance is not mentioned.
- `design@methodology@authoring-occasion` still says a reviewer judging a brief needs the authoring distinctions "even if the brief never enters a handbook file". The new subject reserves Author for instructions governing "future assignments". Neither cites or qualifies the other.
- *Possible repair:* route implementation handoffs to Planning. State in one of the two subjects whether evaluating a one-off brief still uses Author's criteria.

**4. The new transcript-review cue cites the wrong rationale (demonstrated, small).**
- The comment above "What did the owner understand?" in `design.md` cites `review-axes`, which covers choosing perspectives.
- The reasons for this passage are in `design@methodology@check-the-account-the-owner-received`: overstated claims, lost knowledge, and bounded parts with later reconciliation.
- An editor following the current citation could cut the "manageable portions" advice without finding its reason. The new `method-occasions` subject explains the placement and could be cited too.

**5. A project addition now misses part of its audience (minor).**
- `.knowledge-architect/handbook-src/additions/rust.md` is attached to Implementation. It says to check changes to "delivered guidance directly as well".
- Handbook prose edits no longer open that method. Recording's "check the published result" and the repository guide cover most of the loss here.
- Adopters with documentation rules attached to Implementation could lose them silently. That may deserve a migration note.

## Scenarios tried

| Scenario | Result |
| --- | --- |
| Correct a prose page | Works. Recording supplies reader, rendering and verification checks. Discovering a generator defect leads to Implementation. |
| Edit a doctest | Ambiguous, finding 1. |
| Change code and its API comment together | Works. Implementation keeps the comment and citation guidance. |
| Assign a one-off search or review | Works. Both methods teach the assignment, and Author no longer imposes a long read. |
| Assign one-off implementation | No route from Author, finding 3. |
| End a design discussion with records alone | Works. Design, Review and the catalogue agree, and the cue comes before implementation. |
| Review an unfinished experiment | Works. Review handles it without the integration procedure. |
| Prepare a finished branch | Works. Review points to Contribute, which still requires coverage of the final result. |
| Resolve a rebase conflict | Gap, finding 2. |

## What held up

- **Reference catalogue:** I compared the six rewritten descriptions with their chapters and found no unsupported claim. The oracle description works for someone who does not know the term. Architecture omits its file-format migration example, but Implementation links to it for that.
- **Durable rationale:** `method-occasions` explains the main choices without needing the plan. The gaps are the dropped conflict trigger and the tension in finding 3.
- **Delivery:** the catalogue edit is identical in all 11 published roles. The published method edits match their sources.
- **Repair guidance in Review:** documentation repairs still get the separation of problem, explanation and remedy.

## Coverage limits

- I read the instructions role, the authoring, recording, implementation, review and contribution methods, and the repository and Rust guides. I read the relevant parts of Design, Investigation and the cited subjects, but not Planning in full.
- I read the oracle and audit references in full. For the other four rewritten entries I used headings and substantial excerpts.
- The diff was visible before I tried the scenarios, so this is not an unaided newcomer's reading.
- I ran no gates, `cargo klarch check`, tests, paid workers or network calls, and edited no files. Citation resolution and regeneration are therefore not mechanically confirmed.
