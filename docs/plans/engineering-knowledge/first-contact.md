# What should someone know on arrival?

Q894 and Q895 bring the design of AGENTS.md forward alongside the
documentation reference. Treat them as parts of the same reading
experience. The owner annotated the generated page and repository
guide in this feature checkout. This records the proposals
and the questions behind them before restoring both files. The sketches
below are for discussion. Existing project policies remain in force.

## What experience would a regular contributor already have?

A contributor returning to a project usually remembers where to look,
which tools exist and what occasions call for them. A new session
repeatedly pays to acquire even cheap facts. It may never realise it
missed one. A detailed reference alone risks being read on every task
or never being opened. Give readers enough to recognise the occasion
before asking them to look something up.

Try three routes through the same example.

| Occasion | What a reader needs there | A reason to consult something more |
| --- | --- | --- |
| An investigation starts with a citation in a comment | Recognise a design subject, find the component, know how to open the subject and see uses | The reference resolves somewhere unexpected or an occurrence is missing from the results |
| A contributor preserves a new explanation | The recording method shows a complete ordinary subject and how to cite another | The author needs the rules for naming a collection, moving a subject or repairing an ambiguous reference |
| A reviewer considers deleting a workaround | The role explains how to examine the remaining failure cases. Investigation shows how to follow the issue in reverse. | The reviewer needs to know which file kinds or exclusions can hide a use |

A reference should answer the last column directly. Link to the
relevant section where the question arises. Test a new contributor
without a build too. A method can supply a file route alongside a tool
when the contributor can still use the record by hand.

## What to recover from the primer

Compare the v0.12.0 agent-skills PRIMER.md sections on reading the
record before a change, working prose, the checker model, where knowledge
goes and coined terms. They put vocabulary, ways to read and write a
reference, common destinations, the enclosing design and command examples
within reach before asking someone to use them. The destination table
also distinguished the lifetime of different kinds of knowledge.

Recover those functions selectively. The earlier component obligations,
installed skill references, plan shapes, separate registers and
prohibition on restatement belong to earlier designs. In particular
the lesson about reading the record before deciding a repair survives
the requirement to follow every reference. Verify current forms with
the actual model and tools. Keep history as evidence of problems.

## Trial order for the generated page

The owner's sketch moves the project's own introduction to the very
beginning and allows a second project contribution at the end. Avoid
requiring an extra guide read merely to acquire everyday local knowledge.

1. **Project introduction.** What the project provides, for whom and what
   a contributor should know before interpreting shared instructions.
   Here we develop and use the methodology ourselves. Treat defects in
   it as project findings. Improve the existing opening.
2. **Why these methods exist.** Explain in a short paragraph how successive
   sessions lose context and how investigation, design, preservation and
   independent scrutiny help. Keep the table distinguishing essential
   responsibilities, guidance and capabilities. Preserve the handling of
   conflicts and the occasions for involving the owner.
3. **Project vocabulary and layout.** Give the shared terms needed for
   first use. Generate the map from the resolved project. Show enough
   purpose to choose a starting point. Put the root name where someone
   writing a reference can find it. A row saying only “the project itself”
   adds little.
4. **Methods.** Explain activities, combination and transitions before
   listing occasions. Move the pre-change directions here with their
   triggers intact, including documentation edits, repairs during review
   and questioning an existing design. Keep the distinction between
   using design and needing a discussion. Give examples of consulting
   a chapter again after a change of question or a long interruption
   and reusing it while two activities are interleaved. Check which
   chapters actually have their own essential responsibilities before
   promising this of all methods.
5. **References.** Say what a reference offers. Give a recognisable
   reason to open each one. The owner suspects audit is a method. Try
   starting an audit from scratch and compare with looking up a test
   oracle while already implementing. Keep worker roles discoverable
   and consider separately what an independent worker actually receives.
6. **Project instructions.** Use a local closing section for everyday
   conventions and commands. Move occasional activities into named
   methods with their own entry conditions. The owner favours fewer
   separate files to consult and more uniform setup across projects.

Replace the vague tool paragraphs with commands beside the questions
they answer. Compare an early capability list with more detail during
investigation. Preserve how to recognise paid dispatch, the scope of
authority, setup when a build fails and access to worker roles. Consider
a command that locates and prints machine-local guidance from the principal
checkout even in a linked worktree. Keep machine content out of committed
generated files.

## Where the map gets its meaning

The owner proposed giving components descriptions so the anchors command
can print them. Both the generated map and the command need the same
knowledge. A contributor deciding between model, query and check needs
to know what each is responsible for. A directory name can give little
help. The knowledge component has no Cargo package. A package summary
may describe what a consumer buys while an editor needs to know which
part of a problem belongs here.

