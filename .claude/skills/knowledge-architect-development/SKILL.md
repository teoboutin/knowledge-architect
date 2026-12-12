---
name: knowledge-architect-development
description: MUST use before starting or iterating on any change to the project's Rust code — grounding in the record of the code being changed, specifying the unit of work as claims with tests that discriminate and showing each with `cargo x mutate`, the default shape of the code, the module guidelines and who splits a module, the gate, the commit, the review axes for code and when to dispatch them, the conditional performance step and the optional diff mutation sweep, and which comment species a sentence belongs in. Not for agent-facing text, a decision's record, or parking an item, which their own skills cover.
---

# Developing

Scope: writing the project's Rust code, from grounding to the commit and the reviews it owes. One
activity, and the facets below are its parts rather than separate scopes.

Not covered here: **agent-facing text**, `skill@knowledge-architect-agent-configuration`;
**dispatching a review**, `skill@knowledge-architect-review`; **recording a decision**,
`skill@knowledge-architect-decision-recording`; **parking anything**,
`skill@knowledge-architect-issue-tracking`; **a change the owner asks for or proposes**, which goes
first to `skill@knowledge-architect-design`, as the primer's list of installed skills says.

## Ground before editing `##ground-before-editing`

Before changing code, read what the project decided about it, as the primer's "Read the record of
code before changing it" says: the entries its comments cite, every entry that cites its file, and
the heads on its subject in the design home of the Component that holds it, with its `rejected`
entries.
Read the root's design home too, since its heads bind every Component or several of them, those of
the intermediate Components enclosing this one, and the root's principles home whole, since a
principle binds every Component its `**Constrains:**` list names, per `primer@checker-model`. A fix reads this record
and dispatches no record search. A behaviour that looks like a new defect is checked
as the primer's "Check whether it is already known" says. How to read all of it is
`primer@intent-and-claims` and `primer@verify-before-relying`, read whole: intent is authority, and
a divergence between a design document and the code is a defect in one of them, never licence to
follow the code.

## The loop `##development-loop`

1. **Claims.** Take the unit of work's claims, each with the test that could refute it.
2. **Write the tests, and show that they discriminate** (`skill@knowledge-architect-development@discriminating-tests`).
3. **Implement.** A design decision met while building is routed by the backstop of
   `skill@knowledge-architect-development@what-earns-a-head`, at the moment it is met.
4. **Gate** (`skill@knowledge-architect-development@development-gate`).
5. **Commit.** Before each commit, check every factual claim of its message against the tree the
   commit holds, as `primer@verify-before-relying` says in its subsection "Verify a claim before
   writing it".
6. **Review** (`skill@knowledge-architect-development@code-review-axes`), at any checkpoint where a
   coherent piece works, not only at the end. It follows the commit because a reviewer working on
   its own copy of the tree sees committed content only, so uncommitted work is reviewed by nobody.
   A repair the review asks for lands as `skill@knowledge-architect-review@what-review-leaves` says.

The project's **consumer interface** is what its goals name an **intended consumer** for, such as a
type or a signature that crosses the boundary of a separately built unit (a crate, a package, a
library, a module others import), a file format, a document grammar or a command line that an
intended consumer uses. Everything else the project exposes is **internal**.

**A change keeps a Component's function** when every statement of its **purpose head**, the head of
the root's design home that argues why the Component exists, stays true, and the change needs no new
statement there. Where the Component has no purpose head, read its function from its README and its
code, and state that reading for the owner to contest.

**A change keeps the contract** when no other Component and no intended consumer has to adapt, and
none gains a new kind of thing to rely on. Ask of each one: after the change, can it no longer do
something it did, or must it decide something? If neither, it does not adapt.

- It **adapts** when the change takes away something it could do, or leaves it a choice to make: how
  to handle a new kind of thing it must act on, such as an event kind its exhaustive `match` must
  handle, or what to do instead of what it can no longer do.
