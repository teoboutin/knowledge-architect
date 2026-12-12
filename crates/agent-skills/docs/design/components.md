# Agent skills design: Components

## Creating or splitting a Component

### Creating or splitting a Component is an activity of its own, whose skill each activity that meets its occasion reaches by its description, the primer's list, or a shared fragment `##component-skill-delivery`

`skill@knowledge-architect-component-creation` holds the default criteria of a Component, the
signals against a split, the mapping to crates, the shapes, the naming and the procedure of a
creation or a split. Its description names the moments a Component is created or split, and the
primer's list of installed skills names them too. Today they are five: new work that may belong to
no existing Component, met in a design discussion; code added that meets a ground for a Component of
its own, met in development; a signal for a Component's split that
`agent@knowledge-architect-code-split-scout` reports, at the grounding of a design discussion that
expects its full path or at a design audit, per `design@agent-skills@code-split-scout`; an adopting
project's crates mapped to Components, at setup; and a Component found holding two purposes at an
audit, which today is the design-record axis's finding on the Component a head sits in, since no
axis reads a Component's purposes, per `issue@agent-skills@audit-axes-beyond-the-design-record`.
The fragment `path@agent-skills@fragments/when-to-split.md` states the occasion, and
`path@agent-skills@fragments/how-to-split.md` sends the session to the skill, with the signals of a
split cut in the wrong place and the rule that a creation or a split is a design decision. The
design skill and the development skill host both, the two activities in which the first two moments
are met; the scout hosts the occasion alone, since it reports signals and places no work, and reads
the skill's criteria and signals against a split by their references, per
`design@agent-skills@shared-text-fragment`. How to split is a fragment apart from the occasion, at
the cost of one more fragment, since a fragment named for when to split holds no content on how to
split. Its two rivals each leave content on how to split in the fragment on when to split: the
scout dropped from that fragment's hosts, and the scout kept a host of the whole, which besides
loads into every run of it two sentences no act of it applies, the cost
`design@agent-skills@context-cost-of-agent-text` counts, and which its own text overrides. The setup skill points to the skill for the criteria and
the naming. A split the discussion decides is planned before the work, per
`design@agent-skills@splits-planned-before-work`.

The skill leads a session to apply its default criteria at each of the moments above, per
`design@agent-skills@component-criteria-are-guidelines`. The activity's methodology, a cut of a boundary followed by a
move of the record, is apart from a design discussion's and from the setup's, so it is an activity
of its own and takes a skill of its own, per `design@agent-skills@one-skill-per-activity`;
`goal@agents-get-a-complete-workflow` covers each activity the owner has taken
in, and its list of activities grows. Not
every design discussion needs the procedure, since creating a Component should be occasional, so the
design skill carries a fragment rather than the procedure. The skill decides nothing itself: the decision to create or split goes through
`skill@knowledge-architect-design`, and the skill points to the setup skill for the declaration and to the
decision-recording skill for the head that states the Component's purpose.

Two rivals lost. Writing the whole procedure into the design skill would load it into every design
discussion, most of which create no Component. Placing it in the planning skill misplaces the
decision: whether a Component exists is a decision about how the project is built, which
`skill@knowledge-architect-decision-recording@what-earns-a-head` places in the design record, not a choice of how work is cut into branches.

**Relies on:**

- `design@agent-skills@one-skill-per-activity`
- `design@agent-skills@context-cost-of-agent-text`
- `design@agent-skills@shared-text-fragment`

### The default criteria of a Component are guidelines, corrected by use, that a Component departing from one does not fail on that alone `##component-criteria-are-guidelines`

