# Development

## The developing activity

### The developing activity has an installed skill, which a project's own development skill only adds to `##development-skill`

`skill@knowledge-architect-development` covers writing a target project's Rust code, from grounding
to the commit and the reviews it owes: the reading of the record of the code changed, claims with
tests shown to discriminate by `cargo x mutate`, the default shape of the code, the module
guidelines and who splits a module, the gate, the
commit's claim check, the review axes for code and their cadence, the conditional performance step,
the optional diff mutation sweep, the comment species, and the occasion of a Component's creation
or split, at which the skill sends the session to `skill@knowledge-architect-component-creation`. It holds the generic part of this
repository's own development procedure and of thaum's, which the owner took in, per
`goal@generic-tools-and-procedures-are-shipped`, and it delivers the developing
activity of `goal@agents-get-a-complete-workflow`. A project's own development
skill stays and only adds, per `design@agent-skills@overlay-by-separate-skills`, since one installed
text cannot hold what is particular to each project.

**Relies on:**

- `design@agent-skills@overlay-by-separate-skills`

### The development skill states a default shape of code, a guideline whose departures are argued at the code `##default-code-shape`

The installed text states one default shape of code: one responsibility per unit, read as
`design@agent-skills@one-responsibility-read-as-one-reason-to-change` says; no fragmentation; the
logic pure and its side effects in a thin layer that decides nothing a test of the logic should
cover; the logic tested without the side effects; and an integrated test that drives the crate it
tests through its public API, as a dependent would, per
`principle@integrated-test-through-public-api`. It is a fragment,
`path@agent-skills@fragments/default-code-shape.md`, hosted by the development skill and the
code-shape reviewer, per `design@agent-skills@shared-text-fragment`, so the reviewer applies the
standard it reads. A departure the review reports in
code a change writes is restructured or argued in a comment at the code; which lines the shape
binds is `design@agent-skills@shape-binds-the-lines-a-change-writes`.

`goal@the-workflow-leads-to-better-code` has what the workflow says about code
aim at code of better quality, and states no property of it, since a property is a mechanism and no
goal states one, per `design@agent-skills@goal-outcome-survives-empty-skeleton`: the default shape
is how the workflow pursues that aim, and the review of `design@agent-skills@code-shape-axis`
weighs each branch against it. The shape is a guideline, not a rule a unit fails alone: a departure
stays where its reason is argued at the code. For its first property this binds outright:
`goal@projects-are-split-into-modular-units` makes one purpose per unit a direction, not a rule a
unit fails alone, and fixes no rule of splitting. What makes code better is learned from use rather
than fixed before it: the owner reported that it is hard to define before use, and that a rule or a
guideline too strict to follow makes agents take actions misaligned with what it was meant for. So
the retrospective asks whether a rule about code proved too hard or too strict, per
`design@agent-skills@retrospective-asks-about-rules-on-code-and-splits`, and its findings change the shape, per
`goal@the-workflow-improves-through-real-use`. The nearest rival, a definition
of quality fixed as a rule every unit must meet, leaves a session whose code the definition fits
badly no move but to break the rule or to act against the code's interest.

### The default shape of code binds the lines a change writes, not every unit the change touches `##shape-binds-the-lines-a-change-writes`

The default shape of `design@agent-skills@default-code-shape` binds the lines a change writes: in a
unit the change edits, only the lines the change writes are weighed.

The nearest rival, the shape weighed over the whole unit a change touches, would leave a one-line
fix in a long function only two moves, both against the change's interest: restructuring the
function, which nobody asked for, or arguing at the code a departure the writer has no argument
for.

**Relies on:**

- `design@agent-skills@default-code-shape`

### One responsibility per unit is read as one reason to change, a test a finding can apply `##one-responsibility-read-as-one-reason-to-change`

The first property of the default shape of `design@agent-skills@default-code-shape`, one
responsibility per unit, is read as one reason to change, the reading of one responsibility that a
test can apply: a unit has two reasons to change when two concrete changes someone could plausibly
ask for would each touch it independently, and the two are entangled in it, so a finding of two
reasons names both changes, shows that each touches the unit on its own, and shows the
entanglement. The nearest rival, the reading "does one thing", leads to code where everything is a
function, which the fragmentation clause of the default shape names as a departure too.

**Relies on:**

- `design@agent-skills@default-code-shape`

### No installed instruction teaches the syntax or the basic guidelines of Rust `##the-workflow-teaches-no-rust-basics`