The earlier anchors output identified names, kinds, paths and register
homes. It includes a location, the plans home and individual plans.
The annotated layout copied the guide's purpose column. Neither a full
dump of anchors nor a copy of the handwritten table solves both needs.
Try generating names and paths, adding a project-authored purpose per
component and factoring common register paths out of the rows. Preserve
custom destinations and meaningful nesting. Do not infer conceptual
parentage where the filesystem and manifest do not establish it.
A project overview and a root anchor can share one introduction.

### What would let someone choose a component?

Try asking where to start when a reference disappears from an investigation.
Several components deal with references. A list of features shared by
all of them would do little to narrow the investigation. The opening of
the knowledge design register already gives a useful contrast.

| Component | Directory | What belongs here |
| --- | --- | --- |
| knowledge | crates/knowledge | What a reference means and what a reader should be able to recover from it |
| model | crates/knowledge/model | How project files become a representation, including unresolved and ambiguous references |
| check | crates/knowledge/check | Which violations to report and what repairs to offer |
| query | crates/knowledge/query | Which parts of the representation to select and show in answer to a question |

These examples exercise the distinction. Before using them in the project
map, broaden each to cover the component beyond references. A useful
description lets someone distinguish neighbours. A list of internal
functions, an inventory of commands or a repetition of the path rarely
helps with that choice.

The earlier manifest accepted only path strings under project components.
Use one inline table per declaration, for example
`{ path = "crates/knowledge/query", description = "Select and present answers from project records and dependency changelogs" }`.
A purpose added when declaring a component would also reach new projects
and components created by the CLI. Keep declaration order. The root
is implicit and already has a place for a project introduction.

An alternative is extracting the opening of each design README. That
opening can explain how to read the register, point to other registers
or discuss a particular part of the component. Giving it a second job
would constrain the prose and make orientation depend on successfully
reading the very documents someone might be trying to repair. A separate
table in the project guide has the opposite problem. It can silently
fall behind as components change.

Q896 settles a required nonempty description for every declared
component. With an optional field the work of explaining the component
can fall to every subsequent reader. A required one can invite filler,
especially when initialising a new project with little settled scope.
Mechanical checks can expose an omission. Comparing
neighbouring entries is how a reader can judge whether they help.

### What does nesting tell a newcomer?

Q897 settles showing the containment tree in both anchors and AGENTS.md
when components nest. In this checkout a reader looking
at Claude can see where to look for material common to both harnesses.

```text
harnesses  crates/harnesses         Shared expectations for harness integration
├─ claude  crates/harnesses/claude  Claude-specific behaviour
└─ codex   crates/harnesses/codex   Codex-specific behaviour
```

Connect each component to the nearest enclosing component, skipping
ordinary directories. Keep sibling order from the manifest and full
paths so a line remains usable alone. Keep a flat display where every
component sits directly under the root.

Q898 makes the interpretation part of investigation.
When a choice in one component might reflect a wider requirement, look
at the enclosing component for the shared problem and compare how a
sibling handles it. For example, before changing how Claude resumes a
worker, find out what continuity a caller expects across harnesses.
A repair to a Claude-specific parsing error may need no such comparison.
Containment gives a lead. Rust dependencies are a separate question.
The owner subsequently requested nesting model, check, query and
methodology under knowledge in a separate commit. The resulting map
shows their shared design home. Package identities and dependencies
stay the same. Before integration, account for the older trees in
`issue@check@moved-checker-sources-in-history`. The current checkout
and a build at the preceding commit both pass their own checks.

### Carrying the map through the tools

The model already locates the deepest owning component of a path.
Applying that operation to each declared directory's parent gives
the enclosing component even if the child is declared first. Derive
the tree once in the model. Let both readers select the same names,
paths, purposes and depth. Keep the introduction independent of the
list of active plans and of whether every register exists. Otherwise
opening a plan or repairing a missing document can change the entry
page. Leave the inventory of actual register homes and missing-home
diagnostics available in anchors.

Handbook adoption and the checker's assembly both have the manifest.
Pass the same resolved map into assembly in both paths. Check the
effect on generated files when adding a component, editing only a
description or declaring a parent around existing children.

Q899–901 settle the following choices.

- Keep the root name and path in the map. Let the project introduction
  explain the implicit root. Leave locations outside the component tree.
- Accept a description with the directory in new-component and with
  each repeated component argument in init. Supply the purpose of the
  maintenance crate when init itself creates it.
