%% The default shape and its force are `design@agent-skills@default-code-shape`, and the reading of
%% one responsibility `design@agent-skills@one-responsibility-read-as-one-reason-to-change`; test economy is
%% `design@agent-skills@test-economy`. One fragment, hosted by the development skill and the
%% code-shape reviewer, per `design@agent-skills@shared-text-fragment`.
**The default shape of the code a change writes or edits** holds five properties:

- **One responsibility per unit, read as one reason to change.** A function, a type or a module has
  two reasons to change when two concrete changes someone could plausibly ask for would each touch
  it independently, and the two are entangled in it. A finding of two reasons names both changes,
  shows that each touches the unit on its own, and shows the entanglement. "Does one thing", read
  literally, leads to code where everything is a function, and is not the test.
- **No fragmentation.** A split that buys nothing departs from the shape too: a function with one
  caller, no test of its own and a name that says no more than its body.
- **The logic pure, the side effects in a thin layer** that decides nothing a test of the logic
  should cover: input and output, the file system, the clock, the network, a process.
- **The logic tested without the side effects**, where the change adds or changes logic.
%% The integrated test's property is `principle@integrated-test-through-public-api`.
- **An integrated test drives the crate it tests through its public API, as a dependent would**,
  in a mock environment or not, whether the crate is in the consumer interface or internal. Where
  what it needs has an effect a dependent could see and it cannot observe it in what that API
  returns, the API hides it from dependents too, and the API is what is fixed; where what it would
  observe has no effect a dependent could see, the claim is a unit test's, and an integrated test is
  the wrong place for it. Code that no integrated test can reach and no dependent can observe is
  suspect: before removing any of it, read its record as `primer@intent-and-claims` says.

%% Only the lines a change writes are weighed: the shape weighed over the whole unit a change touches
%% would leave a one-line fix in a long function only a restructuring nobody asked for, or a
%% departure argued at the code with no argument for it.
**A departure is argued, where a review reports one.** In code the change writes, the writer
restructures it, or argues it in a comment at the code. In an existing unit the change edits, only
the lines the change writes are weighed; the rest of the unit is a lead, never an obligation.

**Every test the change adds names its claim**, whatever its kind: a test with no claim is cost with
no information. **A test of logic carries a recorded mutation**; for a test of another kind the
writer picks the evidence, and the table says what each form tells:

| test kind | what a mutation tells | the economy question |
| --- | --- | --- |
| pure logic | a recorded mutation, named | does it map to a claim |
| golden or snapshot | a mutation of the code that produces the output: it fails, which tells little | does another golden test already cover the same claim |
| heavy mocks | a mutation of the logic under test, never of the mock | a test that only checks a pass-through to the mock tests the side-effect layer, which needs no test of its own: that is usually the finding |
| integrated, through the public API | a mutation of the logic it drives | does it observe the claim in what the API returns, or reach for a private item |
| nondeterministic or external | none is reliable | the writer's judgement |

An integrated test also has the kind of what it exercises: an integrated test of logic owes the
recorded mutation of a test of logic, and the integrated row adds its economy question.