The installed text teaches no syntax and no basic guideline of Rust, such as its error types or its
lifetimes. What it says about code is stated from a higher vantage: the default shape of code, per
`design@agent-skills@default-code-shape`, the module guidelines, per
`design@agent-skills@module-split-guidelines`, how a split keeps each item's reach, per
`design@agent-skills@split-reach-rule`, what a test owes, per `design@agent-skills@test-economy`,
and the criteria of a Component, per `design@agent-skills@component-criteria-are-guidelines`. A
fact of the language is still stated where an instruction relies on it, as
`design@agent-skills@language-fact-stated-where-relied-on` says. A mechanical gate on idiom, such
as a set of lints, may ship once knowledge-architect's owner takes it in; the clippy gate of the
recommended list is one, per `design@gates@recommended-gate-list`.

`goal@only-needed-instructions` gives no instruction to a case that an agent's
judgement handles well enough, whichever goal the instruction would serve. The nearest rival is
guidance on the language's basics in the development skill, which
`goal@the-workflow-leads-to-better-code` could be read to call for. The owner reported that agents
performant enough to follow this workflow already know the syntax and the basic guidelines of Rust.
The workflow targets frontier-tier models, per `design@agent-skills@frontier-tier-only`, so the
basics are a case their judgement handles, while an instruction on them is read by every session
that loads the development skill, a budget that guidelines from a higher vantage spend on what
judgement does not settle alone.

**Relies on:**

- `design@agent-skills@frontier-tier-only`

### A fact of the Rust language is stated in the installed text only where an instruction relies on it to say when it applies, and concisely `##language-fact-stated-where-relied-on`

The installed text states a fact of Rust only where an instruction relies on it to say when the
instruction applies, and then concisely, as the rule on a split's reach states in one clause which
items a child module sees, per `design@agent-skills@split-reach-rule`. Such a fact delivers the
instruction's condition, which a session would otherwise derive at the moment it acts, so it
teaches nothing of the language, which `design@agent-skills@the-workflow-teaches-no-rust-basics`
keeps out. The nearest rival, an installed text that names no construct of the language, loses on
`goal@serves-one-kind-of-project`: every target project's shipped code is Rust, and nothing is
built only to serve a project in another language, so no target project meets a construct it does
not have.

### Each test a change adds names its claim, and a test of logic carries a recorded mutation `##test-economy`

A test that maps to no claim is cost with no information: the owner reported that agents add tests
on a whim, which the claim each test names exposes. Mutation evidence is owed by a test of logic, a
named and recorded mutation; for a golden test, a test with heavy mocks or a nondeterministic one
the writer picks the evidence, since whether a mutation means anything depends on a plausible wrong
implementation in the logic the test exercises. An integrated test also has the kind of what it
exercises, so a test of logic run in a mock environment, or through the public API as an integrated
test, owes its mutation all the same. The rule and its table are in
`path@agent-skills@fragments/default-code-shape.md`, which `design@agent-skills@default-code-shape`
places, and the code-shape reviewer judges them, per `design@agent-skills@code-shape-axis`: a
separate axis would read the same diff again.

### A change to a code path a project declares performance-critical measures before and after, and no review judges speed by reading `##performance-opt-in`

A target project may declare a performance-critical path in one of its design heads, with the paths
it covers and the project's own command that measures it. A change that touches a declared path
measures before and after, its commit message records both figures, and the code-shape reviewer
checks that they are recorded. No review judges speed: a performance claim without a measurement
cannot be reproduced, so a reviewer would drop its own findings under
`skill@knowledge-architect-review@review-invariants`, and a benchmark procedure guards a regression
where reading code cannot. A project that declares no path meets no step. That the declaration is a
design head rather than a manifest key is the session's ranking, which no goal ranks, the key to
come only if sessions miss the step in real use. Improving performance as an
activity of its own is `issue@agent-skills@improving-performance-has-no-activity`, and the check that
a change to a declared path records its figures is
`issue@agent-skills@no-mechanical-check-reads-a-declared-path-s-figures`.

### A diff mutation sweep with cargo-mutants is an optional step, whose survivors are leads for the adversarial review `##diff-mutation-sweep`

A project may run `cargo mutants --in-diff` over a branch's changed code before the adversarial
review, and gives its survivors to the adversarial reviewers as leads. It costs one build and one
test run per mutant, so it is optional. cargo-mutants is no gate of the list the setup recommends, per
`design@gates@recommended-gate-list`, and no ask, per
`principle@ask-by-reliance`: no instruction of the installed text and no tool
relies on it. cargo-mutants' book states the two caveats the skill carries: a diff that touches
only test code yields no mutant ("Testing code changed in a diff"), and rust flags set in a cargo
configuration file are ignored ("Limitations"). It replaces no recorded mutation check: it chooses
its own mutants, per `rejected@mutate@cargo-mutants-instrument`.