- Show a repair for old bare paths, preserving enough information to
  report all missing descriptions together. The project supplies the
  purposes. Test reading historical trees separately from checking
  what a contributor can submit today.

The first increment implements the map, including the guidance to
look for a shared constraint in the enclosing component. The earlier
guide table can retire. The map also changes when adding a component
to a partially staged checkout. If the two trees need different
editions, finish generation for the intended tree explicitly.
See `design@knowledge@project-map` for what the map must explain.

## Which local instructions still earn their place?

These are the owner's observations and leads. Distinguish the need
for a local direction from the reason a design choice should survive.
Before removing a rule, look for its problem, other readers and any
standing decision that would have to change.

| Current material | What to investigate |
| --- | --- |
| Language and presentation | Revisit making useful advice shared. The old primer covered working prose. For an owner judging wording show the actual words. For code, an example or snippet can reveal more than a description. Compare the prose reference and discussion guidance. |
| Always stating consequences and durable writing rules | The owner sees overlap with checking premises and explaining choices. Reassess the blanket preference for lists and the prohibition on historical context. An observation can be useful precisely because its circumstances are known. |
| Mechanical validation | The explanation of the self pin looks like design knowledge. Keep any action a contributor really needs when using the active checkout. |
| Where knowledge goes | Replace the local retirement column. Compare the old destination table with generated layout and shared guidance. Retain project-specific distinctions, such as the two knowledge areas, guidance for adopters and issues about our own configuration, where a writer could choose the wrong home. |
| Verification before reliance | Question the duplicate Rust directions and the instruction to list retrospective reports before every diagnosis. Preserve the distinction between harness mechanics, observable actions and judgements of synthetic task quality where it is used. |
| Mechanical checks | Replace obscure wording with the ordinary gates command, what it verifies and how to find a failure. Investigate standardising the cargo x gates convention for adopters. Keep local exceptions visible. Separate CI and release details from what a contributor needs before editing. |
| Developing this workflow | Check what remains specific to using our own tools, including generated output, reconnecting after a binary change and routing findings here. |
| Changelog | Consider a local authoring method first and a shared method eventually. The existing changelog document here addresses release review. An author needs help deciding whether a change needs an entry and where it goes. |
| Review and integration | Remove duplicate review directions where the shared method already reaches the reader. Separate permission to integrate, when to wait for the owner and the distinction from publishing. Review the project-specific CI, merge and cleanup instructions as a method. |
| Release status | Reconsider what must reach ordinary contributors about 0.x, compatibility and known adopters. Retain an explicit route to release and placeholder responsibilities. Publishing still needs separate authority. |

### Why does a number belong here?

The owner reports that agents add counts such as a current test total
and later sessions either spend effort refreshing them or report them
as errors. Some less capable agents have even suggested removing tests.
A duration can mislead immediately on another machine. The old rule
about numbers that will go stale is both too broad and too narrow.
It can suppress useful past measurements yet miss other details that
invite perpetual maintenance without serving a reader.

Try distinguishing a promise or threshold, a reproducible historical
observation with its circumstances, and a description of a changing
inventory that readers can query when they need it. Preserve a value
when it helps evaluate a claim. This concern probably generalises to
adopting projects. Examine it with recording and prose guidance.

### Which Git precautions still solve a problem?

The owner questions how much of the accumulated procedure they ever
needed. They recall two real losses across hundreds of sessions, the
largest about a thousand lines of code changes. These are recollections.
Frequent required manual mutations used to increase exposure. History
commands and targeted mutation tools now handle much of that work. A
transcript can sometimes reconstruct agent edits. Teach that recovery
option when rewriting would be costly. It cannot be assumed to contain
unseen work or every effect of a command.

Reconsider the broad prohibitions and routine Git tutorials alongside
`design@knowledge-architect@no-operation-loses-content` and
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.
Separate the value of protecting existing work from particular precautions.
Check what the tools cover and what still calls for a project-specific
decision. The owner favours substantial removal. Revisit the old guide
drift question in
`issue@agent-config@the-root-git-section-restates-its-heads-in-more-than-one-sentence`.

The owner asked why check after merge. The guide places two different
checks there. Looking for uncommitted changes or valuable local files
protects material before removing a worktree. It cannot establish that
everything intended made it into the merged contribution. Reading
nonblocking platform CI is meant to catch a regression while it can
still be attributed to the change, per
`design@knowledge-architect@post-merge-platform-read`. Discuss the
occasion and cost of each separately before changing either.

## What belongs before the first method?

The page opens with project prose when supplied. It explains the
record, gives a lookup, distinguishes kinds of knowledge and points
to methods. Steps 1 to 3 of the trial order are in place, with the
map after the shared responsibilities. The placement of local rules
and the treatment of references and method combinations remain open.

