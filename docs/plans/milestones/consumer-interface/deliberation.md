# The consumer interface: deliberation

The threads and the arguments of the design discussion that produced
`milestone@plans@consumer-interface`. Rounds R1 to R5 are named in the milestone document's section
"Status and audience". The owner's words are attributed, with their round; the verbatim words are
in the discussion's transcript, beside this file. Every thread lives here, since the milestone
document cites each one.

## Threads

### The consumer interface is what the goals name an intended consumer for; goals name the consumers and the use, never the items; everything else is internal `##consumer-interface-rule`

- **Proposed by** the owner, in R1: the interface offered to consumers is by default only what
  needs to be offered for the goals to be covered; an item enters it if a goal needs it, or if the
  goals support that it serves an intended consumer; the goals define a scope of intended use; the
  rest is internal, with no changelog entry, no version bump and no design head as an interface
  that clients see.
- **Final state**: approved. The owner agreed the shape with the session's refinement in R2, gave
  the two reasons of `argument@consumer-interface@arg-20`, and answered Q1 in the negative, as
  `argument@consumer-interface@arg-21` records. The checkpoint shown in the reply to R4 closed it on that
  word once the record search was done; R5 contested none of it.
- **Arguments that moved it**: `argument@consumer-interface@arg-1`,
  `argument@consumer-interface@arg-2`, `argument@consumer-interface@arg-8`,
  `argument@consumer-interface@arg-11`, `argument@consumer-interface@arg-12`,
  `argument@consumer-interface@arg-20`, `argument@consumer-interface@arg-21`,
  `argument@consumer-interface@arg-25`, `argument@consumer-interface@arg-31`; after the assembly,
  `argument@consumer-interface@arg-54` and `argument@consumer-interface@arg-55`, which add to the
  defeat of the nearest rival and change no decision.
- **Its shape**: the milestone document's "Decided design".
- **Relations**: `thread@consumer-interface@consumer-interface-record` records what this rule
  admits; `thread@consumer-interface@interface-terms` names it.

### The consumer interface is recorded in design heads: one in the root listing the Components in it, one per Component where part of it is, scope rulings admitted, and a status line in each crate's crate-level documentation `##consumer-interface-record`

- **Proposed by** the owner in R1 (a head at project level for which crates are in, and per crate
  for what part, with rulings by scope admitted); the session added, in the reply to R1, the status
  line in each crate's crate-level documentation, citing the head.
- **Final state**: approved, on the owner's word in R2, approving the thread. The search's corrections were
  closed on argument in the reply to R4, `argument@consumer-interface@arg-35`, and in the reply to
  R5, `argument@consumer-interface@arg-50`, both shown to the owner; the owner's R5 point 1 ruled
  that the newer words replace the earlier ones recorded in an issue,
  `argument@consumer-interface@arg-31`.
- **Arguments that moved it**: `argument@consumer-interface@arg-3`,
  `argument@consumer-interface@arg-13`, `argument@consumer-interface@arg-31`,
  `argument@consumer-interface@arg-32`, `argument@consumer-interface@arg-35`,
  `argument@consumer-interface@arg-42`, `argument@consumer-interface@arg-44`,
  `argument@consumer-interface@arg-47`, `argument@consumer-interface@arg-50`.
- **Rival weighed**: a manifest key declaring a Component internal, with a check that refuses a
  changelog entry in it; the session's default, heads only and a check later if entries keep
  leaking, which the owner's approval in R2 took. See the milestone document's "Losing alternatives".
- **Its shape**: the milestone document's "Decided design"; this repository's heads,
  `spec@consumer-interface@klarch-conformance`.

### Internal items are marked by scope, at crate or module level, never item by item `##internal-item-marking`

- **Proposed by** the owner in R1 as a doc comment on each internal item; the session proposed, in
  the reply to R1, marking by scope, an item comment kept for an exception inside an interface
  module.
- **Final state**: approved, on the owner's word in R2, approving the thread. The
  checkpoint of the reply to R4 adds that a crate's crates.io page states the status in words,
  citing nothing, `argument@consumer-interface@arg-35`.
- **Arguments that moved it**: `argument@consumer-interface@arg-4`,
  `argument@consumer-interface@arg-14`, `argument@consumer-interface@arg-35`.
- **Its shape**: the milestone document's "Decided design".

### "Consumer interface" names what an intended consumer is meant to use, "internal" the rest, and "public" keeps its Rust meaning `##interface-terms`

- **Proposed by** the owner in R1, who doubted the terms external/internal and stable/unstable;
  the session's default, in the reply to R1, was "consumer interface" and "internal".
- **Final state**: approved, on the owner's word in R2, approving the thread. The reply to R4
  closed on argument where the term is defined and how the installed text keeps one sense of
  "consumer", `argument@consumer-interface@arg-40`.
- **Arguments that moved it**: `argument@consumer-interface@arg-5`,
  `argument@consumer-interface@arg-15`, `argument@consumer-interface@arg-40`.
- **Its shape**: the milestone document's "Decided design".

### In this repository, a changelog entry and a bump class come only from a change of the consumer interface, entered at the path the consumer uses `##changelog-scope-by-interface`

- **Proposed by** the session in the reply to R1.
- **Final state**: approved, on the owner's word in R2, approving the thread.
  Three corrections were closed on argument in the reply to R4,
  `argument@consumer-interface@arg-36`, `argument@consumer-interface@arg-37` and
  `argument@consumer-interface@arg-38`, and one in the reply to R5,
  `argument@consumer-interface@arg-50`.