### A project that finds a shipped tool insufficient builds its improvement as a tool of its own beside it, and reports it upstream `##upstream-tool-loop`

The improvement is never a patch of the shipped tool: a fix of the installed text or of the checker
goes upstream, per `design@agent-skills@installed-fix-goes-upstream`, and what a project adds stays
its own. The project's own tool stays until the project moves its pin to a version that ships the
improvement, and the report goes to the retrospective's workflow file. The moment is the pin move,
not the release that ships it: a project's build uses only what its pin holds, so a project that
dropped its tool at the release would lose the behaviour until its pin moved. A copy before then is
permitted, since the shipped tools take a behaviour in from a project that ran it first, as the
gates runner came from thaum's, per `design@knowledge-architect@gates-crate`. A consumer that no longer owns a tool may otherwise stop improving
it, and thaum's mutation tool was built because outside tools fell short. Co-developing a shipped
tool through a Cargo `[patch]` waits for a first real need, `issue@agent-skills@co-development-through-a-cargo-patch`.

**Relies on:**

- `design@agent-skills@installed-fix-goes-upstream`

### That an item of the consumer interface is documented is a lint's to check, not the code-claims reviewer's `##documentation-presence-is-linted`

Three lints answer whether a public item is documented: `missing_docs`,
`clippy::missing_errors_doc` and `clippy::missing_panics_doc`. A lint answers that with no reading.
What an item's documentation says is the code-claims axis's: read for truth wherever a diff writes
it, per `design@agent-skills@code-claims-scope`, and, for an item of the consumer interface, read for
what it leaves out, per `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed`,
by the method `design@agent-skills@code-claims-reads-documentation-completeness` argues against a
reviewer of its own. The rival, the code-claims axis judging whether an item is documented too,
judges only the items a branch's diff adds or changes, once, at the review before the merge, where a
lint judges every public item of the crate at each run of the gates, with no reading. So the review
relies on the lints turned into failures, and which crates the setup asks them of is
`design@agent-skills@documentation-lints-asked-where-the-review-relies`.

**Relies on:**

- `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed`

### The documentation lints are asked of each crate that defines an item of the consumer interface `##documentation-lints-asked-where-the-review-relies`

The setup asks the lints of `design@agent-skills@documentation-presence-is-linted` of a crate in a
target project's consumer interface, or partly in it, as its heads record it, per
`design@agent-skills@consumer-interface-recorded-in-heads`. A crate that defines an item a crate of
the consumer interface re-exports is asked the lints too, whatever its status: the item is in the
consumer interface at the re-exporting path, per
`design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`, while its defining crate
may stay internal, and a lint reports an undocumented item in the crate that defines it and never in
a crate that re-exports it, which defeats the ask on the recorded crates alone,
`rejected@agent-skills@documentation-lints-on-the-recorded-crates-alone`. Measured on cargo 1.99.1,
and re-taken by a workspace whose crate `b` sets `[lints.rust] missing_docs = "warn"` and holds
`pub use a::Foo;` and an undocumented `pub struct Undoc;`, while crate `a`, with no lints, defines an undocumented `pub struct Foo;`:
`cargo check -p b` reports `Undoc` alone; and with `[lints.clippy] missing_errors_doc = "warn"` and
`missing_panics_doc = "warn"` in `b`, and re-exported functions of `a` that return a `Result` with no
`# Errors` section or can panic with no `# Panics` section, `cargo clippy -p b` reports nothing for
them.
Cargo's `[lints]` table sets a lint for a whole crate, so the ask reaches every public item of a
crate it covers that is not wholly in the consumer interface; the part relied on is its items of the consumer interface, and how a project
meets the rest is its own, per `principle@ask-by-reliance`.

The review relies on the lints there, which makes them an ask, per `principle@ask-by-reliance`,
held on this head's argument; how they are turned into failures is
`design@agent-skills@documentation-lints-fail-through-the-clippy-gate`. The rival, the ask on every
published crate, `rejected@agent-skills@documentation-lints-asked-of-every-published-crate`, fails
that principle: the question on what a documentation leaves out reads the
consumer interface alone, per
`design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`, so with the
defining crates of re-exported items covered, no instruction of the installed text and no tool
relies on whether an item outside the consumer interface is documented, and a project that lacks
the lints on a crate the ask does not cover loses nothing of knowledge-architect's working.

**Relies on:**

- `design@agent-skills@documentation-presence-is-linted`
- `design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`
- `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`
- `principle@ask-by-reliance`