The two later grouping ideas are carried out, in
`design@knowledge-architect@version-control-component` and
`design@knowledge-architect@harnesses-component`.

### A trial opening for adopting projects

Q902–905 settle the five aspects of familiarity, the separate local and
shared introductions, early vocabulary and citation reading, and the
limits of mechanical checking. See `design@knowledge@contributor-familiarity`. Q906 accepts
the example of the old file. The project introduces itself first and
the shared opening now follows it. Keep the rationale focused on
what successive contributors can lose and how the project record
helps them. The owner sees independent review as familiar to agents
and maintaining a thorough record as less familiar. The explanation
in terms of training experience is a hypothesis. Q907 leaves open
whether a sentence on review helps the reader see what the record
enables.

Use `klarch show register@goal` for a real lookup. It displays the
project’s current goal citations and has a stable invocation. Selecting
the first goal during generation would change the example when goals
move and require a fallback when a project has no goals yet.
A goal has a shorter citation than a component's design subject.
Show both shapes before relying on a reader to recognise the difference.

### Where knowledge goes

Q908 accepts designing the table for discovery and preservation together.
Try this in the introduction. A reader should be able to recognise a
question without first knowing the project's name for the answer.

| Reader's question | Knowledge | Where to start | When to revisit it |
| --- | --- | --- | --- |
| What must the project achieve, and for whom? | Goal | Project goals | A proposed change would compromise a commitment. Bring the conflict to the owner. |
| How should we reason about a recurring choice? | Principle | Project principles, then the problem behind the guidance | An exception exposes a limit or a better way of deciding. |
| Under what conditions can we rely on this approach? | Operating assumption | Project assumptions and the designs that rely on them | The environment changes or experience calls the premise into question. |
| What did someone observe, measure or report? | Grounding | The explanation using the evidence or a survey it cites | The source changes, the result is disputed or the conditions differ. |
| Why do we handle this problem this way? | Design subject | The responsible component's design map | A premise, solution or use changes. Check what the old solution protected. |
| What still needs attention? | Issue | Open issues of the component or location concerned | New evidence changes the diagnosis or the concern is resolved. |
| What are we trying to do and how far have we got? | Working document | Plans under docs/plans/ | A choice settles or the approach changes. Preserve lasting knowledge before retirement. |

Try pairing the first column with the actual lookup rather than teaching
another inventory to memorise. The root register queries for goals,
principles and assumptions and the plans inventory work here. A component
design map and a location's issues need the anchor. A grounding register can have no directory while empty. Keep discovery distinct from instructions for editing
a generated view. Some project records remain useful after their proposed
solution becomes obsolete.

#### How would a newcomer suspect a custom register exists?

Q1019–1020 allow a project to add one row per custom register kind
to “Where knowledge goes”. A location in the project map answers where to find a known
register. A reader deciding how a game should feel may have no reason
to look for that location. Compare the [custom register examples](recording-foundations.md).

Proposed example for a project that registered its game design under a
location called game-vision.

| Reader's question | Knowledge | Where to start | When to revisit it |
| --- | --- | --- | --- |
| How should movement feel to the player? | Game design | game/README.md · `register@<location>@game` | A control change makes a manoeuvre easier but takes away the satisfaction of mastering it. |

Use an optional discovery table beside the register in the project manifest.
Let the project supply the question, familiar name and occasion to
revisit it. Derive a usable destination from what the project declares.
Avoid requiring a particular kind of advice for every register.
The example uses a placeholder in this plan. Give readers a complete
usable citation in the generated introduction.

In a scratch project, `klarch show register@game-vision@game` listed
the game design while the wildcard lookup failed. It only works for a
register carried by every component. Use the wildcard for component scope. List actual routes together for
selected components and locations. Omit an unattached register.
A row per instance would swamp the table on large projects. Keep the
row useful when a directory is absent but the register is declared.

### What readers might infer from a table or a recurring example

Q909–910 keep the occasion for reconsideration and both routes to a
record. Put a link to the relevant method or reference beside a
recognisable reason to consult it. For example, when a proposal
conflicts with a goal, use the foundations reference to prepare the
question for the owner. Achieving an outcome can begin a long period
of maintaining it.

The owner recalls that the old column about retirement made sense
for issues and plans. When asked to fill it for goals, contributors
supplied “when the goal is achieved”. A table can induce a claim
simply by leaving an obvious gap. Try a row where the distinction
is least natural before choosing a common column. A relevant source
may have no standard path or query either.