- **Arguments that moved it**: `argument@consumer-interface@arg-1`,
  `argument@consumer-interface@arg-16`, `argument@consumer-interface@arg-36`,
  `argument@consumer-interface@arg-37`, `argument@consumer-interface@arg-38`,
  `argument@consumer-interface@arg-49`, `argument@consumer-interface@arg-50`.
- **Its shape**: `spec@consumer-interface@klarch-conformance`, "Decided design".

### Entry test 1 of a design head reads the project's consumer interface, and a Migration entry names the design-record axis `##head-test-reads-the-interface`

- **Proposed by** the session in the reply to R1.
- **Final state**: approved, on the owner's word in R2, approving the thread;
  the Migration entry naming the design-record axis, on the owner's word in R5 point 3, approving it,
  with the owner's reason against a narrower pass, `argument@consumer-interface@arg-51`.
- **Arguments that moved it**: `argument@consumer-interface@arg-1`,
  `argument@consumer-interface@arg-7`, `argument@consumer-interface@arg-17`,
  `argument@consumer-interface@arg-33`, `argument@consumer-interface@arg-41`,
  `argument@consumer-interface@arg-51`.
- **Its shape**: `spec@consumer-interface@installed-rule`, "Decided design".

### A change to an internal item updates every caller in the same change, and keeps no shim, alias or near-duplicate `##internal-change-no-shim`

- **Proposed by** the session in the reply to R1, from the behaviour the owner reported in R1.
- **Final state**: approved, on the owner's word in R2, approving the thread. The
  reply to R4 closed on argument that a re-export a split keeps is no shim,
  `argument@consumer-interface@arg-39`.
- **Arguments that moved it**: `argument@consumer-interface@arg-1`,
  `argument@consumer-interface@arg-18`, `argument@consumer-interface@arg-29`,
  `argument@consumer-interface@arg-39`; after the assembly, `argument@consumer-interface@arg-53`,
  the owner's ruling on D2.
- **Its shape**: `spec@consumer-interface@installed-rule`, "Decided design".

### A command's printed output is internal unless a head names it part of the consumer interface `##command-output-scope`

- **Proposed by** the session in the reply to R1, taking the printed-output part of the question
  `issue@knowledge-architect@command-output-is-not-declared-a-contract` parks.
- **Final state**: approved, on the owner's word in R2, approving the thread. The reply to
  R4 closed on argument that the issue is narrowed to the machine-readable forms,
  `argument@consumer-interface@arg-43`.
- **Arguments that moved it**: `argument@consumer-interface@arg-19`,
  `argument@consumer-interface@arg-43`.
- **Its shape**: `spec@consumer-interface@klarch-conformance`, "Decided design".

### The core rule is installed for every target project now; a shipped release and changelog procedure is later work `##installed-or-local-scope`

- **Proposed by** the owner in R1, mid-turn: the instructions apply to target projects too, and may
  make sense only once the generic parts of the publishing and changelog skills are installed.
  The session split the point in two in the reply to R1, `argument@consumer-interface@arg-10`, and
  asked Q2: whether taking in the generic release and changelog procedure is part of this work or a
  later goal, with the default later, the core rule shipping first.
- **Final state**: approved, on the owner's word in R2: shipping the release and changelog skills
  is left for later, and Q2 is kept for later. The owner agreed the milestone's shape in R5.
- **Arguments that moved it**: `argument@consumer-interface@arg-6`,
  `argument@consumer-interface@arg-10`, `argument@consumer-interface@arg-46`.
- **Its shape**: the milestone document's "Decided design" and "What the work is".

### Goal-setting's first step asks whom the project serves, with what service and under which conditions, as guidance, never as a binding rule `##consumer-goals-asked-at-goal-setting`

- **Proposed by** the owner in R2: a target project must be told that its goals need to answer who
  the project serves, what service it provides and under which conditions it is expected to keep
  those promises, with a warning that without that scope agents judge the consumer interface too
  large; the owner proposed a few paragraphs in the setup skill. The session argued, in the reply
  to R2, for goal-setting's step 1 instead, with a draft of the text.
- **Final state**: approved. The owner ruled in R3 that it belongs in the goal-setting skill and
  that the proposed text looks right. The reply to R4 reopened it on a recorded decision,
  `argument@consumer-interface@arg-34`, with the default of questions with an explanation and no
  binding "must"; the owner agreed in R5 point 4 and said the questions were never meant as binding
  rules, only as guidance on what the goals are expected to answer,
  `argument@consumer-interface@arg-52`.
- **Arguments that moved it**: `argument@consumer-interface@arg-22`,
  `argument@consumer-interface@arg-23`, `argument@consumer-interface@arg-24`,
  `argument@consumer-interface@arg-29`, `argument@consumer-interface@arg-34`,
  `argument@consumer-interface@arg-52`.
- **Rival**: the owner's shape, paragraphs in the setup skill; see
  `spec@consumer-interface@installed-rule`, "Losing alternatives".
- **Its shape**: `spec@consumer-interface@installed-rule`, "Decided design".

### An existing project meets the consumer scope at its pin move, through a Migration entry asking for its consumer interface head, and the whole-set goal review is unchanged `##consumer-scope-in-goal-review`