### On a published crate the documentation-lint ask does not cover, the setup recommends the lints and asks nothing `##documentation-lints-recommended-on-other-published-crates`

On a published crate that the ask of
`design@agent-skills@documentation-lints-asked-where-the-review-relies` does not cover, the setup
recommends the same lints at `"warn"`. The rival, a setup silent on those crates, serves
`goal@the-workflow-leads-to-better-code` less, which aims what the workflow says about code at code
of better quality in a target project: the lints keep each public item of a published crate
documented at no reader's cost, and the setup is where a project meets them. The recommendation
asks nothing, so a project that drops the lints there still follows every ask, per
`principle@ask-by-reliance`.

**Relies on:**

- `design@agent-skills@documentation-lints-asked-where-the-review-relies`

### The documentation lints are asked at "warn", and the clippy gate run with warnings denied turns them into failures `##documentation-lints-fail-through-the-clippy-gate`

The three lints of `design@agent-skills@documentation-presence-is-linted` are asked at `"warn"` on
the crates `design@agent-skills@documentation-lints-asked-where-the-review-relies` covers, and the clippy gate of the project's gates command,
`design@agent-skills@one-gates-command-ask`, run with warnings denied, turns them into failures; the
gate is part of the ask, so a project with a crate the ask covers removes no such gate from its
list, an exception of `design@gates@a-project-holds-its-gate-list`. The
rival, the lints at `"deny"` with no gate asked, fails: `missing_errors_doc` and
`missing_panics_doc` are clippy's lints, so clippy runs either way, and a gate asked to run it
denying warnings asks nothing more.

**Relies on:**

- `design@agent-skills@documentation-presence-is-linted`
- `design@agent-skills@documentation-lints-asked-where-the-review-relies`

## Splitting code and the design record

### A module holds what one review reads against one reference, and is split on signals a project weighs, size among them only as a file a session cannot read whole `##module-split-guidelines`

The module guidelines are the fragment `path@agent-skills@fragments/module-split.md`. A module holds
what one review reads against one reference: a design head, a section of a specification the
project implements, a set of invariants, or one external effect, which one module owns, as
`design@git@git-is-asked-through-invocation` makes the module of `Invocation` the owner of git. Three signals make a
module a candidate for a split, each with the failure a split prevents: a second reference entering
the module, a review reading code outside its subject; two parts that change apart, counting the
changes the goals predict, unrelated changes in one diff; an invariant only a boundary of visibility
protects, a helper that bypasses it made visible to code that must not call it. Three signals weigh
against a split: two parts every change reads together, one item large by itself, which no move
divides, and one owner per external effect. Size has one role, a file a session cannot read whole in
one pass, and no number of lines is a signal. A split is a move before the work, planned as
`design@agent-skills@splits-planned-before-work` says, keeping each item's reach as
`design@agent-skills@split-reach-rule` says. The fragment's hosts are the development skill,
`agent@knowledge-architect-code-shape-reviewer` and `agent@knowledge-architect-code-split-scout`, per `design@agent-skills@shared-text-fragment`.
The guidelines are a fragment apart from `design@agent-skills@default-code-shape`, at the cost of one
more fragment, because the scout applies them and none of the default shape's test rules. The scout
hosting the whole default shape would load those rules into every run of it, the cost
`design@agent-skills@context-cost-of-agent-text` counts, under a host rule narrowed to admit it,
which weakens the rule for every fragment; and the scout reading the default shape by a pointer
loses to the argument of `design@agent-skills@shared-text-fragment`.

`goal@projects-are-split-into-modular-units` names the code of one part among the layers where a
split matters, and makes one purpose per unit a direction, not a rule a unit fails alone: so these are
guidelines a project weighs, never a rule a module fails alone. The criterion is the goal's reason
made checkable: an agent reads one unit whole and a person reviews one change, and a module read
against one reference is one that a review reads whole without reading outside its subject. The
owner reported that without such guidance modules are in practice never split and can grow to
thousands of lines; that report is the real-use evidence `design@agent-skills@behaviour-additions-need-real-use`
asks of an instruction about agent behaviour. The size signal rests on a measurement of the harness:
the Read tool returns a file only up to a cap on its size in tokens, and, asked with `allow_large`,
only up to what fits in the context the session has left, an option its description reserves for a
need of the whole file; so a session meets files it cannot read whole in one pass, and a review that
reads such a file in parts judges code it has not read. A read given no range also stops at a
default count of lines, which is no such pass, since no number of lines is a signal. The figures are
in the message of the commit "[review] Repairs of the review before the merge of the slice on splits
planned before the work: the scout's scope, a split no fix of its own, the hook rival withdrawn, the
host lists the session's, and the heads reshaped", taken again by two reads of a file whose tokens
exceed the cap before its default count of lines is reached, one plain and one with `allow_large`,
each cut short by size. Were a read to return any file whole in one pass, the size signal would
leave the fragment.