Q911 and Q913 place the companion table in investigation. The old primer also located user instructions,
caller obligations, nearby explanations and directory navigation.
The current implementation method already helps place several of
these. Use a short companion table for cases in which looking in
design alone could miss the answer. A test demonstrates a particular
expectation. A change to that test can require reconsidering the
underlying promise. A command in a commit message can explain how an
observation was obtained without establishing that it still holds.

Q912 favours continuity across chapters. Repeated examples can also
suggest a default the method never intended. The owner often sees
contributors preserving formats the project never promised to support,
even between edits before release. See `principle@migration-by-hand`
for the local experience. We have no evidence yet of the effect of this
particular example.

Q914–916 settle on the missing measurement throughout the introduction,
investigation and implementation. Use both outcomes of a compatibility
investigation in the architecture reference. Teach the least natural
case in authoring. The reasons are in `design@knowledge@contributor-familiarity`
and `design@knowledge@presentation-and-meaning`. The table in AGENTS.md
now pairs the questions with register queries and usual paths.

### Intermediate review after Q916

Three independent readings examined newcomer routes, losses since the
v0.12.0 primer and fidelity to the discussion from Q894. The first
lookup worked in an empty project too. The trigger for investigation
before judging scope survived. Whether an agent will actually follow
the guidance remains unmeasured.

The issue search illustrates a discovery failure. A reader who already
knows the component can open its issues. A symptom alone may suggest
the wrong component. Searching for “truncated” here leads outside query
to an orchestration defect. Offer the project-wide route at entry and
the narrower search at diagnosis. The full listing can exceed a tool
result. A title search alone cannot exclude earlier work.

Questions raised by the review, with dispositions below.

- The primer separated sessions before the first edit. Two sessions
  started from one checkout can otherwise share an index and change
  each other's branch. Recover the local trigger and decide what
  responsibility adopters share, including sessions already isolated.
- Make the common duties in `design@methodology@configured-workflow`
  recognisable as duties. Reading a method and fulfilling the
  responsibility it teaches are different.
- When code and design disagree, what can a contributor assume pending
  resolution? An implementation can be accidental. A neighbouring
  example might preserve an outdated form. Check the reason for the
  precedent before treating it as a standard.
- The root relies on an optional project introduction for its purpose.
  Decide how to prompt for it without eliciting filler. Explain how
  readers can find uncited surveys when there is no grounding register.
- Revisit the tree indentation of register paths in anchors. Also try
  giving more explanation to practices newcomers have less reason to
  expect. The latter is a lead from Q907.

### Which practices should contributors be able to count on across projects?

Q917 starts from a positive capability. Keep a checkout available to
start concurrent sessions. This project now tells contributors how to
enter the feature worktree for their task before editing. A new branch
alone leaves sessions sharing an index, working files and HEAD.

The owner wants a common way of working across adopting projects. If
every project supplies its own Git, verification and integration
procedures, the owner has to design and maintain them repeatedly.
A contributor cannot carry even the ordinary commands from project
to project, and the handbook cannot rely on them. See
`issue@methodology@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`
and `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`.
The Rust scaffold already supplies cargo x gates. The issue suggests
one merge-ready invocation for both local fast-forward integration and
pull requests with CI. Neither route grants permission to push or merge.

Q922 adopts `goal@common-development-workflow`. Individually useful
methods could still leave every adopter maintaining its own procedures.
The new goal covers the common experience. `goal@common-verification-gates`
also serves projects using the gates tool independently.

Q923 keeps `assumption@linear-development-history` as the ordinary
operating condition. Design one complete procedure around it. Local
fast-forward integration and a pull request can both produce linear
history. Defer a manifest choice until another supported procedure
needs it.

Q924 brings shared branch work, verification and integration into this
undertaking after introductory guidance. Trace a contribution from a
shared checkout to integration. Distinguish what contributors can
count on, what the default tools supply and what the project must
decide. Revisit the local guide as we go. Release and publication
procedures remain separate.

The independent goal review highlighted two cases to try in that design.
An institution may require a named approver. Where will contributors see
that condition if the project adds it to the common procedure? Also try
a project where the gates pass and the owner reserves every merge.
Distinguish verification, readiness and permission. The standing
permission to merge in this repository belongs to its owner.

Q918 puts the six shared responsibilities together at entry. Q919
leaves the status of precedents and unresolved discrepancies for
investigation and design. Q920 keeps the opening editable and prompts
for purpose and users during adoption and reconsideration of goals.

For future simplification, apply `design@knowledge@design-subjects` to
the responsibilities, reasoning and capabilities a procedure carried.
Teach the same examination to contributors editing their own methods.