- **Proposed by** the owner in R3: the question might need to be considered by the goal audit
  procedure, which the owner was less sure of. The session read it as the review of the whole goal
  set, since the project audit has no goal axis, and put shapes A and B in the reply to R3.
- **Final state**: approved, on the owner's word in R4: the owner confirmed that they meant the review of the whole
  goal set, and approved shape A.
- **Arguments that moved it**: `argument@consumer-interface@arg-26`,
  `argument@consumer-interface@arg-27`, `argument@consumer-interface@arg-28`,
  `argument@consumer-interface@arg-33`.
- **Rival**: B, a check of the whole-set review; see `spec@consumer-interface@installed-rule`,
  "Losing alternatives", and the milestone document's premortem, cause 2.
- **Its shape**: `spec@consumer-interface@installed-rule`, "Decided design".

### The decision that the maintenance tool includes a published crate's internals rather than an export is argued again in this repository's conformance, and reversed there if its ground falls `##xtask-reaches-internals`

- **Proposed by** the session in the reply to R4, from the record search's verdicts on
  `design@knowledge-architect@internals-included-not-exported` and
  `rejected@knowledge-architect@helper-exported-from-a-published-library`.
- **Final state**: approved, on the owner's word in R5, approving that the two entries are argued again.
- **Arguments that moved it**: `argument@consumer-interface@arg-45`.
- **Its shape**: `spec@consumer-interface@klarch-conformance`, "Decided design".

## Arguments

### The owner's report of the behaviour the rule answers `##arg-1`

R1, the owner. Bears on `thread@consumer-interface@consumer-interface-rule`,
`thread@consumer-interface@internal-change-no-shim`,
`thread@consumer-interface@head-test-reads-the-interface` and
`thread@consumer-interface@changelog-scope-by-interface`. The owner reported that agents have a
hard time telling the public API consumers use and rely on from the rest, as in a Python project
where a consumer can reach everything; that they build too much backward compatibility, refuse to
change anything, or add functions with close to duplicated behaviour and implementation; that
changelogs gain entries no consumer should be affected by; that various "interfaces" gain design
heads that might not be warranted; and that the workflow's nudge to split into crates makes many
items public in Rust's sense that are not intended for real external consumers. The owner reported
in the same message that the klarch workflow already reduces most of this behaviour, but does not
remove all of it: a report of sessions in target projects, this one included. `argument@consumer-interface@arg-53` records the owner's later report on the same
behaviour.

### What enters the interface follows from the goals and an intended consumer `##arg-2`

R1, the owner. Bears on `thread@consumer-interface@consumer-interface-rule`. The external API is by
default only what needs to be external for the goals to be covered; an item enters it if a goal
needs it, or if the goals support that it serves an intended consumer. "Intended" matters because
a project cannot control who uses it and how, so the goals must define a scope of intended use.
The owner's examples: every subcommand and option of the `klarch` binary, the gates and mutate
libraries, what an extension writer needs, and later a part of the planned agent-bundler crate
under a goal the owner will draft. `knowledge-architect-git` is the owner's example of an internal
crate: published only as part of the modular layout the workflow encourages, not under a goal of
offering a stable Rust API to operate a git repository.

### Where the interface is recorded `##arg-3`

R1, the owner. Bears on `thread@consumer-interface@consumer-interface-record`. What is external is
argued and recorded in design heads, at project level for which crates are in, and per crate where
applicable for what part of one is; a ruling by scope, such as everything of a module, is
possible.

### Internal items carry no entry, no bump and no head, and say so `##arg-4`

R1, the owner. Bears on `thread@consumer-interface@internal-item-marking` and
`thread@consumer-interface@changelog-scope-by-interface`. The rest is internal, subject to no
changelog entry, no version bump and no design head as an interface clients see; such public
functions should be marked explicitly, in their doc comments, as no stable API to rely on.

### The words the owner doubted `##arg-5`

R1, the owner. Bears on `thread@consumer-interface@interface-terms`. The owner was unsure that
external/internal are the best terms, and said stable/unstable may be wrong too, since "unstable"
implies that the item will stabilize, which is not the meaning.

### The rule bears on target projects, and maybe on the publishing skills `##arg-6`

R1, the owner, mid-turn. Bears on `thread@consumer-interface@installed-or-local-scope`. The owner
said these instructions would apply to target projects as well as to this repository, and that
this may only make sense if the generic parts of the publishing and changelog skills start being
installed.

### The installed text never says what a project's public interface is `##arg-7`

Reply to R1, the session. Bears on `thread@consumer-interface@head-test-reads-the-interface`.
Session's words: "The installed text never says what a project's public interface is. It has no
word on semver, deprecation or backward compatibility." Entry test 1 reads "reversing it would
change **an interface others consume**: a type or a signature that crosses the boundary of a
separately built unit…"; "Read literally, every `pub` item of every crate in a multi-crate
workspace passes. That would explain the interfaces that are gaining heads." The code-claims
reviewer and the design skill's contract test use the same undefined "others" or "consumer";
component-creation counts "the consumers outside it that the project's record names".

### The adopting projects depend on four crates alone `##arg-8`