The nearest rival, a threshold of lines as the criterion, says nothing of what a review reads
against: the design not kept is `rejected@agent-skills@module-split-at-a-size-threshold`.

### A split the work needs, of its code or of a subject of a design home, is found where the work is designed or planned and is a step before the work or the harvest that needs it, never left to its implementer `##splits-planned-before-work`

A split of a module or of a Component that a piece of work bears on is decided in the design
discussion of that work, found there by `design@agent-skills@code-split-scout`, and planned in its
plan document as a step before the work that needs it, or, in a milestone, as a slice of its own
where the move is large. A split of a subject of a design home that the harvest writes into is found
at planning, as `design@agent-skills@record-split-found-by-a-command` says, and is a step before
that harvest; when a subject splits is `design@agent-skills@subject-split-standard`. Neither is left
to the implementer, and a split the work needs takes no issue in place of its step. A split signal
the discussion weighs and finds the work does not need is an issue, as
`design@agent-skills@split-not-needed-is-an-issue` says. Where no plan document carries the work, a
split of code is commits of its own before the work, on the same branch, committed as
`design@agent-skills@move-lands-in-move-only-commits` says. The boundary with the writer's own
shaping is `design@agent-skills@moving-unwritten-code-is-a-split`'s: moving code the change does not write is a
split.

A signal met outside the work's area, by the scout, by the code-shape reviewer or while the work is
written, is routed by `primer@met-outside-the-task`, since a plan takes no work its discussion did
not decide, per `design@agent-skills@met-outside-the-task-outcomes`. A split of code is a design
decision, so it is no fix of that table's second row, which takes only what changes no decision;
where that routing opens an issue on a split of code, the issue takes the shape
`design@agent-skills@split-issue-reenters-at-planning` gives it. A split of a subject met there
takes the route `design@agent-skills@subject-split-standard` gives it.

`goal@projects-are-split-into-modular-units` leads a project toward units that each serve one
purpose, and a split nobody carries out serves none. The owner reported that a split left to
implementation is never done, since an implementer judges it too large to carry within the same
work, that an issue on a split is likely to sit untouched for a long time, and that a task not
planned ahead never gets done; these are the owner's reports, a premise open to challenge. That
report defeats the nearest rival, the split left to whoever meets it while writing the code. A
split, of the design record as of code, is thought of at the design or the planning steps and
planned as a step or a slice of its own, the code side probably at the design steps, since a split
of code is a design decision, and a split of the design record no decision in itself.

### Moving code a change does not write is a split, never the writer's shaping of its own code `##moving-unwritten-code-is-a-split`

Shaping the code a change writes, a new module for it included, is the writer's, under the default
shape of `design@agent-skills@default-code-shape`; moving code the change does not write, between
modules or out of one, is a split, which the module guidelines of
`design@agent-skills@module-split-guidelines` weigh and
`design@agent-skills@splits-planned-before-work` plans before the work.

The nearest rival, the writer moving code near the lines it writes as part of its own shaping, puts
a move of code the change does not write into the diff the review of the change reads, against
`goal@branch-work-shaped-for-review`, under which the work of a branch is shaped so that a person
finds it easier to review.

**Relies on:**

- `design@agent-skills@splits-planned-before-work`

### A split that stands over code a work does not write, which the work's design or planning weighs and finds the work does not need, is an issue `##split-not-needed-is-an-issue`

A signal of the module guidelines of `design@agent-skills@module-split-guidelines`, over code a
work does not write, that the work's design discussion or planning weighs and finds the work does
not need, becomes an issue, of the shape `design@agent-skills@split-issue-reenters-at-planning`
gives it. A doc comment added to a module does not count as writing its code, for this rule. A
signal the discussion weighs and finds outweighed by the signals against a split makes no split
stand, and owes no issue. A signal over code the range writes is a departure, per
`design@agent-skills@code-shape-axis`, outside this rule, and so is a split of a subject of a
design home, per `design@agent-skills@subject-split-standard`.

`goal@projects-are-split-into-modular-units` leads a project toward units that each serve one
purpose, so a split that stands is not dropped with the work that found it. The nearest rival, no
split and no issue, lets the signal leave with the plan document that weighed it, and nothing
schedules the split.

### An issue on a split of code that no work carries out is of kind `design`, its re-entry point the next design or planning of work that changes that code `##split-issue-reenters-at-planning`