- It makes a **mechanical migration**, and does not adapt, when every edit it must make follows from
  the change alone and leaves it no choice, even where the change breaks its build: a function, a
  file, a skill or a section moved or renamed; a signature reordered with the same meaning; an enum
  variant that a wildcard arm absorbs or that falls into an existing path.
- It meets **a change of surface**, and does not adapt, when every capability stays and it has
  nothing to decide: a button moved or recoloured, a message reworded, an instruction it only
  installs again.
- A new member of a kind that the Component's README or design home already lists is no new kind: an
  option of an existing command, a supported platform, a displayed field.

## Claims, and tests that discriminate `##discriminating-tests`

**A unit of work is a list of claims, each with the test that could refute it.** A part with no
claim is cost with no information. Where the work is a slice of a milestone or a step of a spec, the
Claims its plan document gives it present them; otherwise the session writes them.

**Every claim's test is shown to fail against a plausible wrong implementation.** A test written
first can still be written to the implementation its author has in mind, and then it passes on its
first run with nothing at risk. Two ways to show it:

- **Observed failing before its code exists.** Available when the answer is not yet known.
- **A recorded mutation check.** When the trap is known before the test or the code is written,
  both come out right on the first run; introducing the wrong implementation on purpose to watch a
  red bar is theatre. Changing the code afterwards, running the test, and recording whether it
  caught the change is the same evidence, obtained honestly. **Name the mutation, not just the
  outcome.**

**Run the mutation with `cargo x mutate run`, never by hand.** A mutation applied by hand cannot
show that it reached the code the command compiled, nor that removing it removed nothing else. The
command shows both, and runs safely over uncommitted work:

```sh
cargo x mutate run --file <F> --replace <OLD> --with <NEW> \
  --build "cargo test -p <package> --no-run" -- cargo test -p <package> <module>::<test> -- --exact
cargo x mutate run --file <F> --patch <P.diff> --build "<probe>" -- <command>
cargo x mutate restore        # after a run that was killed
```

- **The verdict is the exit code of the command after `--`**, printed as `caught` or `SURVIVED`, or
  `unmutatable here` where the build probe failed and a different mutation is owed. It is never the
  exit code of `cargo x mutate run`, which is 0 for any completed run, 1 when something is owed on
  the tree, so look at it and run `cargo x mutate restore`, and 2 when the run never started.
- **The line `mutation applied to <file>, first changed line <n>` shows the mutation present.** A
  verdict without it is about code nobody mutated.
- **Pass `--build`**, one command split on whitespace and run with no shell, so a probe needing
  `&&`, a pipe or quoting runs as words: without a probe, a mutant that does not build reads as `caught`, and the sites
  a mutation check most often sends you to are the ones that do not compile. Leaving it off weakens
  the check rather than shortening it.
- **The baseline runs by default** and refuses a command that already fails, since over a red base
  every mutation reads as `caught`; `--no-baseline` skips it only for a failure that is expected.
- **The command names the test under check by its module path, with `-- --exact` after it.** A
  filter that matches no test runs nothing, cargo exits 0, and the mutation reads as `SURVIVED`;
  `--exact` before the second `--` is refused by cargo, so the baseline refuses the run.
- **A wrong implementation that spans several files** is beyond one run; the claim then records why
  its test cannot be shown to discriminate.

Where the project's maintenance crate carries no `mutate` command, add it as the setup skill's
section on a Rust project shows, before the first check.

**A recorded check quotes** the `-` and `+` lines of the mutation, the file and the function or
type that holds them, and the verdict, naming the failing test for a catch. A claim already settled
by a probe beforehand enters as a regression guard, and is recorded as such.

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
- **An integrated test drives the crate it tests through its public API, as a dependent would**,
  in a mock environment or not, whether the crate is in the consumer interface or internal. Where
  what it needs has an effect a dependent could see and it cannot observe it in what that API
  returns, the API hides it from dependents too, and the API is what is fixed; where what it would
  observe has no effect a dependent could see, the claim is a unit test's, and an integrated test is
  the wrong place for it. Code that no integrated test can reach and no dependent can observe is
  suspect: before removing any of it, read its record as `primer@intent-and-claims` says.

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