Q921 reopens the scope of grounding toward the end of this undertaking.
The long-term intention is a required built-in register. Before adopting
a shape, try finding a survey without knowing any design that cites it.
Compare an observation used once in a subject, a reusable external
investigation, and raw evidence in a plan. Revisit discovery, recording,
review and adoption together. No new layout is fixed yet.

### What should an adopter get by default?

The original init specification treated optional Rust support as a
consequence of the earlier goal that installed guidance work anywhere.
Reassess that choice under `goal@rust-projects`. A Rust project still
has two starting points. Creating a workspace is useful for a new
project. Integrating xtask, pins and aliases into an existing workspace
needs project-specific decisions. See `design@create@rust-scaffold`.

In a scratch Git repository with an existing workspace manifest,
the Rust option refused without writing. Plain init installed the
documentation layout and passed its checks. That success says nothing
about whether the project has the shared gates command yet.
Q925 settles the interface for the shared workflow work. Make the Rust
scaffold the default. Replace the Rust flag with an explicit `--docs-only`
for installing the record and handbook without creating a workspace.
Explain the next steps for existing projects at refusal. Silently
switching modes could leave an adopter assuming the gates are available.

### When does a method need another reading?

Q926–928 require the full applicable methods in context, including
project additions. Reuse complete current chapters across switches.
Recover missing methods after compaction. A resumed conversation may
still have everything it needs. A reader need not detect an interruption
or infer anything from timestamps. See `design@methodology@guidance-selection`.

### How might a project replace a standard procedure?

Q929 accepts an overridable default. The owner proposes replacing a
fragment at assembly so only the selected instructions reach contributors.
Try the two cases of entering an isolated checkout and integrating a
reviewed change. This project's GitHub commands belong in local sources.
The shared default should be usable without a forge.

The current assembler expands project and bundled fragments separately.
An addition arrives after the shared page. Appending a replacement can
leave a reader with two incompatible sequences and invite action on the
first. Keep private fragments isolated. Explore naming just the public
procedures a project may replace. Keep the occasion, the responsibilities
and what later work relies on outside the replaceable text. Decide
where authority to integrate comes from separately.

Keep CI setup advice independent of the procedure a contributor follows.
See `issue@methodology@explain-ci-setup-and-tradeoffs`.

### Two procedures to try before implementing replacement

Q930–931 settle explicit declarations in the bundled and project
methodology catalogs. Only names the bundle exposes may be replaced.
A project source can use its own comments, fragments and handbook
links. Q933 calls for working through both procedures before building
the mechanism. The table comparing responsibilities and techniques
described dimensions of one replacement. No per-step switches proposed.

| Procedure | Where the reader needs it | What a replacement must leave true |
| --- | --- | --- |
| Concurrent work | At entry, before the first edit | Other sessions can start here. Each task can edit, stage and commit independently. |
| Integration | When preparing to land a reviewed contribution | The authorised contribution reaches the intended branch under the project's conditions. Establish the outcome before retiring working material. |

**Concurrent work.** The v0.12.0 primer gave the main checkout a stable
purpose. A session updating it by fast-forward could start its own
branch there. Start new work from local main using the project's worktree
feature command. A remote is optional. Use the printed directory for edits, commits, checks
and dispatch. Confirm where commands run even when the harness starts
each call in the same directory. Reuse an existing checkout assigned to
this task. Two branches alone cannot give simultaneous sessions separate
working files and indexes.

**Integration.** The owner's Thaum example (CLAUDE.md, Git steps 3–5)
fetches origin/main, checks ancestry before review, runs cargo --locked
x gates --merge-ready in the feature worktree and fast-forwards main
locally before pushing. The same commit reaches main. A concurrent
change to main can invalidate readiness. Reassess the changed basis
and the coverage of checks and review. A failed push can leave main
advanced locally. Determine what reached the remote before retrying or
retiring anything. Thaum deletes published feature branches as part of
its convention for recognising ongoing work. Decide separately whether
that belongs in a default.

Keep shared readiness, independent scrutiny and owner authority outside
the replacement. A procedure can establish readiness in different ways.
The implementation used here checks the reviewed head through a pull
request and can produce different commit identities on main. Keep the
host-specific verification and cleanup together. Do not copy this
repository's standing permission into a default.

Q937–940 assume one shared Git repository. Parallel work uses its linked
worktrees. Serialise integration by convention. Sharing a machine alone
does not give independent clones a common main. Concurrent integration
from separate machines calls for a different procedure.

New repositories start on main. Inspect the scaffold and make the first
commit before creating worktrees. Default Rust gates use local main.
Keep this project's hosted checks against origin/main. Teach integration
in Contribute and design branch and history preparation later.