The issue holds its instances, its suspected mechanism in one sentence, and its re-entry point,
the design discussion or the planning of the next work that changes that code. It is the issue
`design@agent-skills@split-not-needed-is-an-issue` opens, and the issue the routing of
`primer@met-outside-the-task` opens for a signal met where a work is implemented or reviewed, as
`design@agent-skills@splits-planned-before-work` says; that signal is neither weighed nor carried
out in that work. Sending every signal met at implementation or review to an issue would bypass
the rows of `primer@met-outside-the-task` that
`design@agent-skills@met-outside-the-task-outcomes` routes it by.

What matters in `design@agent-skills@splits-planned-before-work` is when a split of code is weighed:
at the planning of a work, not at its implementation, so an issue on such a split is weighed again
at planning. The owner reported that, before
`design@agent-skills@splits-planned-before-work`, the standing-state reviewer often found and
weighed split issues at the review before the merge, which would have added far
more unplanned work, at a time ill suited to it; this is the owner's report, a premise open to
challenge. The
re-entry point keeps the issue where the split is weighed: at the grounding of the next designed or
planned work, the search reads whole each issue its selection holds, and the seed review reads the
re-entry point of every other issue and names a `design` issue whose re-entry point the work meets,
per `design@agent-skills@seed-review`; the search reads it whole
and grades it `trigger-met`, with the action `rule-before-work`, per
`design@agent-skills@verdict-report`. That answers the
owner's report, cited by `design@agent-skills@splits-planned-before-work`, that an issue on a split
is likely to sit untouched for a long time. The premise: no review reads a `design` issue's
re-entry point, the question `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`
holds open; a review that read every re-entry point would bring the split back to review time, and
this head would be argued again. A second premise: the code a split issue names is changed, while
the issue is open, by a work that is designed or planned; were it changed only by works that go
through neither, the issue would sit untouched, and this head would be argued again.

The nearest rival, a `todo` entry, has no re-entry point for the search to grade `trigger-met`,
and a `deferred` trigger is read by the standing-state reviewer at every merge, which brings the
split back to review time; and the split is no known undesigned work of
`design@agent-skills@undesigned-work-is-an-issue`, since whether and where to split is open.

**Relies on:**

- `design@agent-skills@splits-planned-before-work`
- `design@agent-skills@verdict-report`

### A subject of the design record above the bound that a harvest writes into is found at planning by the notice of `klarch worklist --out`, a command, and no agent is dispatched for it `##record-split-found-by-a-command`

At planning, the session finds the subjects of the design record its harvest writes into that are
above the bound by the notice of `klarch worklist --out`, run as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says, with the work its design audits
will take, since the notice's threshold is the bound less the words of the work, per
`design@query@clusters-packed-under-a-word-bound`; each is split before that harvest, per
`design@agent-skills@splits-planned-before-work`. The other trigger of a subject's split, heads that
answer questions about parts that change apart, is the session's judgement, per
`design@agent-skills@subject-split-standard`, and no command or agent finds it.

No agent is dispatched for it. The notice is a command's output, which needs no point of view apart
and no other property on which `design@agent-skills@dispatch-fixed-only-on-a-step-property` lets an instruction
fix a dispatch. The nearest rival, a record scout, an agent reading the record at planning for
subjects to split, loses to the command on that ground, where the code side keeps an agent,
`design@agent-skills@code-split-scout`, on a point of view apart.

**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### A split's move lands in commits that hold the move alone, each building and passing the project's checks before its push `##move-lands-in-move-only-commits`

The move of a split lands in commits that hold the move alone, each building and passing the
project's checks before it is pushed. The planning skill states it whole at the step of a split, in
`skill@knowledge-architect-planning@cutting-steps-and-slices`, and the development skill states, for
a split of code no plan document carries, that its move is commits of its own before the work; the installed text names neither continuous integration nor a
pull request for it, per `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`.

The nearest rival, the move folded into the commits of the work that needs it, puts a move into the
diff the work's review reads: kept apart, the review of the move reads a move and the review of the
work reads the work. Each commit is checked before its push, since a commit before a branch's tip
may be built by no other run.

**Relies on:**

- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`

### A split keeps each item's reach and each path named outside the module, a marker it widens being a departure argued at the item `##split-reach-rule`