### A module with a signal for a split

**A module holds what one review reads against one reference.** A reference is a design head, a
section of a specification the project implements, a set of invariants, or one external effect, such
as a process the project runs, a store it writes or a service it calls, which one module owns. These
are guidelines a project weighs, never a rule a module fails alone. A module is a candidate for a
split where one of these signals holds:

| signal | the failure a split prevents |
| --- | --- |
| a second reference enters the module | a review that reads code outside its subject |
| two parts of the module change apart, counting the changes the goals already predict | unrelated changes in one file's diff |
| an invariant can only be protected by a boundary of visibility | a helper that bypasses the invariant made visible to code that must not call it |

Each signal is weighed against the signals against a split:

- **two parts that every change reads together**, such as a process and the changes it applies: a
  split leaves one review reading across two files;
- **one item large by itself**, such as an enumeration of many cases: moving code does not divide
  it, and dividing it is a design change;
- **one owner per external effect**: a split that spreads one effect over two modules leaves it with
  no owner.

**Size has one role: a file a session cannot read whole in one pass is a signal**, since a review
that reads it in parts judges code it has not read; a read that asks for every line of the file,
under the reader's usual size limit, and is cut short by that limit or refused shows the signal. A
read that stops at a default count of lines, as a read given no range can, does not show it. No
number of lines is a signal by itself.

**A split is a move before the work**, planned and committed as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says.

**A split keeps each item's reach, the code that can name it, and the path of each item named
outside the module.** Parts made child modules of the module keep every reach, since a child sees
every item restricted to its parent, the parent's private items included; parts made sibling modules
of the module see none of those items, so each one they share would be widened to the enclosing
module. A move changes a marker to keep an item's reach, such as `pub(super)` on an item moved from
the parent into a part, and keeps the path of an item moved into a part and named outside the module
by a re-export from the parent. Where a move widens a marker instead, as a `pub(crate)` added so
that the move builds does, a comment at the item states why the wider reach is safe: a departure
from this rule, argued at the code.

**Shaping the code the change writes stays yours under the default shape**, a new module for it
included. **Moving code the change does not write between modules, or out of one, is a split**,
the move of the guidelines above: a step of the plan document where one carries the work, and
otherwise commits of its own before the work, on the same branch. State the split's reason in a
comment at the module and in the message of the move's commit, and in a design head only where a
test of `skill@knowledge-architect-development@what-earns-a-head` holds. A signal for a split over code the
work does not write, a doc comment added to it not counting as writing it, which no such step took,
is not acted on inside that work: a split is a design decision, so it is no fix of the second row of
`primer@met-outside-the-task`, and it is routed by the other rows of that table. Where they open an
issue, it is of kind `design`, whose re-entry point is the design or the planning of the next work
that changes that code, as loop step 1 of `skill@knowledge-architect-design@discussion-loop` says.

### Internal code: its status line, and no shim

**Each crate states its status in one line**, which cites the head that records the project's
consumer interface, as `skill@knowledge-architect-decision-recording@consumer-interface-record`
says:

- the line sits in the crate-level documentation, the `//!` lines at the top of the library's
  crate root, src/lib.rs by default, or, in a package with no library target, at the top of each
  binary's crate root, such as src/main.rs. A crate in the consumer interface says it is part of
  it; an internal crate says that it serves the project's own crates, is not intended for use
  outside the project, and that its API, except an item a crate in the consumer interface
  re-exports, may change in any release with no entry in its changelog. The maintenance crate the
  setup skill writes carries no line, since the setup writes it before the head the line would
  cite, and it gains its line with the others;