Reply to R1, the session. Bears on `thread@consumer-interface@consumer-interface-rule` and
`thread@consumer-interface@consumer-interface-record`. A grep of the `Cargo.toml` files of the three
adopting projects on the owner's machine: rootpoint depends on `knowledge-architect` and
`knowledge-architect-gates`; ventus on those and `knowledge-architect-mutate`; thaum on
`knowledge-architect`, `knowledge-architect-mutate` and `knowledge-architect-testing`. "No project
depends on `git`, `cargo-reader`, `model`, `query`, `transcript`, `worktree-pool` or `create`. This
matches your list exactly." The command that re-takes it, from the repository's parent directory:
`grep -rhoE "^knowledge-architect[a-z-]*\s*=" --include=Cargo.toml <project>`.

### The git principle's clause loses its ground `##arg-9`

Reply to R1, the session. Bears on `thread@consumer-interface@consumer-interface-rule`. Session's
words: "`principle@an-operation-in-git-s-terms-is-the-library-s` says *a function stays public
whether or not a crate of the workspace calls it*, and cites `rejected@knowledge-architect@narrowing-instead-of-documenting`.
That rejected entry rests on outside consumers. Under your proposal `git` has none, so that clause
loses its ground. The main rule of the principle still stands."

### The core rule needs no shipped release procedure `##arg-10`

Reply to R1, the session. Bears on `thread@consumer-interface@installed-or-local-scope`. Session's
words: "The core rule applies to every target project now." It acts through text already
installed: entry test 1, the code-claims reviewer, component-creation and the retrocompat
behaviour. "The changelog and version-bump consequences only matter where a project has a
versioning policy. Today only this repository has one." Shipping them means taking in the generic
release and changelog procedure under `goal@generic-tools-and-procedures-are-shipped`, the owner's
choice, a separate thread on which nothing in the core rule waits.

### The Rust convention loses to the scope goal and to a published crate that disclaims its API `##arg-11`

Reply to R1, the session. Bears on `thread@consumer-interface@consumer-interface-rule`. The nearest
rival is the Rust convention that everything a published crate exposes is under semver.
`goal@serves-one-kind-of-project` already says that use outside the intended scope is "admitted and
never owed". Prior art: the README of `find-msvc-tools`, read in the local cargo registry, says the
crate is "primarily for use by the `cc` crate and not intended for external use (except as a
transitive dependency). This crate may make major changes to its APIs or be deprecated without
warning."

### A goal names the consumer and the use, a head names the items `##arg-12`

Reply to R1, the session. Bears on `thread@consumer-interface@consumer-interface-rule`. Goals cite
no code, by rule 8 of goal-setting's standard. The current goals may already name every intended
consumer of this repository: `goal@projects-add-their-own-checks` the extension API,
`goal@generic-tools-and-procedures-are-shipped` the gates and mutate libraries, and the workflow
goals every command and option, so no new goal is needed until the agent bundler's.

### The status line goes where an agent editing the crate reads `##arg-13`

Reply to R1, the session. Bears on `thread@consumer-interface@consumer-interface-record`. Session's
words: the one-line status in each crate's crate-level doc, citing the head, "because the
crate-level doc is what an agent editing the crate actually reads." The rival, a manifest key such
as `[components.git] consumer-interface = false` with a check refusing changelog entries in an
internal crate, is a checker feature for every project: "My default is heads only, and a check
later if entries keep leaking."

### Marking by scope keeps the default the owner stated `##arg-14`

Reply to R1, the session. Bears on `thread@consumer-interface@internal-item-marking`. A sentence on
every item "loses because an item added without the sentence reads as interface, and the default
you stated is the reverse." `#[doc(hidden)]` is out: `rejected@check@doc-hidden-test-items` says it
"publishes a second contract that nothing states".

### "Public" already has its Rust meaning `##arg-15`

Reply to R1, the session. Bears on `thread@consumer-interface@interface-terms`. "Public" has its
Rust meaning in the record (`design@knowledge-architect@api-facade`,
`principle@integrated-test-through-public-api`), so reusing "public API" would collide; "stable"
suggests the item will later become stable. "Consumer interface" includes commands, options, the
manifest and documented output, which "API" does not fit; "internal" matches the `cc` prior art.
Rivals: "supported" suggests a support service; "contract" already names a function's caller
obligations and a README's contract.

### This repository's changelog follows the interface `##arg-16`

Reply to R1, the session. Bears on `thread@consumer-interface@changelog-scope-by-interface`.
Entries and bump classes come only from changes to the consumer interface; a re-exported item is
entered only at the path the consumer uses; manifest keys, entered in `model` today, belong to the
tool's interface, so to `cli`; lockstep is unaffected. The session's example of the path, `check`,
and its "empty sections" were corrected after the search, by `argument@consumer-interface@arg-36`
and `argument@consumer-interface@arg-37`.

### An interface between internal Components earns no head by test 1 `##arg-17`

Reply to R1, the session. Bears on `thread@consumer-interface@head-test-reads-the-interface`.
Session's words: "A type that crosses a crate boundary between two internal Components earns no
head by test 1, since reversing it is a mechanical migration made in the same commit. Test 2 can
still catch it. The design skill's contract test keeps 'other Component': that test is about the
scope of a piece of work, not about what the project promises consumers."

### The instruction against shims rests on the owner's report `##arg-18`

Reply to R1, the session. Bears on `thread@consumer-interface@internal-change-no-shim`. A new
installed instruction, probably in the development skill: a change to an internal item updates
every caller in the same change, with no compatibility shim, deprecated alias or near-duplicate
function. Its evidence is the owner's report of the behaviour, observed here and in Python
projects, and it goes through the agent-configuration admission standard.