A split keeps each item's reach, the code that can name it, and the path of each item named outside
the module. The fragment `path@agent-skills@fragments/split-reach.md` states it after the module
guidelines: parts made child modules of the module keep every reach, and parts made its sibling
modules widen each item restricted to the module that they share; a move changes a marker to keep an
item's reach and keeps a path by a re-export from the parent; a marker widened instead carries a
comment at the item stating why the wider reach is safe, a departure argued at the code. Its hosts
are the development skill, which the session writing a move loads, and
`agent@knowledge-architect-code-shape-reviewer`, which reads the code a branch moves and clears a
departure a comment at the code argues. `agent@knowledge-architect-code-split-scout` hosts the
module guidelines and not this rule: it proposes no cut, per `design@agent-skills@code-split-scout`,
so no act of it applies the rule, and a host applies a fragment whole, per
`design@agent-skills@shared-text-fragment`.

The rule rests on Rust's visibility, as The Rust Reference states it in its chapter "Visibility and
privacy": a private item is visible in its module and the module's descendants, and an item marked
`pub(in <path>)`, `pub(super)` among them, in the module the path names and its descendants. A
child module therefore sees every item whose reach is its parent's, and a module beside the
parent's file sees none of them. Without the rule, "a move lands in commits that hold the move
alone", per `design@agent-skills@move-lands-in-move-only-commits`, allows two acts on markers and
paths: no marker change and no edit of a caller, where the split may not build, or any change the
build needs, a widening included, which is the failure the third signal of
`design@agent-skills@module-split-guidelines` names: a helper made visible to code that must not
call it. This repository's commit "[git, plans] Invocation and the decoders the operations share
move from git.rs to a module of their own, invocation" took the second: it moved private decoders
of `crate::git` into the sibling module `crate::invocation` as `pub(crate)`;
`git show <commit> -- crates/git/src/invocation.rs`, with the commit found by
`git log --grep 'Invocation and the decoders the operations share'`, shows each `+pub(crate) fn`.
A defect provable by reading needs no other evidence, per
`design@agent-skills@behaviour-additions-need-real-use`, the re-export included, since a moved item
named outside the module keeps its path by a re-export or makes the move edit its callers. No
repair other than an added instruction closes the cause: the move's rule is the one text on the
moment, and it says nothing of markers or paths, so only a statement of what a move may change to
them closes it.

The nearest rival, the child shape as the rule itself, refuses a sibling split that widens
nothing: parts that share only items already visible to the enclosing module. A rule refusing every
widening loses on the same commit: the decoders it widened guard no invariant, the crate's being
that `Invocation` alone runs the process, per `design@git@git-is-asked-through-invocation`, so the
rule would make a harmless split a defect, against the guidelines being guidelines a project
weighs. The widening's reason stated in the move's commit message loses to a comment at the item:
the reason for a piece of code's shape is an inline comment at that code, per
`primer@where-knowledge-goes`, the next session that touches the item reads it there, and a
departure from the shape of code is argued in a comment at the code, per
`design@agent-skills@default-code-shape`, which the code-shape reviewer clears. Callers re-pointed in place of
a re-export put an edit of every caller into the move, which a move-only commit keeps out, and break
every consumer outside the crate of a public path. The planning skill's bullet on a move reaches
no session the development skill does not, and a check of the code-shape reviewer alone reports a
widening only after the move is written. The fragment states the language's visibility in one
clause, as `design@agent-skills@language-fact-stated-where-relied-on` admits, since the rule
relies on it to say which items a sibling split widens.

**Relies on:**

- `design@agent-skills@module-split-guidelines`
- `design@agent-skills@move-lands-in-move-only-commits`

### An installed scout reads the Rust code a planned piece of work touches for signals of a split or of a crate to create, before the record search of its design and at each design audit, and decides nothing `##code-split-scout`

`agent@knowledge-architect-code-split-scout` reads a draft of a plan document, or the `README.md` of
the slice or the spec a design audit reads, and the code the work touches, and reports, per Rust
source file, module and crate, each signal for a split the work pushes the unit past or that holds
already, each signal against a split that holds, and each part of the work's code that belongs to no
existing crate. It finds the code side of a split planned before the work, per
`design@agent-skills@splits-planned-before-work`. It hosts the module guidelines of
`design@agent-skills@module-split-guidelines` and the occasion of a Component's creation or split,
`path@agent-skills@fragments/when-to-split.md`, per `design@agent-skills@shared-text-fragment`, and
reads the component-creation skill's criteria and signals against a split by their references. The
design skill dispatches it at the grounding of a discussion that expects its full path, once the
draft exists and before the record search's seed review, so that each thread a signal opens is in the
work the seed review and the search read, per `design@agent-skills@search-runs-once-the-shapes-settle`; the bounded path
dispatches none, and where the test of `design@agent-skills@bounded-path-in-design` sends work to the
full path after the search, the scout is dispatched at that moment, each signal opening a thread
with a search of its own. The plan-execution skill dispatches it again at the design audit of
each slice, and of a spec where one runs, for the reason `design@agent-skills@design-audit-checks-fit`
states. Its report is never committed, since a plan document's directory holds no such file, per
`design@model@plan-document-directory`.

