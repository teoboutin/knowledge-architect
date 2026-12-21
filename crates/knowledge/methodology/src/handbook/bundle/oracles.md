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

%% See `design@methodology@testing-sensitivity`.
### Does the test check the value or the rule?

A sensor's data sheet gives a detection limit of 0.05 m³/s. The
report should display a measurement at or above the limit. Below it,
the report should say “below detection”. The catalogue still holds
the old limit of 0.10 m³/s. A test reads the configured limit, supplies
half that flow and expects “below detection”. It passes with either
setting. With the old limit it actually accepts suppressing a reading
of 0.05 m³/s, the first value the data sheet says to display.

| What could be wrong? | Independent check |
| --- | --- |
| The comparison excludes equality. | Supply a test sensor with a limit of 1 m³/s. Try 0.99 and 1. Expect a measurement only at 1. |
| The catalogue has the wrong limit. | Compare the stored value with the data sheet. |
| The report ignores the updated value. | Select the real catalogue entry. At 0.07 m³/s the new limit should produce a measurement and the old one would suppress it. |

The equality test can survive recalibration unchanged. The report check
can expose either an incorrect value or a failure to use it. If a
silent reversal matters enough to keep that check as a test, give
the expected value an independent source and revisit it when the
sensor is recalibrated.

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

%% See `design@methodology@testing-sensitivity`.
### When several scenarios detect the same fault

Try the client comparison above with three ways to lose sight of
an entity. Move behind a wall, let a light expire and load a saved
game that takes a visible entity out of sight. Use the same driver
to replay each sequence and the same oracle to compare views after each step.

Omitting a shared revocation can break all three tests. A defect in
restoring the lighting state might affect only the saved game. If
both views use the same faulty lighting state, they can even agree.
Try a saved example whose expected visibility you know independently.

A count of caught mutations describes the faults you tried. It cannot
tell you which uses you covered. When deciding whether to keep an
input, look at the circumstances it exercises, the cost of running
it and how easily someone could reproduce the failure without it.

## When targeted mutation helps

Introduce a realistic fault when constructing a bad result directly would
bypass the mechanism you want to test. For instance, omit a visibility
revocation. Would the client comparison notice? Use
`{{command}} mutate run --help` for one replacement or a patch. Paths and
commands for this entry point start at the Git worktree root.

If the mutation could prevent the runner from rebuilding, save a
working copy of the executable before starting. Check that you can
invoke it directly with `mutate restore --help`.

    {{command}} mutate run --file src/view.rs \
      --replace 'revoke(entity);' --with '/* omitted */' \
      --build 'cargo test -p simulation --lib --no-run' -- \
      cargo test -p simulation --lib view::tests::loses_visibility -- --exact

Adapt this example to the real code. Inspect the baseline and confirm
the selected test actually ran against the modified code. Read the failure.
A build error or unrelated failing test can make a command fail. The
tool's own successful exit means the run completed. Read the verdict
separately.

After interruption inspect the record. Run `{{command}} mutate restore`
from the same project root. If the launcher cannot rebuild the tool,
run the saved executable with `mutate restore` there.

### Did the experiment run?

For a Rust library test, try the selection on the original code first.
Adapt the package, file path and test name. In a workspace the file
might be crates/simulation/src/view.rs. For an integration test replace
`--lib` with `--test <target>` in both the build and test commands.

    cargo test -p simulation --lib -- --list
    cargo test -p simulation --lib view::tests::loses_visibility -- --exact

Copy the full test name from the list. Look for that name beside
`ok` in the second run. You can use the mutation tool's baseline
output for this check. With `--exact`, using just `loses_visibility`
can select zero tests and still exit successfully. In a workspace,
check the result for the binary containing the test.

Use the same selection after the mutation command's `--`. Check the
test output for the modified run too. If you cannot establish what ran,
resolve that uncertainty before interpreting a verdict. A reported
survivor with no tests selected tells you nothing about sensitivity.

### If the test still passes

Try the wider suite when another test could already protect this
behaviour. Distinguish what the selected test detects from what
the suite as a whole detects.

Widen the build probe along with the test command. For example,
pair `--build 'cargo test --no-run'` with `-- cargo test` from the
same directory. Match features and target options too. A library
unit test can compile while the ordinary library needed by an
integration test fails to build. With a narrow probe that failure
can read as `caught`. Identify the test and the assertion that
actually failed before concluding that another test caught the fault.

For a survivor, did the execution reach the change? Did it affect an
observable result? Could the oracle distinguish it? Does the distinction
matter to a real use? Improve the driver, observation or oracle according
to the answer. Sometimes no new test is warranted.