**Teaching replacement.** The handbook maintenance reference should
identify each replaceable procedure, its trigger, inputs, obligations,
result and assumptions made by surrounding text. Show the manifest and
a worked replacement. Explain how to inspect the assembled result and
compare with upstream improvements on upgrades. A replacement takes over
maintenance of the procedure. A local addition that supplies a further
check can keep receiving the shared procedure's improvements.

### Which branch is the basis for local integration?

Q932 selects two whole replacements, one for concurrent work and one
for integration. Q934 includes retiring the task's worktree and local
and remote feature branches after confirming integration. Preserve
branches with unrelated work or a separate continuing purpose. Q936
places integration in a broader contribution method. Leave room for
branch and history preparation. Those procedures still need design.

Q935 keeps main as the ordinary branch. A project may start without
a remote and add one later. The owner favours local integration as
the default because an early project often has one contributor and
setting up CI immediately costs effort. Multiple sessions can still
work concurrently. Use local main as the base for the default gates.
If the project publishes main, push after the local fast-forward.
A project integrating on a host can use a different base.

#### Observations in a scratch repository before changing init

- Set Git's initial branch name to trunk and initialise a Rust project.
  The new repository starts on trunk. Before the first commit the
  feature command cannot resolve HEAD. Establish the initial branch
  and first commit before relying on the ordinary procedure.
- Add origin with an empty bare repository. The name origin/main is
  still missing until the remote branch exists and is known locally.
  The Rust scaffold currently uses it both for the commits range
  and for checking ancestry at integration.
- Start two independent feature worktrees from main. Fast-forward
  main to the first without pushing. The second still contains
  origin/main but no longer contains main. A local fast-forward fails.
  Reassess the second contribution against the new base.
- Advance the remote from another clone before pushing the first
  contribution. The push is rejected. Fetching shows one commit unique
  to each side. Rebasing the unpublished local commit on origin/main
  makes an ordinary push possible. Git range-diff shows the same patch
  with a new identity. After removing the worktree, git branch -d
  refuses the original local feature branch in this example.

#### What does a failed push establish?

The owner proposes rebasing on origin/main when the remote has moved.
Establish what actually reached the remote first. A failed connection
can leave that unknown. A refusal by policy or lack of permission can
persist after any rebase. If both sides advanced, identify the unpublished
work before replaying it. Reconsider checks and review against the combined
result before retrying. Keep the original contribution available until
the outcome is known. A force push would discard the concurrent change.

Under the shared local procedure, unexpected divergence warrants
investigation. Keep publication and cleanup in the same integration
turn. Avoid assuming every unpublished commit belongs to the session
recovering from the failure.

#### Where the warning belongs

State the condition before concurrent work begins. The local procedure
is safe only with one principal checkout and its linked worktrees.
A second principal checkout on the same machine has the same problem as
one on a different machine. Each can accept a conflicting contribution
before either tries to publish. A remote used for publication alone
does not coordinate integration. Keep this warning with the local
procedure when introducing replacements.

#### Integration decisions

After independent review, confirm the owner has authorised integration.
Take turns integrating into the principal checkout. Check that the
reviewed revision includes current main and that the verification
still applies. If another session integrated first and your branch
lacks its changes, rebase your feature branch onto local main in your
own worktree. Reassess the combined result and repeat affected checks
and review before trying again. Other sessions can integrate while you
prepare. Check main again when ready.

From the clean principal checkout on main, fast-forward to the verified
revision with git merge --ff-only. If the project publishes main, push
to its agreed destination within the authority the owner gave you.
If publication fails, establish what reached the remote before retrying.
Unexpected independent changes call the shared checkout assumption into
question. Coordinate recovery before rewriting a shared branch.

Confirm integration and any expected publication before removing the
task's clean worktree and retiring its local and published feature
branches. Preserve unrelated work and branches still in use.

#### Try replacing just integration

A project can give every session a linked worktree and merge on a host.
The restriction on multiple principal checkouts follows from choosing
local integration. Attaching it to the worktree command would give
contradictory advice to a project replacing only integration. Keep an
early conditional warning at entry. Put the reason and recovery in
Contribute. Likewise avoid baking a fetch or pull into worktree creation.
Local main can be ahead of the published branch. A hosted project may
choose to refresh its starting point.

**Proposed entry text**

Keep the principal checkout available for other sessions. Before the
first edit, use the feature worktree assigned to this task. If you need
a new one, run `cargo klarch worktree feature <branch> --at main` from
the principal checkout. Work in the directory printed on the first line.
Run checks and dispatch workers from there too.