`goal@projects-are-split-into-modular-units` has the workflow lead a target
project toward units that each serve one purpose, the project's parts among them, as a direction and
not a rule a unit fails alone. So the installed text states default criteria of a Component, as
guidelines a Component that departs from one does not fail on that alone, and leads a session to
apply them at each of the moments `design@agent-skills@component-skill-delivery` names. What makes a
split good is learned from use rather than fixed before it: the criteria are corrected by what the
retrospective's question on a rule about splitting that proved too hard or too strict brings back,
per `design@agent-skills@retrospective-asks-about-rules-on-code-and-splits`, and the changes real use asks of the workflow,
per `goal@the-workflow-improves-through-real-use`. The nearest rival, a rule of
splitting each Component must meet, fixes before any use what the goal leaves to a direction, and
leaves a session whose project the rule fits badly no move but to break it.

**Relies on:**

- `design@agent-skills@retrospective-asks-about-rules-on-code-and-splits`

### A second reason to change alone is no ground for a Component; code that takes decisions of its own is cut out on a domain its holder's purpose does not cover, on a use by another Component that needs nothing else of the holder, or on a dependency it must not have `##component-cut-grounds`

The default criteria of `skill@knowledge-architect-component-creation@component-criteria` state
three grounds for cutting code out of the Component that would otherwise hold it. Each holds only
for code that takes decisions of its own, the criterion of one main domain, so that the Component
it becomes has a design of its own:

- **a domain**: its decisions are about a domain the holder's purpose does not cover;
- **a use**: a Component other than the holder uses the code and needs nothing else of the holder;
- **a dependency**: the code must not depend on something the holder depends on, which only a crate
  boundary enforces, since a module reaches any item its crate makes visible to it.

A second reason to change alone, two concrete changes someone could plausibly ask for each touching
the code independently, is no ground: it is the test of a function, a type or a module, per
`design@agent-skills@one-responsibility-read-as-one-reason-to-change` and
`design@agent-skills@module-split-guidelines`. Read at
the scale of a Component, it admits nearly any code: a new dependency brings one, since a bump of it
that carries a fix is a change someone could ask for; so does a reliance on an outside fact or
interface, and so does any new function. The owner reported that, in this repository and in thaum,
sessions read it so: the code-split scout often reported a crate on that ground, and the sessions
usually kept the code in a module, judging a crate disproportionate.

Three rivals lose:

- **One reason to change, read for a Component as for a function**: a criterion that every added
  dependency meets separates no Component from its holder, which the report above shows in use.
- **A use alone**, code used by several Components whose users need nothing else of the crate that
  holds it: `design@knowledge-architect@cargo-reader-crate` argues a crate that meets no such use,
  since every user other than `model`, the holder its rival names, depends on `model` as well; the
  crate stands on the domain it takes decisions on.
- **A use with no condition on decisions**: it would argue a crate of its own for the writer to
  stdout, which `design@knowledge-architect@a-copy-of-the-writer-per-crate` holds as a copy in
  `check`, `query`, `transcript`, `worktree-pool` and `history`, and which takes no decision; a crate with no decision has no design to record, which
  the domain criterion reads as the sign it is a part of another Component.

The grounds stay guidelines, per `design@agent-skills@component-criteria-are-guidelines`: a
Component cut out on none of them argues why at its head, under
`design@agent-skills@component-head-reasons-over-each-criterion`. The third rests on the shape of
`design@agent-skills@component-crate-mapping`, a Component being a crate.

**Relies on:**

- `design@agent-skills@component-criteria-are-guidelines`
- `design@agent-skills@component-crate-mapping`
- `design@knowledge-architect@cargo-reader-crate`
- `design@knowledge-architect@a-copy-of-the-writer-per-crate`

### The head that argues a Component's existence reasons over each default criterion and over the signals against a split, whether it follows or departs from each `##component-head-reasons-over-each-criterion`

For a Component the default criteria of `skill@knowledge-architect-component-creation@component-criteria`
cover, the head that argues its existence gives, for each criterion followed, why it pays for that
Component; for each one departed from, the argument against it there, or the cost accepted; and,
for the signals of `skill@knowledge-architect-component-creation@split-signals`, which were weighed
against cutting it out as a Component of its own, or against the split that made it, and why none
prevails. A criterion named with no reason, or a fact stated with no reason it pays, is not reasoned
over. The root and an intermediate Component, which the criteria do not cover, are outside the
rule.