The scout's units are named in the terms of Rust and Cargo, which every target project's shipped
code is written in, apart from code in another language that a platform requires, per
`goal@serves-one-kind-of-project`: a Rust source file, the size signal weighed per file since a
read's cap is per file; a Rust module, a source file or a `mod` block inside one, the other signals
weighed per module; and a crate, meaning the package one `Cargo.toml` declares. Every other file the
work writes into is no unit. Each unit is the subject of what the scout weighs:

- **A module, not a file alone**, since the third signal of the module guidelines is a boundary of
  visibility, and Rust draws that boundary per module, as `design@agent-skills@split-reach-rule`
  reads it. A file and a module differ in this repository: `path@git@src/snapshot.rs` holds the
  module `object_naming` inside it, and `path@agent-skills@src/render.rs` is a module of the
  agent-skills library, of its build script and of xtask, the last two by `#[path]`.
- **A crate, not a Component**, since a Component holds its design home, its README, its changelog
  and its issues beside its code, so the size signal weighed over a Component reaches its documents;
  two dispatches of real use weighed a changelog and a skill's source so, recorded in the two issue
  entries that the commit "[agent-skills] The code-split scout weighs Rust source files, Rust
  modules and crates, and no other file the work writes into" deletes. A Component that holds Rust
  code in its own files is one crate, per `design@agent-skills@component-crate-mapping`, so the
  criteria of a Component are weighed over its crate, and a Component with no Rust code in its own
  files is no unit. "Crate" names the package, defined so in the scout, since Rust also calls a
  compilation unit a crate, of which a package holds several. "Crate" over "package": the session
  ranked keeping the word the component-creation skill's mapping uses where the scout reads it, "one
  crate" for a Component and "a crate boundary" for the ground of a dependency, above Cargo's exact
  term for what is meant, which no goal ranks.
- **No document is a unit.** A subject of a design home that grows too large is found by a command,
  per `design@agent-skills@record-split-found-by-a-command`; a skill's boundary is one activity, per
  `design@agent-skills@one-skill-per-activity`, which a change of the shipped set decides, never a
  relocation; a changelog's shape is fixed by
  `design@knowledge-architect@changelog-per-published-crate` and
  `design@knowledge-architect@changelog-section-fixed-at-release`. The units are stated positively,
  since the rival, an exclusion per document met, leaves every other document to the same failure.

Code in another language that a platform requires is no unit. The rival, the Rust units with a
clause for such code, adds an instruction that no real use asks for, against
`design@agent-skills@behaviour-additions-need-real-use`: none of the three adopting projects ships
such code, a fact taken by listing the files each one's git tracks, with the extensions of C, C++,
Objective-C, Swift, Java, Kotlin, JavaScript, TypeScript, Python, Go and assembly, which return one
script of a survey and no shipped code. A target project that ships such code argues the clause
again.

The scout hosts the occasion of `path@agent-skills@fragments/when-to-split.md`, work that belongs to
no existing Component, and reports the part of it that its units show, the work's code that belongs
to no existing crate; work with no code that belongs to no Component is the dispatching session's to
place, since the design skill hosts the same fragment. The units are stated in the scout's text
alone; the module guidelines it hosts, `path@agent-skills@fragments/module-split.md`, keep their
words, since their other hosts, the development skill, whose activity is a change to Rust code, and
the code-shape reviewer, per `design@agent-skills@code-shape-axis`, apply them to the code a change
writes.

The dispatch is fixed at those steps on a point of view apart from the session's, the property
`design@agent-skills@dispatch-fixed-only-on-a-step-property` admits: the session drafted the shapes the scout
judges. The nearest rival, the session reading the code for signals itself, judges the code against
the shapes it chose, from the view that chose them. The scout decides nothing and proposes no
place to cut: the session weighs each signal and decides whether and how to split, in the thread the
signal opens or by the audit's sorts, since a split is a design decision, weighed in the discussion
the session holds against the record it has read.

**Relies on:**

- `design@agent-skills@splits-planned-before-work`
- `design@agent-skills@search-runs-once-the-shapes-settle`
- `design@agent-skills@design-audit-checks-fit`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@agent-skills@component-crate-mapping`
- `design@agent-skills@record-split-found-by-a-command`
- `design@agent-skills@split-reach-rule`
