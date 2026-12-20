# Designing test oracles

A test driver makes something happen. An **oracle** decides what would
count as a mistake. Begin with a failure you care about. How would a
user or a different implementation notice? Which observations would
distinguish the mistake from an allowed variation?

| Approach | Example |
| --- | --- |
| Prevent by construction | Build game states through legal play when that is all callers need. |
| Detect by observation | Compare the view a client receives incrementally with a fresh projection. |
| Exercise through testing | Vary the actions that change what each player can see. |

These approaches reinforce one another. Reconstructing a legal history
for an arbitrary snapshot could be far harder than playing forward.
Check whether accepting such snapshots is actually required.

## Find a comparison

Try a conserved quantity, two paths that should agree, a simpler reference
implementation, a specification example or a transformation whose effect
is predictable. A round trip tests agreement between writer and reader.
Both can share a wrong convention. Compare against an independently
authored example when interoperability matters.

For a game, deliver updates to a small client model. After each visibility
change compare the reconstructed view with a projection from authoritative
state. Include the action where a player loses sight of an entity. A final
comparison can miss transient disclosure. Compare just the observable
properties, allowing differences like irrelevant ordering. Test the
projection rules independently, particularly if both paths use them.

| Dimension | Ask about a passing check |
| --- | --- |
| Property | Which violations can it recognize? What could still be wrong? |
| Reach | Which states, inputs and implementations actually encounter it? |
| Independence | Which mistaken assumption or computation could affect both answers? |

For example, regenerating a handbook and comparing bytes detects staleness.
It cannot establish that the assembler preserved the intended meaning.
Inspect an independently chosen expected passage in a representative
edition and read the complete document for its effect on a reader.

## Make the check reusable

Locate a point where both observations should agree. At a public operation
boundary an inexpensive invariant can cover many callers. A component test
can check consistency across records. Rebuild an index from the underlying
observations in a slower test. Run a small trace through the actual consumer
interface to cover parsing, delivery and interpretation together.

Return enough information on disagreement to find the first divergent
step. Keep the inputs or seed, relevant versions, initial state and event
order. Reduce the sequence while preserving the failure. Run costly
comparisons on a selected population when needed and make the scope clear.
Use the same oracle on example cases and generated sequences. Challenge
it with a deliberate violation and a nearby legitimate case.

## When targeted mutation helps

Introduce a realistic fault when constructing a bad result directly would
bypass the mechanism you want to test. For instance, omit a visibility
revocation. Would the client comparison notice? Use
`cargo klarch mutate run --help` for one replacement or a patch. Paths and
commands for this entry point start at the Git worktree root.

    cargo klarch mutate run --file src/view.rs \
      --replace 'revoke(entity);' --with '/* omitted */' \
      --build 'cargo test --no-run' -- cargo test loses_visibility

Adapt this example to the real code. Inspect the baseline and confirm
the selected test actually ran against the modified code. Read the failure.
A build error or unrelated failing test can make a command fail. The
tool's own successful exit means the run completed. Read the verdict
separately. After interruption inspect the record and use
`cargo klarch mutate restore` from the same project root.

For a survivor, did the execution reach the change? Did it affect an
observable result? Could the oracle distinguish it? Does the distinction
matter to a real use? Improve the driver, observation or oracle according
to the answer. Sometimes no new test is warranted.