`goal@design-is-recorded-with-its-arguments` constrains it: a decision recorded in an entry of its
own carries its argument and the alternatives that lost, so that a later session can tell what a
change costs without deriving the argument again. A Component's existence is such a decision, and a
split or a merge of it is the change a later session weighs, against the criteria and the signals
the project ships. The argument for a Component's existence reasons over the guidelines the project
ships, not only over the project's local circumstances, and keeps why a guideline followed paid and
the argument or the cost of one not followed. The criteria stay guidelines the head argues over,
never conditions it meets, per `design@agent-skills@component-criteria-are-guidelines`, so an argued
departure is no defect of the head. The nearest rival, a head that states the Component's purpose
alone and is required to argue over no criterion, leaves the session that weighs a split or a merge
no argument to defeat, which the goal rules out.

The rule is one of the shape rules on a head, delivered by
`path@agent-skills@fragments/head-shape.md`, per `design@agent-skills@one-home-for-head-rules`: the
decision-recording skill, which the writer of the head loads at step 3 of
`skill@knowledge-architect-component-creation@creation-procedure`, the decision-record reviewer and
the design-record auditor host it whole, and that step restates it in one sentence with its pointer.

**Relies on:**

- `design@agent-skills@component-criteria-are-guidelines`

### A Component that holds Rust code is one crate `##component-crate-mapping`

A split creates one crate for each Component it cuts out that holds Rust code in its own files, and
a Component is never a module directory inside a crate, `rejected@agent-skills@module-directory-component`.
The shape that admits a module directory rests on two rules of Cargo that
`path@agent-skills@docs/grounding/crate-boundaries.md` reads in the Cargo Book, a crate published on
crates.io cannot depend on a crate given only by a path, a dev-dependency excepted, and the resolver
refuses a dependency cycle outside dev-dependencies, and neither rule argues it:

- **A cycle.** A cycle that a split creates runs among the parts it cuts out: where a crate X is
  split, a part depending on another crate Y means X depended on Y, and Y depending on a part means
  Y depended on X, so a cycle through Y existed before the split and Cargo refused it. A split whose
  parts would depend on each other is, by `design@agent-skills@component-split-signals`, probably
  cut in the wrong place: its parts belong in one crate, or the split belongs on another axis.
- **A publication.** A publication the project would not make for one part alone is the cost that
  `design@agent-skills@split-cost-by-publication` weighs as low. The owner reported that the rules,
  applied to this repository, proposed a sane number of crates, with no Component as a module.

Every Component that holds Rust code has one shape, a crate, which leaves a session one shape fewer
to weigh in a split and to search for in a project, against no measured gain of the module shape.
What argues cutting code out as that crate is
`design@agent-skills@component-cut-grounds`; a second reason to change alone argues a module, as the
reading of one responsibility of
`design@agent-skills@one-responsibility-read-as-one-reason-to-change` and the module guidelines of
`design@agent-skills@module-split-guidelines` read it.

**Relies on:**

- `design@agent-skills@component-split-signals`
- `design@agent-skills@split-cost-by-publication`

### The cost of the crate a split creates is weighed by whether the project publishes `##split-cost-by-publication`

For a project that never publishes, the crate a split creates costs nothing, and its boundary is the
stronger isolation. For a project that publishes, or plans to, more crates can probably be counted a
low cost if Rust practice accepts many small published crates; the practice does accept them, as
gitoxide's crates read in `path@agent-skills@docs/grounding/crate-boundaries.md` show. The cost is a
publication of every crate a published crate depends on, a release in dependency order and a version
bump for each crate. The skill reads the publication status from the project's record, asks the
owner where the record states none, and weighs the project's policy without setting it, per
`goal@agents-get-a-complete-workflow`.