- an internal module of a crate in the consumer interface carries the internal wording once, in the
  module's documentation; an item's doc comment carries a status only as an exception inside an
  interface module. An item added under a marked scope takes its status;
- a crate's page on a package registry, or another text the project declares free of citations,
  says in words what an internal crate is, and restates no contract;
- `#[doc(hidden)]` is not the marking: it hides an item from the documentation and says nothing of
  its status.

An item a crate in the consumer interface re-exports is in the consumer interface at the
re-exporting path, the one its consumer uses, with every method a consumer can call on it there,
whatever crate holds the method's code, except, on a type that is no trait object and dereferences
to none, the methods of a trait only an internal crate makes nameable, as
`skill@knowledge-architect-decision-recording@consumer-interface-record` says.

**A change to an internal item updates every caller in the same change**, and keeps no
compatibility shim, deprecated alias or near-duplicate function for it: no intended consumer meets
the change, and every caller is in the project. A re-export that a split keeps, as the rule on a
split's reach above says, is no shim: it keeps the move in commits that hold the move alone.

### Code that may need a Component of its own

**A Component may need creating or splitting** when work belongs to no existing Component, or when
code added to a Component meets a ground for a Component of its own, as
`skill@knowledge-architect-component-creation@component-criteria` states them, a second reason to
change alone being none.

Before placing the work, load `skill@knowledge-architect-component-creation`, which holds the default
criteria, the shapes and the procedure. A split is probably cut in the wrong place where it needs
many new dependencies, would create a dependency cycle, or would have every expected change cross
the new boundary, counting the changes the goals already predict. A creation or a split is a design
decision, never a step taken while writing code.

### Unreachable states, and which of them earn a test

A guard, a refusal or an `expect` often stands against a state nothing can currently produce.

- **The language or a format makes it unreachable**, for the life of the project: a type that cannot
  hold the value, a format the parser guarantees. No test: the state would have to be constructed,
  and the result asserts something about the construction. **Name the guarantee.** A justification
  phrased as a property of the current code makes it one of the next two kinds.
- **A validated boundary makes it unreachable**: whatever checks untrusted input refuses every state
  that would reach the code. There is no state to construct and run, so what is tested is **the
  refusal**, and the mutation is deleting it.
- **Only the current implementation makes it unreachable.** It stops being so at whichever unit of
  work populates that region, and anything shipped under it has no coverage at the moment it starts
  mattering. **Test it**, constructing the state where the boundary accepts one.

**The operational test is to ask the boundary.** If it refuses every state that reaches the code,
the guard is the second kind, and the refusal is what carries the claim. If it accepts such a state, the guard is the third kind, whatever an
argument about normal use says.

**A mutation set the author of the tests chose is not enough.** The author mutates the thing the
claim is about, and the survivors are adjacent to it, where an independent reviewer looks: the
adversarial review chooses its own mutations.

## Operating conditions `##operating-conditions`

**Code is designed for the operating conditions its Component states, where it states any.** A
failure that only a situation outside them produces is no defect, and a repair that serves only
such a situation is not made. With none stated, every situation is in scope. Whether a Component
states operating conditions, and which, is its project's choice.

- **Where they are stated.** In one head of the Component's design home, written when a design or
  the triage of an adversarial review first needs it, and only where an entry test of
  `skill@knowledge-architect-decision-recording@what-earns-a-head` admits it. A situation is **inside** the operating
  conditions where no such head of the Component excludes it. The **intended use** is the uses the
  project's goals serve. Whether the line falls between a concurrent actor during a run and an
  unusual state that exists before it is each Component's to decide in that head.
- **What is still owed outside them.** No correct result, no recovery and no cleanup. A guard is
  kept, or added, only where it is one check at a site that already performs the operation, such as
  a compare-and-swap, or a read of the destinations before a batch of writes. A failure the code
  itself observes is still reported, by the exit code its command owes; the detection of a situation
  the code cannot see is not owed.
