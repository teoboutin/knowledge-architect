# Implement and verify a change

%% No heading for essential responsibilities here, per `design@methodology@configured-workflow`.
The techniques on this page are guidance. The essential responsibilities in
AGENTS.md and in the other methods you use still apply, and so does anything
that the project requires.

Establish what should change, what must keep working, the conditions
where those expectations hold and how users would notice a mistake.
Read the relevant decisions, callers and tests. [Investigate](handbook:methods/investigate.md)
disagreements before forcing one to match another. These questions help
choose the work. They need no written answer for every edit.

When changing code, keep the documentation a caller relies on
accurate. For a documentation-only edit, use
[Recording](handbook:methods/record.md).

| When you | See |
| --- | --- |
| Carry out a design or a plan | [Adapt the design to the real code](#adapt-the-design-to-the-real-code) |
| Write a script or a helper that someone may need again | [Will someone have to devise this operation again?](#will-someone-have-to-devise-this-operation-again) |
| Move or divide code | [What should a move preserve?](#what-should-a-move-preserve) |
| Add code to a file | [Adapt the design to the real code](#adapt-the-design-to-the-real-code), on whether it belongs there |
| Write a function that reads or runs something and decides what the result means | [Try separating responsibilities](handbook:methods/design.md#try-separating-responsibilities) |
| Write or restructure a function | [Make the operation easy to follow](#make-the-operation-easy-to-follow) |
| Change what others call or read | [Who relies on this interface?](#who-relies-on-this-interface) |
| Write a comment or cite a design | [Leave a route from the code to its reasons](#leave-a-route-from-the-code-to-its-reasons) |
| Remove a check that looks needless | [What might the next editor preserve by mistake?](#what-might-the-next-editor-preserve-by-mistake) and [What makes a failure unreachable?](#what-makes-a-failure-unreachable) |
| Remove something that nobody seems to use | [Nobody seems to use it. Should it go?](handbook:methods/design.md#nobody-seems-to-use-it-should-it-go) |
| Repair a finding, a failed check or a conflict | [What else could a repair change?](#what-else-could-a-repair-change) |
| Leave something unfinished | [What does unfinished code do today?](#what-does-unfinished-code-do-today) |
| Try something on a file, or want to undo it | [Can you go back after a trial?](#can-you-go-back-after-a-trial) |
| Write a test or judge one | [Choose verification for a purpose](#choose-verification-for-a-purpose) |
| Think of adding a check for something that could go wrong | [Which adverse conditions deserve support?](#which-adverse-conditions-deserve-support) |
| Have finished | [Before requesting review](#before-requesting-review) |

## Adapt the design to the real code

%% See `design@methodology@technical-understanding`.
Distinguish owner intent, the chosen design and its reasons, suggested
implementation and examples. Verify a snippet before relying on it.
Correct incidental details while preserving agreed properties. If
an example is the only place a flag appears, check the discussion and
caller expectations before changing its spelling. If the distinction
matters and the agreement remains unclear, ask the owner.

%% See `design@methodology@plan-handoff`.
When working from a [plan](handbook:methods/plan.md), compare the next
step with the interfaces and callers you actually find. A renamed
function may be easy to follow. A lookup that now returns several
matches can invalidate a conversion that assumes a unique target.
If someone else wrote the plan, first check
[what the owner has seen of it](handbook:methods/plan.md#what-does-the-next-step-depend-on).

Trace the consequences before choosing a workaround. Which other
conversions share the assumption?

With or without a plan, revisit the affected choice in
[design](handbook:methods/design.md) if a premise fails or materially
different solutions emerge. Keep independent work moving.

%% See `design@methodology@record-searched-before-the-work`.
When adapting an example or resolving a conflict, look for a choice
the design never had to address. For instance, using a library default
might silently decide what happens to malformed input. Check what
callers expect before adopting it.

%% See `design@methodology@grounds-for-a-choice`.
When implementation leaves you a consequential choice, check the
reason for your preference against evidence and a plausible alternative.
Bring it to the owner while they can still shape it, unless they left such
choices to you.
[Preserve](handbook:methods/record.md) what actually informed the choice
and what remains uncertain. A rationale supplied afterwards can make
an unexamined choice look settled.

%% See `habit@agents@extends-the-file-at-hand` and `design@methodology@module-split-guidelines`. This is about new code, and splitting what exists is decided in design.
Before you add code to a file, ask whether someone who looks for it would open that file. Agents tend to
extend the file they have open, even with something that hardly belongs there. Look for a module that already has
the responsibility of what you add. If there is none, consider a new one. [What suggests a split](handbook:methods/design.md#would-a-module-split-help-with-the-change)
helps to tell.

%% See `design@methodology@module-split-guidelines`.
Follow agreed structural preparation. If the change reveals new coupling,
decide whether to separate responsibilities, consolidate scattered logic
or change an interface. Keep substantial preparation independently
reviewable. Say what should remain equivalent and how to check. Preserve
worthwhile deferred improvements with the reason and what affects timing.

## Will someone have to devise this operation again?

%% See `design@methodology@improvement-opportunities`.
When you assemble a script or work through a tricky sequence of
commands, look for an existing project tool that could do the job.
What did you have to learn to get it right? If the next contributor
would have to discover the same edge cases, consider preserving the
operation and its tests in a tool.

| Who would repeat it? | Where it belongs |
| --- | --- |
| Contributors to this project only | Its maintenance commands. In a Rust workspace, look for an xtask crate. |
| Contributors to any project, or whoever uses knowledge-architect | Perhaps the tools of knowledge-architect. Tell the owner, who can suggest it to its developers. |
| People who use what this project makes | The tools it offers them. Propose it to the owner, who decides what the project offers. See [what callers have to build](handbook:methods/design.md#what-will-callers-have-to-build-for-themselves). |

The last kind is easy to miss, since you do not feel the repetition yourself. You might
convert a file by hand to test an importer, and every laboratory would have to do
the same each week. Notice such tasks when your work brings you to them. You need not search for them.

### Is it worth a tool?

Most repeated commands do not deserve one. A tool that only calls another one saves a few words. Its readers
already know `git commit`, and would have to learn yours from documentation first. Look for logic
that someone would have to rebuild.

| Question | What favours a tool |
| --- | --- |
| What happens if someone rebuilds it and gets it wrong? | Something is lost, and above all nobody notices. For instance, a script that adds up measurements skips the files it cannot read and still prints a total. |
| How much work is it to rebuild? | Each contributor would spend real time on it, or need several attempts. |
| Can it get better? | A case that one person meets can be handled for everyone after them. This alone is not enough, since almost any tool can improve. |

Weigh that against the cost of maintaining the tool and of documenting it. A tool helps only those who learn that it exists, and agents learn that in each
session by reading. If the operation is short and its failure is plain to see, a sentence that shows the
command can be enough. If the opportunity is worth pursuing
outside this change, [record an issue](handbook:methods/record.md)
with the use case and what you learned.

## What should a move preserve?

A build can catch a caller that lost access. It can stay green when
another caller gains access to an operation it should never use.

| Concern | What to compare before and after the move |
| --- | --- |
| Behaviour | Try the same successful and failing operations. Compare results and effects, including state left after failure. |
| Reach | Which callers can now invoke a helper or bypass a check? Examine the enclosing modules and re-exports as well as visibility markers. |
| Tests | Which tests list a directory, or skip a check when a file is absent? After the move one can pass with nothing left to check. |
| Interface | Try the supported paths and contracts from a caller's side. Would an existing client have to change? |

Strongly prefer preserving reach during a move. If a new caller needs
access, decide what it should be able to do. Try a narrower operation
before exposing the underlying helper. Explain consequential changes
where a future editor will need the reason. Before you move code to another module, read the
[example of a parser](handbook:references/architecture.md#example--moving-a-rust-parser). It shows how a move can let new callers bypass a check.

## Make the operation easy to follow

%% See `design@methodology@function-boundaries`.
Read the body of a function as an explanation of what it does.
Can you follow the main operation without switching repeatedly
between the purpose of a step and the mechanics of carrying it out?
Try naming the step at the same level of detail as its neighbours.
If you cannot, the [report example](handbook:references/architecture.md#at-what-level-should-the-caller-describe-the-work) shows how to choose the level.

### Which decisions are entangled?

Imagine two changes that should be independent. Trace each one
through the function. What must you understand about one decision
to change the other?

A coordinator may need editing for both changes because it passes
the result of one operation to another. Check where each decision
is made. If changing how a measurement is classified requires
finding the same rule in several renderers, decide once what the
reading means and pass that result to each renderer.

### Try extracting an operation, then putting it back

| Experiment | What would improve the code? |
| --- | --- |
| Give the operation a name and describe what its caller can rely on. | A reader can reason about the caller without reconstructing the calculation. |
| Try a difficult input on the operation alone. | A decision becomes testable without setting up unrelated state. |
| Inline the helper in thought. | If the body is as clear as the name and the reader can now see an invariant in one place, consider keeping it together. |

Even one caller can benefit from a name that explains why a small
calculation matters. A helper that just forwards its arguments may
force readers to follow another call to learn the same thing.

### Should these callers share an implementation?

Suppose a sensor cannot detect flows below 0.1 and a plot suppresses
noise below 0.1. Both use the same comparison. Now replace the sensor
with a more sensitive one. Should the plot change? Try changing the
plot for a presentation. Should that change which measurements the
archive treats as below the detection limit?

Share the rule when the answers must stay consistent. For example,
if the plot marks readings the archive classified as below detection,
give it that classification. When the two thresholds serve independent
purposes, give each its own name and let them vary independently.
They can still use the same unit conversion.

Where would you maintain the shared rule? Check which callers would
gain a dependency. If the code must stay in separate packages, try
using common examples to detect disagreement between implementations.

%% See `design@methodology@consumer-interface-argued-from-goals`.
## Who relies on this interface?

Suppose a helper becomes public so a second crate can call it.
Before preserving the old signature or removing it, separate four
questions. Try them on commands and file formats too.

| Concept | Question | Where to look |
| --- | --- | --- |
| Visibility | Who can reach it? | Follow imports, re-exports and examples through the paths available to consumers. |
| Intended audience | Who is it for? | Compare the project goals, published documentation and actual callers. |
| Compatibility | What must keep working, and for how long? | Check the project's versioning policy, promises about behaviour and support for stored data. |
| Migration responsibility | Who can update each side, and when? | Identify who controls callers, deployments and existing files. Can they change together? |

A search of the workspace can miss external callers. A project may
promise compatibility for every public item. Check that policy even
if the only callers you find are internal. If callers outside the workspace
could depend on it, the [example across crates](handbook:references/architecture.md#example--an-interface-across-rust-crates) shows a Rust re-export
and two different decisions about supporting old files.

### Which version will people upgrade from?

Compare the proposed result with the last released version when
assessing migration and writing the changelog. Check earlier supported
versions too. Look for actual deployments of unreleased builds and
commitments made before release.

Suppose a format changed twice between releases, from A to B to C.
A comparison with the previous commit might suggest writing a B reader
and miss the people still using A. Try a file produced by the released
writer. If B existed only in disposable experiments and nobody relies
on it, leave it out of the upgrade instructions. For a first release,
check what early users already have.

Use the actual commitment to choose a response. Preserve access for
the promised period. If a break is permitted, a diagnostic that
identifies the old format and instructions for migrating the files
may suffice. Try the migration on a copy. Bring potential data loss
or an unclear promise to the owner before committing to that route.

### Who can change together?

%% See `habit@agents@keeps-compatibility-for-nobody`. Keep the adapter, which a flat rule against old forms once excluded.
Normally update an internal helper and its callers together, and remove the
old form in the same change. Before you keep an alias, a second version of a
function or a fallback, name who still needs it or the promise that covers it.
If there is neither, remove the old form. If two
subsystems must migrate independently, a temporary adapter can let
one switch first. Explain who still needs it and what will let you
remove it. Check the last caller and any stored data before retiring it.

### Could someone use the operation from its documentation?

Try writing a caller without looking at the implementation. What
inputs can it supply? Which state changes can it rely on? Where
could the operation fail or panic? After failure, what remains usable?

For instance, an import can return an error after writing some rows.
Could a caller safely retry the same file? Explain the behaviour the
caller needs to handle, then check it against an actual failure.
Use these questions to find gaps. A short contract can answer several
at once.

%% See `design@methodology@code-change-reads-its-record`.
## Leave a route from the code to its reasons

Look for places where someone could simplify away behaviour the
project needs. Explain the local danger beside the code. If a design
subject explains the wider constraint, cite it there. Keep the contract
a caller needs in the API documentation.

For example, suppose an importer checks for an empty field before
parsing a number. The parser already rejects an empty field. Why keep
the check? Give the next editor the distinction the parser would
erase. Substitute the component anchor and design subject identifier
in this Rust example, keeping the backticks.

```rust
// An empty field means no reading. Letting the parser reject it
// would count a gap as corrupt data. See `design@<component>@<id>`.
```

When you write a comment, or your change makes one outdated, ask
[what a reader will learn from it](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement).

A test for the distinction can cite that same subject. Someone changing
the policy can then find the test even if it lives in another component.
The built-in scan covers Markdown, Rust, and the comments of TOML and YAML files, subject to project
exclusions. So a comment in `Cargo.toml` or a CI workflow can cite a design too.
A comment in a shell script gives its reader a lead, and reverse lookup
lists it. No check notices when its target is renamed.

Cite the issue that explains a workaround. When resolving it, check
which cases still need the workaround before removing either the code
or its explanation.

Ask what an editor would miss using ordinary code navigation. A list
of references on every caller can obscure the one that treats a missing
reading differently. Look especially for a caller making a consequential
choice on a result whose meaning is easy to mistake.

See [recording](handbook:methods/record.md) for choosing what to cite.

### Where should the explanation live?

| Reader's question | Likely home |
| --- | --- |
| What does this operation do? | Names, types and structure, with a comment for what a reader could still miss |
| What must a caller know? | API documentation |
| Why does this mechanism work? | Nearby explanation |
| Why was it chosen? | Local explanation or shared design record |
| Which project-wide constraints matter? | Goals, principles and assumptions |
| How did it evolve? | History, with a comment where an earlier attempt failed for a reason worth knowing |

## What else could a repair change?

%% See `design@methodology@repair-decisions`.
A review finding, a failed check or a conflict while integrating
changes can introduce a new design choice. Even a small correction
can do this. Start by separating three questions.

| Question | Example |
| --- | --- |
| Observation · What happened? | The checker accepts an installed file, but the installer rewrites it. Can you reproduce both results on the same bytes? |
| Explanation · Why did it happen? | Perhaps the checker ignores differences in line endings. Start with identical files. Does the installer always write? Then vary just the line endings and compare both commands again. |
| Proposed repair · What would the change do? | Someone suggests normalising every file before comparison. Which differences should each command preserve or report? |

Follow the change to the people and programs that rely on the result.
Try a real local edit alongside the line ending difference. Can a
contributor still tell whether the installer will overwrite their work?

| What you discover | How to proceed |
| --- | --- |
| The message names the wrong file. The installer chose the right one. | Correct the message. Check the reported path against the file actually written. |
| The checker deliberately tolerates checkout conversions. An explicit installation promises exact bytes. | Preserve the difference. Explain the two promises where readers could confuse them. |
| The documented policy requires both commands to treat line endings alike. | Repair the comparison and exercise both callers with equivalent files and with a real edit. |
| Two plausible policies differ on which local edits the installer may replace. | Return to [design](handbook:methods/design.md) to settle what the project promises to preserve. |
| Each new use requires another exception to the overwrite rule. | Reconsider the feature with the owner. Could a simpler installation procedure avoid those exceptions? |
| You find a separate defect in another installer. | [Record](handbook:methods/record.md) how to reproduce it. Establish whether the current repair depends on solving it. |

Check the reported failure again and try other inputs that pass
through the changed code. Ask which conclusions from earlier
[review](handbook:methods/review.md) still hold. A new search for
files can affect commands that never showed the original symptom.

## What does unfinished code do today?

%% See `design@methodology@unfinished-behaviour`.
When considering a placeholder or temporary restriction, follow it
to someone who can observe it. What can they already do or establish?
What might they mistakenly believe?

| Situation | What to try |
| --- | --- |
| Unimplemented intention | If nobody needs a proposed command yet, keep the idea in a plan or [issue](handbook:methods/record.md) if worth pursuing. Record an agreed design with its [implementation gap](handbook:methods/record.md#when-the-design-runs-ahead-of-the-software) marked. What would registering a command that always refuses accomplish today? |
| Established structure | If stage order already matters, make it observable and check the order. |
| Transitional mechanism | Try the adapter with the consumer that still needs it. Check what would allow removal. |
| Protective behaviour | If a scan skips unreadable files, let callers distinguish a partial inventory from a complete one. Refuse an operation that needs a complete inventory when you cannot supply it. |

Check the promises in API documentation, command help and examples.
If a converter skips tables, correct a claim that it converts every
document. Explain what happens to tables today.

### What can a test show of unfinished code?

Suppose a game engine must run three stages in a fixed order.
The middle stage has no effects yet. An internal trace can show
that the engine reached it between the other two. Try swapping
two stages. Would the order test catch the mistake?

Now look at the same run through the player's event log. Reporting
that an effect expired just because the engine reached the expiry
stage would describe something that never happened. Try a turn with
nothing due to expire. The log should stay silent about expiry in
that case even after the stage gains behaviour.

### What might the next editor preserve by mistake?

A refusal added solely to mark unfinished work can look like a
guarantee. A later editor may keep it even after implementing the
missing behaviour. For a necessary guard, explain the risk it prevents.
If someone editing the code could mistake a temporary restriction for
a lasting rule, leave a nearby comment explaining when to revisit it.

If you inherit an unexplained refusal, look at callers, the design
record and the change that introduced it. Was it protecting someone
or simply marking unfinished work? Try the case it refused. If the
guard addressed a real risk, check that the replacement handles it
before removing the guard.

%% See `design@knowledge-architect@git-typed-by-hand`. The table keeps "your own draft" so that nobody reads this as a ban on discarding.
## Can you go back after a trial?

Suppose you change a line to see whether a test notices, then restore the file
with `git checkout`. An edit you made an hour ago in the same file goes with it, and no
command asked.

- **Commit before you try something on a file.** Then undoing the trial brings you back to your
  own work. For a mutation, [`mutate run`](handbook:references/oracles.md#when-targeted-mutation-helps) restores the
  text itself.
- **Look before a Git command that discards.** `git checkout`, `git restore` and `git reset` on a path,
  `git reset --hard`, `git clean` and `git rm -f` ask nothing. Run `git status` and `git diff HEAD -- <path>` first.
  Without `HEAD`, the diff leaves out what you have staged. Neither shows ignored files, which `git clean -x` deletes.
  `git clean -n` with the same options lists what would go.

| You see | Do |
| --- | --- |
| Your own draft, and you want it gone | Go on |
| Other work of your own | Commit it first |
| Edits you did not make | Leave them where they are, and ask. Another session may be working there. |

If edits are lost all the same, look in the transcript of the session before you write them again. `{{command}} transcript show SESSION --tools --full` prints
the edits an agent made and the scripts it ran, and `--subagents` adds those of the agents it launched. It has nothing that was done outside the session, and a harness deletes
old transcripts.

Leave `git stash` alone when several worktrees are in use. They share it, and another
session can take your entry.

## Choose verification for a purpose

%% See `design@methodology@choosing-verification`.
### What would a future edit put at risk?

Start with a mistake that matters under the conditions the project
supports. Who would notice it, and how? Consider whether the design
can rule it out by construction. Look at what existing checks would
already catch.

- **What would settle today's question?** Follow the change to the
  result someone uses. If you change a configured value, check it
  against its source and trace the decisions that use it.
- **What deserves lasting protection?** Imagine the next contributor
  changing the implementation without remembering today's discussion.
  Which mistakes should a test expose? Which details should remain
  free to change?

If you deliberately change observable behaviour and every existing
test still passes, ask what those tests would notice. A test can
correctly check a rule for any configured value and accept a mistake
in the value itself. [Does the test check the value or the rule?](handbook:references/oracles.md#does-the-test-check-the-value-or-the-rule)
says how to check each independently.

### Where could a test observe the mistake?

Exercise the interface an intended consumer can actually use. Follow
the operation far enough to observe the consequence they care about.
A test that calls a helper directly can miss a caller passing it the
wrong input.

If two internal cases produce the same public result, ask why the
distinction matters. Test it directly inside the component when it
protects an invariant the public result cannot reveal.

Before widening an interface for a test, identify who else needs
that information and why. Would those callers benefit from the same
distinction, or would they have to learn an implementation detail
you want to keep free to change?

### Could the test pass with the mistake present?

Suppose a file format specifies that the high byte of a two-byte
integer comes first. You write a value and read it back successfully.
Could another program still misread the file?

| Concept | Question | Try it on this test |
| --- | --- | --- |
| Driver | What exercises the behaviour? | Write the value 258. Its bytes differ, so reversing them can change the result. |
| Observation | What do we examine? | Inspect the bytes delivered to the other program. Reading only the decoded value hides their order. |
| Oracle | How do we recognise a mistake? | Expect hexadecimal bytes 01 then 02, as required by the format. |
| Independence | Which error could affect both answers? | A writer and reader using the same wrong byte order can agree. Derive the expected bytes directly from the specification. |

When a reported defect escaped a passing suite, use the same questions
in reverse. Did any test exercise the failing situation? If so, why
did it accept the result? Adding the reported input alone can leave
the original blind spot intact.

%% See `habit@agents@trusts-a-test-by-one-fault`. An offer to someone who doubts the test would reach nobody, so this names what they can see.
If the expected value of a test comes from the code under test, or the test only reads back what that code wrote, read
[Find a comparison](handbook:references/oracles.md#find-a-comparison) before you rely on it. That it catches the one fault you thought of says little about others.

When adding a test, check that it reaches the relevant path and
would fail for the intended reason. Following the input through to
the assertion can be enough. You can also try a known bad result.
If you still doubt whether the test would notice a mistake inside
the implementation, try introducing that mistake temporarily.
This is **targeted mutation**. Before your first one in this session, read
[how to run and judge it](handbook:references/oracles.md#when-targeted-mutation-helps). A mutation that never reached the
intended test looks like a result.

%% See `design@methodology@reasoning-behind-tests`.
If nearby tests describe exact mutations, ask what the next maintainer
would need after a refactor. Explain any subtle reason the test exposes
the fault. Keep a recipe when someone will need to repeat the experiment.

Before mutating a build input, ask whether the experiment can
change the tool running it or leave the original setting in effect.

- If a test reads a configuration file directly, try a sample with the
  setting omitted. If you need to know what the build actually uses,
  check for inherited settings. Cargo can read a removed setting from
  an enclosing checkout. Try the build outside that directory tree.
- If the runner itself builds from the source you plan to mutate,
  check how you would restore the file after an interruption if the
  tool could no longer build. Keep a working executable available.

If the test still passes, investigate before adding another test.
Did the intended test run? Did the change affect anything a caller
relies on? Another test may already catch it. Several useful scenarios
can detect the same fault. Keep inputs for the situations they exercise
even when you cannot name a mutation unique to each one.

If you cannot tell, [test oracles](handbook:references/oracles.md) helps you to find a comparison, reuse a check
across scenarios and interpret the result.

%% See `design@methodology@testing-sensitivity` for the parser case.
### What makes a failure unreachable?

Suppose a command rejects invalid names before calling a library.
Removing the library's own check leaves the command tests passing.
What would make it safe to remove that check?

| Explanation | What to investigate |
| --- | --- |
| The type can hold only valid names. | Check construction routes, including deserialisation. Can any of them bypass validation? |
| The command rejects invalid names. | Look for other entry points. Could another program call the library directly? |
| All current callers supply valid names. | Check what the library promises future callers. Who must validate the input? |

If the library promises to reject bad names independently, exercise
it directly. If construction already guarantees validity, check the
conversions responsible for that guarantee. A passing command test
alone cannot tell you which boundary needs protection.

%% See `design@methodology@test-resources`.
### Could this test affect another run?

Imagine two copies of the test running at once. Could one read the
other's output or remove a file the other still needs? Give each run
its own temporary resources where possible. If tests must share a
resource, work out who coordinates access and restores its state.

Follow a failed assertion through cleanup. A final line that removes
a directory may never run. Use the test framework's teardown or a
guard that stays alive until the last user has finished. Include
child processes and open files when identifying that last use.

What could remain if the process is killed before cleanup runs?
Check whether a later run could mistake leftovers for fresh results
or repeated failures could exhaust shared space. Before removing
leftovers, establish that they belong to the test and nobody still
needs them.

%% See `design@methodology@adverse-conditions`.
## Which adverse conditions deserve support?

Suppose an import fails on a malformed configuration. Before adding
a recovery path or dismissing the problem, separate three questions.

| Question | What to investigate |
| --- | --- |
| Can this happen? | Trace where the file comes from. Could an interrupted save leave a partial file during ordinary use? |
| What must still hold? | Check the project's promises and applicable standards. Who could lose what? Follow the failure through cleanup and the next attempt. |
| Is the capability worth providing on these terms? | Find out who needs automatic recovery. Could someone choose a known good copy instead? What would they lose? |

### Which guarantees apply here?

Separate how often a case arises from what the project owes the caller.
Several guarantees can apply to the same input.

When the boundary is unclear, start with ordinary use, including
interruptions, mistakes and unusual valid inputs. Trace a credible
route to the failure or identify a guarantee that always applies.
A hypothetical alone leaves the case for changing the code open.

| Situation | How to judge it |
| --- | --- |
| Unusual but supported input | Trace it through the operation. Does the promised behaviour hold even at the edge of the supported range? |
| Unsupported condition | Check the consequences of failure. Could ordinary use reach this condition? If so, reconsider the boundary. |
| Guarantee independent of intended use | Try to violate it through an unexpected sequence of calls. For instance, safe callers of a Rust API must be unable to trigger undefined behaviour through that API. |

A project may decline to read a malformed file and still owe the user
preservation of the last valid configuration. Try the failing import
with existing work present. Distinguish disposable state from data
entrusted to the program. Check what any underlying tools guarantee
and what the project promises beyond that.

### Choose a response

Several responses can apply to the same failure. Try each promising
response against other commitments. For example, would a stricter
check reject files the project promises users they can still open?

| Response | When it helps | Example |
| --- | --- | --- |
| Support | The situation belongs to intended use. | Read a documented older format. |
| Recover | You can establish a trustworthy way forward. | Offer to restore a verified backup and explain which edits would be lost. |
| Refuse | You can recognise the condition and continuing would put a guarantee at risk. | Reject an incomplete import before replacing the active configuration. |
| Accept a limitation | The project accepts the consequences under the stated conditions. | Let an interrupted preview lose its disposable cache. |
| Remove the capability | Another route serves the actual need at a more acceptable cost. | Drop automatic repair if users can reliably regenerate the file from its source. |

Public visibility alone tells you little about the threats a project
must address. Check who can supply inputs and what authority the
operation exercises. Bring a consequential tradeoff or a doubtful
commitment back to [design](handbook:methods/design.md) with the owner.
Keep existing commitments in force until they change.

### When each repair uncovers another exception

Suppose a game promises to reject invalid saved games. A reviewer
finds a position that passes every check but could never arise in
play. What would it take to fulfil the promise?

| Guarantee | What would establish it? |
| --- | --- |
| Parseability | The loader can decode the file. |
| Internal consistency | The decoded fields satisfy the required relationships, such as no two pieces sharing a square in a game that forbids stacking. |
| Reachability | Some sequence of legal moves from a permitted starting position produces this state. |

Checking another relationship can rule out the reported position
while leaving the reachability question open. Ask what the next
check would establish and how much of the game it would have to
reconstruct. Would every new rule require changes to both play and
validation?

Find out who needs to load arbitrary positions. If players only need
to resume their own games, replaying recorded moves could establish
reachability by construction. Can you reproduce the same game?
Consider recording random outcomes. A rules update could make an
old move illegal or change its result. Must earlier saves still work?

Check whether anyone needs to import positions without a move history.
Show the owner which uses each alternative preserves before proposing
a narrower promise.

## Before requesting review

Run applicable project checks before [independent review](handbook:methods/review.md).
Explain residual uncertainty, including what could not run, and verify
repairs. The implementer owns mechanical verification.

## Present the changes for a reader

Preserve progress as you work, and commit code and records separately. Shape the proposed history around what
a reviewer or later investigator needs to understand. For example, put
a regression test beside its fix when reading them together explains the
defect. Put equivalence checks before a refactor when running them on the
original helps establish what must survive.

[Contribute](handbook:methods/contribute.md#prepare-a-history-others-can-follow) describes the final
shape of the branch. Prefer commits that build, which help someone who looks for the origin of a defect, unless that
makes the division hard to follow. Decide separately when the whole suite should pass.
A failing reproducer before a fix can be instructive. Follow the
[plan](handbook:methods/plan.md) and project rules for shared history and
integration. Explain motivation and how to assess the change. Preserve
discoveries that matter to future decisions beyond the commit message.