### A split is weighed against what it costs between its parts `##component-split-signals`

The skill and the fragment state the same signals, which a session judges: a split that needs many
new dependencies between its parts, creates a dependency cycle, or has every expected change cross
its boundary is probably cut in the wrong place. The expected changes count those the goals already
predict, not only those of the history. For the first two, the owner reported that a split
multiplying dependencies or creating a cycle is cut wrongly. The third derives from the grounds for
a Component of `design@agent-skills@component-cut-grounds`: a boundary every change crosses
separates no domain, and leaves no user that needs one side alone. The nearest rival splits on the
default criteria alone, which reads a ground for a Component in a unit and cuts it with no regard to
what the cut costs between the parts. The cost of the signals is that they are judged, never
computed, so two sessions can weigh one split differently. The rival reading of the third signal,
against the changes of the history alone, lost on its first use in real use: the session that
applied it counted past commits only, and kept in one Component two parts that the goals predicted
would change apart, as new consumers of one part needing nothing of the other.

**Relies on:**

- `design@agent-skills@component-cut-grounds`

### Where several Components contribute commands to one binary, the binary and its interface sit in a crate above them `##top-level-binary-crate`

That crate parses the arguments, applies the checks that can be made while parsing, and calls the logic the Components
expose as a typed API. Grouping the parsing, with the checks applied at parsing, gives the interface's decisions one
home, and the logic is mostly pulled from below. The parser's library stays out of the domain crates' interface, and a
frontend that is no command line gets a typed API. The rival,
the binary inside a domain crate, puts the interface's decisions in that crate's design, and forms a cycle with every
crate that contributes a command and depends on it. It is stated by the component-creation skill.

### A command's arguments are parsed in the crate nearest the binaries among those every binary offering it depends on `##command-parsed-nearest-the-binaries`

So a library flattened into binaries no shared crate sits above keeps its own parsing: parsed anywhere else, each binary
would declare its flags again, and the copies would drift. The rival, each Component parsing its own commands wherever a
shared crate sits above them and the binary flattening them, restates the interface's decisions in each domain crate. It
is stated by the component-creation skill.

### An intermediate Component is a directory of Components with no code of its own, and a decision on how the code of several Components is written goes to the lowest one enclosing them `##shared-code-decisions-go-to-the-lowest-enclosing-component`

An intermediate Component groups the Components nested under its directory. Its own files hold no
Rust code, so it is no crate, and
each Component nested under it that holds Rust code is a crate, per
`design@agent-skills@component-crate-mapping`.
A decision that shapes how the code of several Components is written goes to the design home of the
lowest intermediate Component enclosing them all, or to the root's where none encloses them all,
unless the principle standard of `design@agent-skills@principle-standard` admits it: a principle
goes to the root's principles home, per `design@model@design-principles`, its `**Constrains:**`
list naming the Components whose design it binds, so that its rule is stated once whatever
Components it binds, where a rule placed by the homes of the Components it binds was found stated
piecewise in three of them. Two decisions binding several Components are the root's whatever encloses them: a decision on their
shape, packaging or layout, as which Components exist and how they depend on each other, per
`design@agent-skills@dependency-decision-home`, whose argument extends to them: the layout is then
read in one place, at the cost of loading it on sessions outside the Components it binds; and a
principle stated for every Component of a kind, a property a Component has whatever part of the
project it belongs to and can gain or lose without moving, such as being published, since a
Component anywhere in the tree can gain it. The component-creation skill states what an intermediate
Component is, and point 3 of the decision-recording skill's rule on the owning Component places the
decision. How a reading reaches the intermediate's design is
`design@agent-skills@enclosing-design-read-at-grounding`. When one is created is
`design@agent-skills@no-installed-rule-on-when-an-intermediate-component-exists`.