### Printed output is internal unless a head names it `##arg-19`

Reply to R1, the session. Bears on `thread@consumer-interface@command-output-scope`. "Command
output is internal unless a head names it as part of the consumer interface, such as the verdict
line and the exit codes. Which data gets a machine-readable form stays with that issue."

### Items stay out of the goals `##arg-20`

R2, the owner. Bears on `thread@consumer-interface@consumer-interface-rule`. The exact items must
not and cannot be included in a goal, because goals must stand for a skeleton project, and goals
must not need to change when such items are added or changed.

### An item enters with a goal that supports it `##arg-21`

R2, the owner, answering Q1, whether any intended consumer is planned for `query`, `transcript`,
`worktree-pool` or `create` as libraries: no; it would not bear on the current work in any case,
since items enter the consumer interface when a goal supporting them enters the project. Bears on
`thread@consumer-interface@consumer-interface-rule`.

### A target project must be told what its goals need to answer `##arg-22`

R2, the owner. Bears on `thread@consumer-interface@consumer-goals-asked-at-goal-setting`. For these
rules to function in a target project, its goals must state the intended usage and consumers. The
owner judged it not very critical, since goals naturally tend to cover these ideas, and named
three clear goal candidates: who the project serves, what service it provides, and under which
conditions it is expected to fulfil these promises, as a scope. A project, a new one especially,
must still be informed that its goals need to answer such questions well enough to argue the
consumer interface from them, with the warning that without enough scoping agents might judge too
large a surface. The owner proposed a few paragraphs in the setup skill, holding the three
questions.

### Setup hands goal-setting the questions; a second list would drift `##arg-23`

Reply to R2, the session. Bears on
`thread@consumer-interface@consumer-goals-asked-at-goal-setting`. Setup does not ask for goals
itself; it hands off in one sentence: "The project states its goals in the root's goals home: run
`skill@knowledge-architect-goal-setting` with the owner." Step 1 of
`skill@knowledge-architect-goal-setting@drawing-out-intent` already carries three questions, two of
which the owner's overlap: "Setup paragraphs would make a second home for overlapping questions,
and the two lists would drift apart."

### Goal-setting runs on more occasions than setup `##arg-24`

Reply to R2, the session. Bears on
`thread@consumer-interface@consumer-goals-asked-at-goal-setting`. Goal-setting runs each time a
goal is stated later, such as the agent bundler's, which is how an item enters the consumer
interface, and at the review of the whole goal set an existing project goes through when it adopts.
"Setup runs once. A project whose first goals miss the consumer scope would get the warning at no
later occasion."

### An item no goal covers goes to goal-setting, never to a head on intent `##arg-25`

Reply to R2, the session. Bears on `thread@consumer-interface@consumer-interface-rule`. Under the
rule, an item no goal covers is internal; if the owner wants it in the consumer interface, the route
is drafting a goal under goal-setting, "never writing a head that declares the item to be interface
on intent alone. That follows from the installed rule *The owner's intent earns no head of its
own*", so it is stated in the installed text beside the rule, with no new decision.

### The goal review might need the question `##arg-26`

R3, the owner. Bears on `thread@consumer-interface@consumer-scope-in-goal-review`. The owner said
the question might need to be considered by the goal audit procedure, and was less sure of this.

### The pin move is the occasion, through work the project owes anyway `##arg-27`

Reply to R3, the session. Bears on `thread@consumer-interface@consumer-scope-in-goal-review`. An
existing project already has its goals, so the new step 1 reaches it only when it next sets goals,
and `design@agent-skills@audit-triggers` admits an occasion "whose own work needs the record read
under the rules, never on a period". Shape A: the release that ships the rule carries a Migration
entry asking each project to write its consumer interface head or heads, argued from its goals;
writing that head reads the goals for consumer scope; where they name no consumer, the work goes to
goal-setting, where step 1 applies. "Without that head, the rule makes the project's consumer
interface empty. So the Migration entry is needed anyway, and it brings the goal check along at no
extra cost."

### A whole-set review check has no real-use evidence and costs a full review `##arg-28`

Reply to R3, the session. Bears on `thread@consumer-interface@consumer-scope-in-goal-review`. Shape
B, an `intent` finding of the goal reviewer's whole-set mode for a goal set that does not say whom
the project serves, with what and under which conditions. It predicts a behaviour nobody has
observed, and `design@agent-skills@behaviour-additions-need-real-use` parks a predicted behaviour as
an issue; the owner also judged the item not critical. Triggering it at the pin move would name the
whole-set review in the Migration entry, so every adopting project runs a full review for one
coverage question, the trade `design@agent-skills@audit-triggers` refuses for the default criteria
of a Component. What would bring B back: a consumer interface argued on a goal set too thin to
support it, found after it passed the work that wrote it, named as a premortem cause.

### The owner's report is the real-use evidence of the two behaviour additions `##arg-29`

Reply to R3, the session. Bears on `thread@consumer-interface@internal-change-no-shim` and
`thread@consumer-interface@consumer-goals-asked-at-goal-setting`. The same head that blocks B
governs the instruction against shims and step 1's warning; the owner's report counts as real-use
evidence: the shims and near-duplicates seen, the polluted changelogs, and the heads on interfaces
no consumer uses. The mechanism, in one sentence: "agents treat every item the language makes
reachable as consumed, because no text says which items intended consumers use." The owner did not
contest it.