- **When a situation is added to them.** Where it is outside the intended use, and covering it
  needs more than such a guard of one check. A situation that a system the project is developed or
  delivered on produces in ordinary use is never outside the intended use. The session argues the exclusion and records it in the head; an exclusion of a situation an actor reaches
  through an input the code accepts argues why no review need cover it, since the adversarial
  review is the one that attacks accepted inputs. Where only one of the two holds, the situation
  stays inside: inside the intended use, it is never excluded; outside it, with a cover that is a
  guard of one check, the guard is made.
- **One site, at design.** Where the operating conditions leave a case the code would handle at
  several sites, look for a shape that handles it at one site, in the design discussion and when
  writing the code. For example, a command that writes several files computes each write as a path
  and its bytes from pure functions, checks every destination once, then writes all: where the
  operating conditions exclude a concurrent writer during the writes, such a writer leaves a state
  not cleaned up.

## The review axes for code `##code-review-axes`

**Dispatch when a coherent piece of code compiles, passes its tests, and does what its claims say**,
and a defect found after the next piece is built on it would mean unbuilding both. How to dispatch is
`skill@knowledge-architect-review`: read it before sending anything. The review before a merge owes
the axes of its table, the code-shape and code-claims axes among them; this activity adds:

| axis | dispatched as | when |
| --- | --- | --- |
| adversarial | `agent@knowledge-architect-adversarial-reviewer` | at each checkpoint, for any change to the code |
| spec-first | `agent@knowledge-architect-spec-first-reviewer` | at each checkpoint, where the project implements an external specification and the change touches how |

**Scope each adversarial reviewer.** When a change spans more than one subsystem or boundary,
dispatch several, each scoped to one subsystem, one family of claims, or one boundary such as a
crate's public surface. Each brief names its scope and its own slot, from the one
`cargo klarch worktree take` of the reviewers dispatched together, the operating conditions heads of
the Component under attack where it has any, and says nothing of what to find. The scopes may overlap; a gap between them is the dispatcher's to justify.

**Triage each failure the adversarial review reports** by the
section `skill@knowledge-architect-development@operating-conditions` above:

| the failure needs | outcome |
| --- | --- |
| a situation an operating conditions head excludes | nothing, citing the head, once you have checked that the exclusion still matches the intended use; where it does not, the head is reversed |
| a situation inside the operating conditions, outside the intended use, whose repair needs more than one check at a site that already performs the operation | the situation is added to the operating conditions, in a new head where the Component has none |
| a situation inside the operating conditions, outside the intended use, whose repair is one such check; or inside the intended use, whose repair fits one site | repaired |
| a situation inside the operating conditions and inside the intended use, whose repair needs more than one site | an issue of kind `design`, its "What would close it" naming a shape that handles the case at one site, its re-entry point the next design whose work writes the handling of that case; where that shape moves code the change does not write between modules, it is a split, whose issue takes the re-entry point of a split |

**An optional diff mutation sweep**, where the project runs it: before the adversarial review,
`cargo mutants --in-diff <diff>` over the branch's changed code, its survivors given to the
adversarial reviewers as leads, never as findings. It costs one build and one test run per mutant. A
diff that touches only test code yields no mutant; a diff whose new side differs from the tree
swept is refused, so it is taken from committed work, `git diff <base> HEAD`; and cargo-mutants
ignores the rust flags set in a cargo configuration file, so a project that sets flags there runs the sweep with builds that
differ from its gates. It replaces no recorded mutation check: it chooses its own mutants.

## Performance on a declared path `##declared-performance-paths`

A project may declare a code path performance-critical in one of its design heads, naming the paths
it covers and the project's own command that measures it, for example:

```text
### The engine's step loop is performance-critical `##step-loop-is-hot`
Paths: crates/engine/src/runtime/step/
Measure: cargo x bench measure step
```

A change that touches a declared path measures before and after with that command, and its commit
message records both figures. The review checks that the figures are recorded, and judges no speed
by reading code.

## The gate `##development-gate`

Run the project's one gates command, which the setup skill asks of the project, before each commit that
could fail it and before the review: its exit code says whether every gate passes. Read its output
in the terminal or from a file; never filter it through a pipe, as the primer's section on the
checker says of a verdict.

## Incompleteness is recorded, never encoded `##incompleteness-recorded`

Every unit of work is wrong about everything later work builds. A guard, a refusal or a special case
added to mark work as unbuilt singles out one incompleteness among many and gives it a mechanism.
Within a single session that mechanism is indistinguishable from a decision, and it is harder to
remove than a note: deleting a refusal looks like relaxing a guarantee, so the session that finishes
the work needs an argument it does not have.

Unbuilt work belongs in a plan document or in the issue registers, whose entries leave. Code says
what is true. A statement in code that is false, such as a doc comment claiming a capability the
crate lacks, is corrected, which differs from enforcing the lack.

## Comments: two species, two audiences `##comment-species`

Neither carries the history of a change: that lives in the commit message.

- **A doc comment addresses the caller**: what someone using the type or function must respect, the
  invariants it keeps, what it expects of its arguments and of the object's state, what it does not
  do, its errors and its panics, and the pitfalls of using it. It does not explain the
  implementation: a reader who never opens the body must get everything they need from it.
- **An inline comment addresses the next developer of this code**: what the code is meant to do and
  why it is shaped that way, so the intent can be recovered when it turns out wrong. **Give the
  domain of validity explicitly**: the cases the code handles, and why it holds for them. Write the
  current intent, not the episode. A past-tense reference earns its place only where a reader would
  otherwise re-introduce the defect, and then it names the mechanism, not the fix. What a comment
  must reference is `primer@where-knowledge-goes`.

**Where a comment ends and a document begins** is `skill@knowledge-architect-development@what-earns-a-head`.

## What earns a head `##what-earns-a-head`

Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

1. reversing it would not keep a Component's **function**, or would not keep the **contract**, as
   defined above these tests. A mechanical migration and a change of surface earn no head by this
   test; test 2 may still admit them;
2. **the same reason must be respected at more than one site, or at none.** A reason is an argument
   against a rival someone could plausibly propose; a name, a path or a value repeated for
   consistency is not one, since nothing argues for changing it and a stale copy is found by a
   search. At more than one site, the reason needs a home each site can cite, and a comment cannot
   be cited. At none: a feature or a practice the project does not build ("we do not do X"), or a
   policy that no code and no text of the project states. An instruction that forbids an act is a
   text that states it, and is counted as a site like any other. For a decision about agent-facing
   text, a skill, an agent or a `CLAUDE.md`, each text that states the instruction is one site,
   other than the decision's own head: a decision stated by one text has one site, and its reason
   lives in that text, beside the instruction. Another design head or principle is a site only where
   its argument stands on the decision, since a reversal makes that argument be argued again; its
   `**Relies on:**` list marks the reliance, and a reliance its body argues that the list leaves out
   counts too, and gains its item. A head that restates the decision's rule is no site, and a
   reference alone makes none. A text that a plan document will write is no site until it is
   written;
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured; or
4. **its nearest rival was refuted by evidence that cost work to obtain**, such as a measurement,
   a prototype, a survey of other projects or a failure observed in real use. Evidence costs work to
   obtain when a session cannot obtain it again from the present tree by one command: a count or a
   search over the tree is no such evidence; a measurement over runs or over a corpus the tree does
   not hold, a prototype built for it, a survey, or a failure seen in real use is. The evidence that
   an instruction is needed at all, which every instruction about how an agent behaves carries,
   earns no head by itself, and neither does a rewording of an instruction, whatever its evidence.