The directories form a tree, so every set of Components has one lowest enclosing Component, and the
same decisions give the same homes in whatever order they were met. Its costs: a decision in the
lowest enclosing Component is loaded by the sessions of the other Components it encloses; and
moving a Component under or out of an intermediate Component moves the decisions whose lowest
enclosing Component changes.

The rivals lost:

- **No intermediate Component, every decision binding several Components in the root's design
  home.** It holds one shape fewer, and every principle shared by a subset is loaded by every
  session, since every change to code reads the root's design home, per
  `skill@knowledge-architect-development@ground-before-editing`, against
  `goal@projects-are-split-into-modular-units`, under which an agent reads one unit
  whole: a Component's design stays small enough for that.
- **An intermediate Component as a declared set of Components rather than a directory.**
  A Component is what the checker's manifest declares, a directory or the project's root. A
  directory over a declared set, which no goal ranks: the owner's ranking.
- **An intermediate Component that is a crate whose nested Components are its modules.** Its crate
  root holds Rust code, a public interface, a dependency list and a version, which an
  intermediate Component, holding no Rust code, excludes; and every dependency of one nested Component reaches every consumer of the
  crate. An intermediate
  Component without Rust code over it, which no goal ranks: the owner's ranking.


**Relies on:**

- `design@agent-skills@component-crate-mapping`
- `design@agent-skills@dependency-decision-home`
- `design@model@design-principles`

### The installed text states no occasion on which an intermediate Component is created `##no-installed-rule-on-when-an-intermediate-component-exists`

The installed text says what an intermediate Component is and which decisions it holds, per
`design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`, and names no
occasion on which a project creates one: a project argues one in its own design.

No occasion has an instance in use, and an instruction on how an agent behaves needs one, per
`design@agent-skills@behaviour-additions-need-real-use`. The rival, an occasion stated, has one
candidate with a ground in the record: a purpose the nested Components serve together, stated in
the intermediate Component's goals home and refined by their goals. It needs goals of a Component,
which `design@agent-skills@goals-home-at-the-root-only` excludes. Silence is kept over a guideline
that no use supports, since no guideline is better than a flawed one, and the first project that
creates one shows what works and why.

**Relies on:**

- `design@agent-skills@behaviour-additions-need-real-use`
- `design@agent-skills@goals-home-at-the-root-only`

### That a Component is bound by the design of every intermediate Component enclosing it is stated once, in the primer, for every reading of a design home `##enclosing-design-read-at-grounding`

A reading of a Component's design home, before a change or in a discussion, includes the design
homes of the intermediate Components enclosing it, as it includes the root's. The primer's section
on the project's documents states it, in one paragraph. Without it, the design an intermediate
Component holds binds code that no reading reaches: the texts that list the design homes a reading
names, the primer's subsection on the record of code, the development skill's grounding, the design
skill's loop step 1, the plan-execution skill's grounding of a slice and the design-conformance reviewer,
name the design home of the Component touched, and some the root's, and none of them would otherwise
name an intermediate Component's. An intermediate Component's heads bind the Components nested under
it as the root's bind the Components they concern, per
`design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`. The development skill, which names the
root's beside the Component's, restates the binding in one sentence with its pointer to the primer,
as `primer@where-knowledge-goes` admits.

One paragraph of the primer over a clause in each of those five texts, which no goal ranks: the
session's ranking. The five clauses state one fact five times, and a sixth list
written later would miss it; the paragraph costs a place in every session's load, which
`design@agent-skills@primer-limit` admits for what every reading of a design home meets.

**Relies on:**

- `design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`
- `design@agent-skills@primer-limit`

### A reading of the design before a change reads the root's principles home whole `##principles-read-at-grounding`