### The code-split scout's corrections of the file list `##arg-30`

Reply to R4, the session relaying `agent@knowledge-architect-code-split-scout`, checked against the
tree. Bears on `thread@consumer-interface@head-test-reads-the-interface`,
`thread@consumer-interface@consumer-interface-rule` and
`thread@consumer-interface@command-output-scope`. No split is needed, and making `git`,
`cargo-reader` and the others internal leaves their purpose heads true. The fragment
`path@agent-skills@fragments/head-entry-tests.md` is installed in five texts, the primer, the
decision-recording and design skills, `agent@knowledge-architect-decision-record-reviewer` and
`agent@knowledge-architect-design-record-auditor`, and `path@agent-skills@fragments/losing-alternatives.md`
also in the two agents, per `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs`. Closing or narrowing
the git issue and the command-output issue touches the texts that cite them. The installed design
skill is 76320 bytes, while a file of 77373 bytes was refused a whole read, so lengthening the
fragment may push it past the cap: measured after the install.

### The owner's newer word replaces the item-by-item opt-in `##arg-31`

Reply to R4, the session, point 1; R5, the owner. Bears on
`thread@consumer-interface@consumer-interface-rule` and
`thread@consumer-interface@consumer-interface-record`.
The issue `no-head-states-which-public-items-a-consumer-may-rely-on`, since closed, recorded the
owner's earlier word that the opt-in is item by item and binds once documented as more stable, and
that the line was to be drafted as a goal. In this discussion the owner ruled that a ruling may
cover a scope, that "stable" is the wrong word, and that goals name consumers, never items. The
session's default: the newer word replaces the older one, and the work closes the issue, whose own
closing condition is the head and the versioning rewrite planned here; the goal part is answered,
since the root head argues each crate from a goal and drafts one where a crate has none. The owner,
R5 point 1: the newer words indeed replace those of that time.

### Whether an extension needs `model` `##arg-32`

Reply to R4, the session, point 2. Bears on `thread@consumer-interface@consumer-interface-record`.
`issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` records the owner's
hedged view that a narrow view in `check` may not be needed "unless the cost of recommending that
an extension depend on `knowledge-architect-model` is too high". Making `model` internal closes that
option, so the issue stays open with the narrow view as its direction; the session's default was
`model` internal, since the owner did not list it and thaum's extension depends only on
`knowledge-architect` and `-testing`. The owner's question in R5 and the session's measurement,
`argument@consumer-interface@arg-49` and `argument@consumer-interface@arg-50`, settled what an
extension reads.

### Narrowing entry test 1 owes the design-record axis at the pin move `##arg-33`

Reply to R4, the session, point 3. Bears on `thread@consumer-interface@head-test-reads-the-interface`
and `thread@consumer-interface@consumer-scope-in-goal-review`. Narrowing test 1 changes a rule every
existing head must meet: a head that earned its place only through test 1, on an interface between
internal crates, now fails the entry tests. `design@agent-skills@audit-triggers` then has the
Migration entry name the design-record axis; the rival, repairing each head only when a later
change touches it, is `rejected@agent-skills@head-repaired-only-when-touched`, and nothing new argues
for it. `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` names this
change as its re-entry point; designing that narrower pass would widen this work. Default: the
full axis in the Migration entry, the narrower pass left to its issue.

### A "must" in goal-setting alone is the rival a recorded head rejected `##arg-34`

Reply to R4, the session, point 4. Bears on
`thread@consumer-interface@consumer-goals-asked-at-goal-setting`.
`design@agent-skills@goal-standard-rules`: "The drafter writes to it and the reviewer judges by
it". A rule on goals stated only in goal-setting, which the reviewer never applies, is the rival
that head rejected, and shape A leaves the reviewer unchanged. Default: step 1 keeps questions with
an explanation, replacing "The goals must answer the first three well enough that…" with "The
answers to the first three are what the project's consumer interface is argued from: … Where the
goals leave them out, agents judge the interface too large: …". The rival, a real rule in the goal
standard, reverses the owner's choice of A.

### `check` is internal too, and the installed text's names are interface `##arg-35`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@internal-item-marking`. Consumers reach the extension items through
`knowledge_architect::extension` in `cli`, and through what `testing` re-exports of `check`'s
module `run`, per
`design@knowledge-architect@the-binary-crate-keeps-the-package-name`, and thaum depends on neither
`check` nor `model`. The consumer interface crates: `knowledge-architect` (cli), `testing`, `gates`,
`mutate`. Also in the interface: the installed text's skill names, agent names and section slugs,
which a project's own text cites; `rejected@agent-skills@head-rules-one-fragment` is kept by test 1
for that reason. A crate's crates.io page cites nothing, since every CRATES-IO.md is citation-free
at the level `all` of knowledge-architect.toml, so its status line is in words.

### The re-exported item is entered at `cli`'s path `##arg-36`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@changelog-scope-by-interface`. "My example in
#changelog-scope-by-interface was wrong. A re-exported item is entered at the path the consumer
actually uses, which is `cli`, not `check`."

### An internal crate's changelog holds no section for a version with no entry `##arg-37`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@changelog-scope-by-interface`. "I had written 'empty sections', but
`design@model@absent-version-section` refuses those."