**Proposed timing for Contribute**

Read when preparing a contribution for independent review or integration.
An outdated base can change the work reviewers need to see. Bring the
branch up to date and run the project's checks before requesting review.
Before integrating, establish whether their results still apply to the
revision that will land. Confirm authority for integration and publication
separately. A standing delegation may already answer either question.

**Default checks to try**

In the feature worktree check ancestry with
`git merge-base --is-ancestor main HEAD`. Exit 1 means the branch needs
a rebase. Investigate other errors. On the clean committed result run
`cargo --locked x gates --merge-ready`. Repeat on a changed candidate.
Use the integration draft above for the handoff to main and cleanup.

**Adoption questions**

- The feature command requires a commit and an ignored target directory.
  A documentation-only installation supplies neither guarantee. Setup
  should explain how to check these and how to select the verification
  command. Avoid inferring the available gates from the checker command.
- The example above uses the scaffold command. Render the project's
  configured command in its place for worktree creation. Projects using
  the same local integration procedure with a different verification
  command should have a simple way to say so.

#### Q941–944 applied

Keep the early warning conditional. Linked worktrees remain useful with
hosted integration. Keep checks before final review and allow intermediate
review. Replace integration as a whole. Setup owns the prerequisites.
See `design@methodology@procedure-replacement`. This project keeps the
default worktree procedure and supplies its own integration text.

Intermediate review exposed a difference between the two procedures
at the beginning of the next task. A hosted merge leaves the principal
checkout behind. Refresh local main here before creating a worktree
and after a merge. Keep the treatment of empty commits and references
to branch commits in the Git guide, where authors need them before
they prepare for review.

## Finding a reference as the collection grows

Q1035. The owner wants subdirectories for references, including worked
technical solutions, general design techniques and project setup.
Consider whether a reader would look by subject or by form. A worked
example about testing belongs near the technique someone is trying to
apply. Try grouping by subject, leaving the form to the title and
description. Keep individual occasions for consultation visible in
AGENTS.md while the collection is small.

Today a catalog can name a nested source. The generated reference id
is a single name. Try path segments in reference ids while preserving
the project/ namespace for local publications. An addition names its
target by the published path, so moving a page can require adopter
changes. Check the upgrade mapping as well as links in the bundle and
local additions. Leave existing paths available where moving a page
would serve little purpose.

Reconsider audit and retrospective as methods when designing those
activities. A retrospective can start from a real experience and seek
a better way to work, even without producing a report. Revisit the
scope of audits with the owner before changing their guidance.

Q1036–1040. Distinguish deciding to undertake an activity from the
responsibilities of someone who does. Treat setup, retrospective and
audit as methods in their redesigns. Point from setup to technical
references. Revisit audit with the owner. Leave their current paths
and adoption mappings in place until the corresponding work.

Publish nested reference ids by subject, keeping individual occasions
visible in the catalogue. Project authors choose their own hierarchy
below references/project/. Keep method and role names flat. See
`design@methodology@project-additions`.

## Reports from this work

Early comparisons examined [delivery and setup](material/first-contact/early-delivery.md),
[when instructions earn inclusion](material/first-contact/early-admission.md) and
[how contributors recognise when to act](material/first-contact/early-activation.md).
A [cold reading](material/first-contact/early-cold.md) tried the resulting directions.

For the revised introduction compare the [earlier primer](material/first-contact/history.md),
[newcomer experience](material/first-contact/cold.md), [shared workflow goal](material/first-contact/goal.md) and
[knowledge review](material/first-contact/record.md). Later reviews tested assumptions about
[entry and project generation](material/first-contact/entry.md) and [replacing the integration procedure](material/first-contact/contribution.md) in the proposed changes.

For the entry review, compare the draft findings with “Show component
purposes and containment on arrival”. The contribution review concerns
the changes leading to “Let projects replace checkout and integration
procedures independently”.

### Follow-up from the first review trial

The [two readings](review.md) raise outstanding questions for
Contribute and the replacement reference. Both reports concern
the historical change. Check each against the current tree before
acting on it.

- Replacing integration alone leaves the default worktree procedure
  starting from local main. Explain how a hosted adopter keeps the
  starting revision and gates base aligned with what landed. The
  project's own refresh instruction did not reach that example.
- Q937 included checking for unfinished integration. The default
  tells people to integrate one at a time. If a local fast-forward
  succeeded and publication failed, a second session could push the
  first contribution before discovering the interruption. Explain
  what to establish about the earlier integration before proceeding.
- Check the reports' other leads when revisiting Contribute, including
  discovery before review, cleanup, authority and the assumptions
  made by command examples about remotes.