A reading of a Component's design before a change, or in a discussion, reads the whole principles
home of the project's root, `register@principle`, beside the design homes of the Component and of
the Components enclosing it. The primer's section on the project's documents states it, beside the
paragraph of `design@agent-skills@enclosing-design-read-at-grounding`, and the design skill's
grounding names the home. A principle binds every Component its `**Constrains:**` list names,
whatever Component holds the change, per `design@agent-skills@goals-bind`, so a reading of the
enclosing design homes alone misses a principle that binds the change from the root's home: the
root is where design crossing Components lives, per `design@model@design-principles`. The reading
keeps true the premise of `design@agent-skills@a-head-is-owed-by-an-entry-test` that every grounding
reads the design homes whole, since a design decision can sit in the principles home. It is no
member of `design@agent-skills@enclosing-design-read-at-grounding`, whose argument covers the design
of the Components enclosing the one touched, a tree the principles home is not part of. The record
search reads only the principles in its scope, per `design@query@seeded-selection`; the session's
reading is the whole home, read once, at a cost that grows with the count of principles, which the
principle standard of `design@agent-skills@principle-standard` keeps to rules whose argument states
their obligation.

**Relies on:**

- `design@agent-skills@goals-bind`
- `design@model@design-principles`

### A decision about how Components depend on each other belongs to the one Component it constrains, or to the root where it constrains more than one `##dependency-decision-home`

Which Components exist, and a decision about how Components depend on each other that constrains
more than one of them, such as one depending on another, are the root's design home's; a dependency
decision stays a head, never a principle under the principle standard of
`design@agent-skills@principle-standard`, since which Components exist and how they depend on each
other describes the project's built layout, one shape. A rule that one Component does not depend on
another constrains that Component's code alone, and is that Component's. The test is what the decision constrains: a dependency of one
Component on another gives the second a dependent and bars it from depending on the
first, while a rule against a dependency leaves the other Component free.

The rivals lost:

- **Every decision about dependencies in the root's design home.** A rule that binds one Component
  alone would be loaded by every session that reads the root's design home, per
  `skill@knowledge-architect-development@ground-before-editing`, outside the Component it binds,
  against `goal@projects-are-split-into-modular-units`, under which an agent reads
  one unit whole: a Component's design stays small enough for that.
- **The lowest Component enclosing every Component the decision constrains.** It keeps the root
  smaller, and moves every dependency decision among a group into the intermediate Component that
  encloses it, with the references to them. The root over it: the owner ranked every
  constraint crossing Components kept in one place, where the project's whole dependency constraints
  can be read, above a smaller root, which no goal ranks.

**Relies on:**

- `design@agent-skills@principle-standard`

### A shared test Component depends on the Components it tests, never the reverse, and holds the integrated tests that cross them, whose fixtures no unit test of a tested Component uses `##shared-test-component`

The skill offers it as a shape, not a rule: a Component that holds the integrated tests crossing
several Components, with their fixtures and oracles, and depends on them. An integrated test drives
the crates it tests through their public API, per `principle@integrated-test-through-public-api`.
The tested Components' own unit tests use none of its fixtures, so no Component dev-depends on it
from below. It serves, among others, a crate A whose tests need a crate B that already depends on
A.
thaum's testing crate has this shape, as `path@agent-skills@docs/grounding/crate-boundaries.md`
records. It centralises the tooling for integrated testing, such as fixtures and oracles, so that
crates neither duplicate fixtures nor reach into another's. Integrated tests moved out of the unit
tests, and sometimes out of the crates, test the public API rather than the internals. It avoids a
dependency cycle even among dev-dependencies, since such a cycle leaves unclear which crate is
responsible for what: `goal@projects-are-split-into-modular-units` has a target project split into
units that each serve one purpose. A condition that the crates share their testing tools without
depending on each other nearly always fails where a crate's own unit tests use the fixtures; keeping
the fixtures out of every unit test is what makes the shape reachable.

Its nearest rival, a dev-dependency from A back onto B, is admitted by Cargo and fails in A's unit
tests, which link two copies of A whose types do not match, as the same grounding file reads in the
Cargo Book and measures. Helpers behind a feature of A serve A's own tests and no test that needs B.

**Relies on:**

- `principle@integrated-test-through-public-api`