**A head that passes none of these leaves its home**: its reason moves to a comment at the code or
beside the instruction it explains, and the removal is listed in the turn's "Decided" section. The
owner rules the removal of a head that carries a ranking or a report it attributes to the owner. A
removal loses no text: the entry stays in the history, where `git log -G'<slug>'` finds it.

**The owner's intent earns no head of its own.** A decision that would earn a head only as the
owner's intent is drafted as a goal under `skill@knowledge-architect-goal-setting` where it states
a purpose of the project, a scope that bounds one or a ranking between two, and is otherwise an
argument or a choice at a fork, which lands as the table of what the owner brings, in
`skill@knowledge-architect-decision-recording@head-shape`, says; an argument
the owner made earns a head by the tests above, like any other.

Where the owner wants an item no goal covers in the consumer interface, the route is a goal drafted
under `skill@knowledge-architect-goal-setting` that names its intended consumer and their use, never
a head that declares the item part of the consumer interface on intent alone.

A choice that turns on what the specification means, or on how the tool behaves, is expensive to
get wrong and expensive to derive again, and it is visible: the argument quotes the specification
or the documentation, or names the measurement.

Otherwise it belongs in an **inline comment at the code it explains, plus the commit message**.
The comment is read by every session that touches the code, which a head is only where the session
finds it on the code's subject, and the commit
carries the argument. A reason that fits in one comment at one site, about that site's own code,
fails test 2.

**A head carries the intent it serves, its shape and the standing argument, not implementation.**
How the project is arranged to reach its goals belongs here, each head that derives a constraint
from a goal citing that goal; what a Component is for belongs
here too, and what the project is for is its goals home's. How a particular function does its
work belongs in a comment at that function. The test: **if changing a piece of code would force a
change to the design home, it is design; if the design home would be unaffected, it is a comment.**

**The backstop. A decision that creates a head, contradicts a statement of one, its argument
included, or adds a member the head's argument does not cover, goes to the design skill before its
text is written**, unless it was argued there, under `skill@knowledge-architect-design`. This is the case of
a decision met during another task and settled there, by the owner's word or by the session's own
choice. Where the task's work, with the decision, passes the design skill's test of bounded work,
its bounded path keeps the record in the commit message, so the task needs no plan document and no
new session; where it fails the test, the work moves to the full path, as that skill says. An addition that the test of one decision of the
partition step makes a decision of its own takes a head of its own where it passes an entry test, as
`skill@knowledge-architect-decision-recording@head-writing` states that test. A member the head's
argument covers is recorded directly, routed by the rule on a new member of a head; where the owner approved
it, the approval is recorded in the commit, as the session's decision, not in the head. A change that relocates or rewords
recorded decisions, a split of a head included, and adds or removes none, is not a decision: it
needs no design skill, and the routing and fidelity-of-relocation review axes judge that it adds or
removes none.

**A new member of a head is routed by the head's ground.** A member is what a head's rule admits
and its body does not yet name. Where the part of the head that admits it stands on its argument,
and the argument covers the member, it is recorded directly. Where that part is a fork's choice and
its words state the rule, the member is within the choice and is recorded directly, the choice
attributed as before. Where its words name the members and the choice was the owner's, it goes to
the owner as one proposal: one message stating the rule, the member and a default, and nothing of it is written
before the owner's word; it is no change of the decision, so it owes no reversal. A member the rule
does not admit, or that the argument does not cover, is a change of the decision, and goes to the
design skill, `skill@knowledge-architect-design`, before its text is written.

## A shipped tool found insufficient `##local-tool-improvement`

Where a tool knowledge-architect ships, which the project does not maintain, falls short of the
work, the project may build the
improvement as a tool of its own beside the shipped one, never a patch of the shipped one, and
reports it in the workflow file of `skill@knowledge-architect-retrospective`. The project's own tool
stays until the project moves its pin to a version that ships the improvement.