### An internal change a consumer meets is entered in the interface crate `##arg-38`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@changelog-scope-by-interface`. "No changelog entry follows from where the
code lands. An internal change that changes what a consumer meets, such as a `git` change that
alters a check's verdict, is entered in the interface crate. This is the existing rule of
`design@knowledge-architect@entry-owning-component`, kept."

### A re-export a split keeps is no shim `##arg-39`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@internal-change-no-shim`. "A re-export that a split keeps under
`design@agent-skills@split-reach-rule` is not a shim: it exists so the move lands in commits that
hold only the move. The instruction says so in its own words."

### "Consumer" gets one meaning in the installed text `##arg-40`

Reply to R4, the session, decided by the record. Bears on `thread@consumer-interface@interface-terms`.
The fragment of the owning Component calls a Component that depends on another "a consumer of its
interface"; `design@agent-skills@term-defined-at-first-load` asks for the senses of a word to be kept
apart, so those passages say "dependent" instead. The term is defined in the head-entry-tests
fragment, which the primer delivers, with no separate coined terms entry.

### the fragment of losing alternatives is not edited `##arg-41`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@head-test-reads-the-interface`. "It says 'as entry test 1 … defines it',
so it picks up the new definition without a change. That keeps
`issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`
on its own re-entry point."

### The consumer interface head is an ask `##arg-42`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@consumer-interface-record`. "The installed rule relies on goals that name
consumers, and on a head that lists the interface. Under `principle@ask-by-reliance` that makes it
an ask: it is stated where asks are stated, and read at adoption and at each pin move."

### Two issues are narrowed, not closed `##arg-43`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@consumer-interface-rule` and `thread@consumer-interface@command-output-scope`.
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` stays open,
narrowed: two searchers showed that its closing condition asks more than whether outsiders rely on
`git`. `issue@knowledge-architect@command-output-is-not-declared-a-contract` is narrowed to the
machine-readable forms.

### Heads argued from outside consumers or from an entry's cost are argued again `##arg-44`

Reply to R4, the session, decided by the record. Bears on
`thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@changelog-scope-by-interface`. Re-argued in the conformance slice,
because their argument rested on outside consumers or on the cost of a changelog entry:
`design@query@a-function-takes-a-configured-manifest`, which cites an intent of the owner not yet
drafted as a goal; `design@knowledge-architect@changelog-per-published-crate`, whose example reader
depends on `git` or on `gates`, and `git` is internal;
`design@check@the-facade-publishes-what-a-consumer-needs`: "no goal names 'a frontend that is no
command line', and `create` is internal"; `design@knowledge-architect@facade-role-modules-per-kind-of-use`,
which names `check`'s kinds of consumer and leaves out `testing`; the wording of `design@model@model-facade`;
the git principle's clause; the scope of
`rejected@knowledge-architect@narrowing-instead-of-documenting`.

### The ground of the maintenance tool's includes falls under the rule `##arg-45`

Reply to R4, the session. Bears on `thread@consumer-interface@xtask-reaches-internals`.
`design@knowledge-architect@internals-included-not-exported` and
`rejected@knowledge-architect@helper-exported-from-a-published-library` argue against exporting a
helper for the maintenance tool on the ground that "An export joins the library API of a published
crate, a surface whose every change" costs an entry and a bump. Under the new rule an export from an
internal crate costs neither, so that ground falls. Default: the conformance slice argues the
question again; the ground that remains is that nothing becomes public for a consumer outside the
facade's purpose; if that does not hold, the head is reversed there, under the reversal procedure,
and goes to the owner only if it turns out to be a fork.

### The work takes the full path, as two slices `##arg-46`

Reply to R4, the session. Bears on `thread@consumer-interface@installed-or-local-scope`. The
contract test fails: every adopting project gains new things to rely on, the consumer interface
head, a new ask and an audit pass at its pin move. Slice 1 is the installed text; slice 2 this
repository's conformance, since it applies what slice 1 installs, "and the size of its
re-arguments warrants a branch of its own". The owner agreed the milestone's shape in R5.

### Neither scout signal on a file too large to read is taken `##arg-47`

Reply to R4, the session. Bears on `thread@consumer-interface@consumer-interface-record`. The size
of `path@agent-skills@CHANGELOG.md` is outweighed by the heads that fix its shape and by the review
reading only its `Next release` section; the size of the agent-skills design subdocument
project-configuration.md is left to the notice of `cargo klarch worklist --out` at planning, per
`design@agent-skills@record-split-found-by-a-command`.

### The premortem's five causes `##arg-48`

Reply to R4, the session. Bears on every thread the milestone document's premortem names. The
causes and their verdicts are the milestone document's section "Premortem"; "No acceptance
criterion is admitted. None of these causes is both silent and checkable only on the built code."

### Does an extension read the `Model`? `##arg-49`

R5, the owner, point 2. Bears on `thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@changelog-scope-by-interface`. The owner asked whether extensions need to
read the `Model` object to produce their findings, and asked the session to look at how thaum, the
only existing extension, does it.

### What thaum reads is interface at `knowledge_architect::`, every public method included `##arg-50`

Reply to R5, the session, after the committed transcript ends: this item is its whole record. Bears
on `thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@changelog-scope-by-interface`. Measured in thaum: its Rust source names
`knowledge_architect::Model` (`Model::from_documents`, `Model::build`), `knowledge_architect::Finding`,
`knowledge_architect::Document`, `knowledge_architect::Manifest`, `knowledge_architect::document::rs::parse`
and items of `knowledge_architect::extension`, and calls `model.documents()` and
`model.canonical_with()`; its `Cargo.toml` files name only `knowledge-architect`, `-testing` and
`-mutate`. `cli` re-exports the four types,
`pub use check::{Document, Finding, Manifest, Model, CHECKER_VERSION, MANIFEST_NAME};` in
`path@cli@src/lib.rs`. So the four types are consumer interface at the path `knowledge_architect::…`;
the `model` and `check` crates stay internal, since no consumer names them in a `Cargo.toml`; a
re-export carries every public method of the type, so a change to a method of `Model` in `model`
changes the consumer interface and owes an entry in `cli`'s changelog, under the rule already agreed;
where only part of a re-exported type should be interface, as the entity table and the anchors, a
narrower ruling is needed, which
`issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` holds open. "This changes
no thread. It confirms #changelog-scope-by-interface on a real consumer." The rival, `model` as a
consumer interface crate, loses because no consumer depends on that crate. The command that
re-takes the counts, in thaum: `grep -rhoE "knowledge_architect::(Model|Manifest|Finding|Document)\b" --include=*.rs .`.

### A narrower audit pass would not prune failing entries well `##arg-51`

R5, the owner, point 3. Bears on `thread@consumer-interface@head-test-reads-the-interface`. The
owner agreed to name the full design-record axis, and said they did not think that, in this case, a
narrower pass would apply very well to prune failing entries.

### The questions are guidance, never binding rules `##arg-52`

R5, the owner, point 4. Bears on `thread@consumer-interface@consumer-goals-asked-at-goal-setting`.
The owner agreed, and said the questions were never meant as binding rules, only as guidance on
which questions the goals are expected to answer.

### The behaviour is seen in sessions in target projects `##arg-53`

The owner's ruling on D2 of the milestone document, after the assembly. Bears on
`thread@consumer-interface@internal-change-no-shim`. The owner reported that, in sessions in
target projects of knowledge-architect, they regularly had to stop agents from building shims and
backward compatibility for interfaces used only internally. This is the real use, per
`goal@the-workflow-improves-through-real-use`, that the instruction against shims rests on, per
`design@agent-skills@behaviour-additions-need-real-use`; the Python projects of
`argument@consumer-interface@arg-1` are no target projects, and are no part of that evidence.

### Documented exceptions to semver are normal, and Rust declares its own `##arg-54`

After the assembly, the owner, grounded by the session in its sources. Bears on
`thread@consumer-interface@consumer-interface-rule`. It is normal for a project to have documented
exceptions to semver: Rust itself declares classes of changes that break code as allowed in minor
releases. So the rival is not "everything a published crate exposes is under semver" but semver for
every public item, with documented exceptions. The sources:

- RFC 1105, "API evolution", https://rust-lang.github.io/rfcs/1105-api-evolution.html, proposes that
  "all major changes are breaking, but not all breaking changes are major", and classes adding a
  public item as minor: "Note that adding new public items is currently a breaking change, due to
  glob imports", and "This is considered a minor change because under the principles of this RFC",
  the glob imports could have been written as explicit `use` statements. Its principle: "the same
  code should be able to run against different minor revisions", and "Minor changes should require
  at most minor amounts of work upon upgrade."
- RFC 1122, "Language semver", https://rust-lang.github.io/rfcs/1122-language-semver.html, proposes
  "that minor releases may only contain breaking changes that fix compiler bugs or other type-system
  issues", and says of underspecified language semantics: "This may cause some existing code – and
  in particular existing unsafe code – to break or become invalid."

The owner's account was that Rust breaks, in minor releases, code whose shape serves little purpose
to a developer working normally. RFC 1105 says that of the glob import, which an explicit `use`
avoids. RFC 1122's ground is narrower: it admits a breaking change in a minor release to fix a
compiler bug, a soundness hole or a type-system issue, and, in rare cases, "a breaking change that
is not a soundness problem or compiler bug, but rather correcting a defect in design. Such cases
should be rare." Neither is a change made for a code shape of little use.

### Semver only for documented items fits a project of one purpose; semver with exceptions fits a project of many users `##arg-55`

After the assembly, the owner. Bears on `thread@consumer-interface@consumer-interface-rule`. Two
shapes follow from `argument@consumer-interface@arg-54`: semver for every public item, minus
documented exceptions, Rust's shape; or semver only for documented items, everything else internal,
this milestone's. The owner argued that semver only for documented items is more natural for a
project that serves a specific purpose and use case, and that Rust serves many different users,
shapes and environments and is very large, so that maintaining the documentation of what is public
would be the harder method there. The session links this to the rule: a project of a specific
purpose is one whose goals name its consumers and their use, which is what the rule argues its
consumer interface from.

### Per-crate semver promises cannot be kept in a project split into many crates `##arg-56`

After the assembly, the owner. Bears on `thread@consumer-interface@consumer-interface-rule`. The
owner argued, as the owner's view, that semver for every public item cannot be followed in a project
split into many crates, such as this one, since a refactor crosses crate boundaries and would make
every public item it touches a promise to keep. It adds to `argument@consumer-interface@arg-55`
against the same rival.
