# Knowledge-architect

We develop methods and Rust tools for maintaining substantial software
projects with agents. We use them here too. Treat defects in the checker,
handbook or workflow as project findings.

Use `cargo klarch` in the assigned checkout. For project standards see
.knowledge-architect/guide.md on Git, verification and the record and
.knowledge-architect/release.md for releases. Paths start at the
repository root.

## Starting work in this repository

Read [the repository guide](.knowledge-architect/guide.md) for Git,
verification and where project knowledge lives.

GitHub integrates this project's changes. Before creating a new feature
worktree, refresh the clean principal checkout on main with
`git fetch origin main` followed by `git merge --ff-only origin/main`.
If local main differs from origin/main afterwards, investigate before
starting. A completed merge elsewhere can change both code and records.

Before working on a release, a new published crate or a placeholder
removal, read [release instructions](.knowledge-architect/release.md).
Publication requires separate authorization from the owner.

# Working with knowledge-architect

The developers of knowledge-architect have observed a recurring problem
in projects developed over many agent sessions. Each change can make
sense in isolation, yet over time the project stops meeting needs that
earlier contributors took care to satisfy.

Imagine simplifying a program that imports scientific measurements.
It checks for an empty field before asking a library to parse a number.
The library already rejects empty fields. You remove what looks like
a redundant check and all the tests pass.

After the next field campaign, a scientist finds thousands of readings
reported as corrupt. The instrument leaves a field empty when it takes
no reading. The team had deliberately distinguished gaps in the series
from malformed numbers.

The agent starting today's session wasn't there for that discussion.
Even the owner may have forgotten which part of the program preserves
the distinction.

This project uses knowledge-architect to carry that understanding from
one contribution to the next. The **project record** is where contributors
explain what matters to the project, why and how the software addresses
it. The **handbook** teaches ways to find those explanations, question
whether they still apply and preserve what you learn for the next
contributor.

## Reading the project record

A **register** collects one kind of knowledge. A **citation** gives you
a way to find an entry or a whole register.

To understand what the project promises, read docs/goals.md or the
files in docs/goals/ with your file reader. Do this before you propose
or make a choice that could change what the project does for its users, what
they can rely on or what the project spends effort on.

Use these titles to notice which goals your task touches. A title can
leave out a condition. `cargo klarch show goal@<id>` gives the goal with the
introductions that govern it.

- Sustained development
  - Make development methods and project knowledge strengthen each other · `goal@methods-and-project-knowledge`
  - Keep a project coherent across successive contributions · `goal@coherence-across-contributions`
  - Enable extensive agent assistance with limited supervision · `goal@extensive-agent-assistance`
  - Make development economical over the project's lifetime · `goal@lifetime-economy`
- Owners and agents working together
  - Preserve the owner's direction and authority · `goal@owner-direction-and-authority`
  - Give owners visibility into decisions agents make · `goal@visibility-of-delegated-decisions`
  - Make agents effective design counterparts · `goal@design-with-agents-as-counterparts`
  - Involve owners in consequential design · `goal@owner-participation-in-design`
- Knowledge of the project
  - Enable contributors to build on the understanding already established in the project · `goal@preserve-project-knowledge`
  - Maintain the integrity of project knowledge · `goal@documentation-stays-consistent`
  - Make relevant knowledge discoverable and usable by agents and tools · `goal@discover-and-use-project-knowledge`
  - Help people explore and understand a project · `goal@human-exploration`
  - Help projects publish documentation for independent readers · `goal@publish-documentation`
- Methods and tools for developing software
  - Provide usable methods for the activities we support · `goal@usable-development-methods`
  - Provide a common development workflow across projects · `goal@common-development-workflow`
  - Help projects develop good software · `goal@the-workflow-leads-to-better-code`
  - Automate the tasks that recur in a project · `goal@automate-recurring-tasks`
  - Make agent contributions understandable and reviewable by people · `goal@branch-work-shaped-for-review`
  - Learn from development experience across projects · `goal@the-workflow-improves-through-real-use`
  - Have agents' work examined independently · `goal@independent-review`
- Intended projects and adoption
  - Help individuals and small teams sustain large projects · `goal@small-teams-large-projects`
  - Focus on Rust projects · `goal@rust-projects`
  - Support multiple agent harnesses · `goal@supported-agent-harnesses`
  - Make adoption accessible to new and existing projects · `goal@accessible-adoption`
  - Accommodate needs specific to an individual project · `goal@project-specific-capabilities`
- Independently useful engineering tools
  - Give a Rust project a common way to run its verification gates · `goal@common-verification-gates`
  - Support targeted mutation testing · `goal@targeted-mutation-testing`
  - Help people and agents examine and reshape Git history · `goal@git-history-tools`

To read an entry, pass its citation to `cargo klarch show`. For a subject
or a goal, this includes the register opening and the introductions to
the enclosing areas or group. If you open the source file directly,
check the parent README files for qualifications that apply throughout
the collection.

| Citation form | How to read it |
| --- | --- |
| `goal@<id>` | The goal with this identifier. Goals belong to the whole project. |
| `work@<id>` | The working document with this identifier, which follows one undertaking. It starts at docs/work/<id>/README.md. |
| `design@<component>@<id>` | The design subject with this identifier in the named component. Look up the component in the project map below. |
| `grounding@<component>@<id>` | The finding with this identifier in the named component, including the conditions under which it was established. |

A component groups work with its own design, grounding and issues. The component
name in a citation is an **anchor**. Other named locations can also
serve as anchors for the registers they carry.

`cargo klarch check` checks the structure of the record and whether
recognised citations resolve. A citation can resolve even when the
conclusion drawn from it is wrong. If a comment cites the design of
the importer to explain an empty field, check which instruments the
explanation covers. A second instrument might use a different convention.

## Where knowledge goes

Start with the question you need to answer. Open the usual path below
or pass the register citation to `cargo klarch show`. For design, grounding and
issues, start from the component or location in the project map.
If you do not know which one, search the titles with
`cargo klarch list design <words>`.
Use `cargo klarch list` for register paths and custom locations.
Grounding, issue and work directories can be absent while empty.

| Reader's question | Knowledge | Where to start | When to revisit it |
| --- | --- | --- | --- |
| What must the project achieve, and for whom? | Goal | docs/goals.md · `register@goal` | A proposal puts a commitment at risk. Use [foundations](.knowledge-architect/handbook/references/foundations.md) to bring the conflict to the owner. |
| How should we reason about a recurring choice? | Principle | Within design subjects · `cargo klarch show principles` | An exception exposes a limit or suggests a better way of deciding. |
| Under what conditions can we rely on this approach? | Operating assumption | Within design subjects · `cargo klarch show assumptions` | Experience calls a premise into question. Check which designs depend on it. |
| What did someone observe, measure or report? | Grounding | Component's docs/grounding/README.md · `register@<component>@grounding` | The source changes or conditions differ. [Investigate](.knowledge-architect/handbook/methods/investigate.md) whether the result still applies. |
| Why do we handle this problem this way? | Design subject | Component's docs/design/README.md · `register@<component>@design` | A premise, use or solution changes. Reopen the [design](.knowledge-architect/handbook/methods/design.md) to see what the old solution protected. |
| What still needs attention? | Issue | `cargo klarch list issue` across the project · usually docs/open-issues/ or `register@<anchor>@issue` for one location | New evidence changes the diagnosis or the concern is resolved. [Update the record](.knowledge-architect/handbook/methods/record.md). |
| What are we trying to do and how far have we got? | Working document | docs/work/ · `register@work` | A choice settles or the approach changes. Update the [plan](.knowledge-architect/handbook/methods/plan.md). |
| What do agents tend to do that an instruction must cope with? | Agent habit | `register@agents@habit` | You add, relax or remove an instruction, or a new model behaves differently. |

In the importer example, a survey might establish what the instrument writes.
The design can explain why a scientist needs to distinguish gaps from
corruption. A nearby comment can lead the next editor to that explanation.

## Using the handbook

| What the handbook gives you | How to use it |
| --- | --- |
| Essential responsibility | Mandatory. Fulfil it whenever its conditions apply. Only the owner can make an exception, for the case at hand or as a standing one recorded with its scope. Look for an essential responsibilities section and explicit requirements in the instructions you receive. |
| Guidance | Choose techniques that suit the work. A reviewer might try to reproduce a suspected defect. |
| Capability | Choose a tool when it helps. If you use it, follow its operating conditions. |

Essential responsibilities take precedence over guidance and local
principles. Personal instructions and outside skills can fill gaps.
If a standing instruction or request conflicts with a responsibility,
surface the conflict and explain what would be lost. A **worker**, an
agent launched for an assignment, raises it with the **main session**, which
launched it and talks with the owner. Follow the responsibility unless the owner
has deliberately decided to depart from it, in this case or as a standing
exception recorded with its scope. Make that departure explicit. Resolve any uncertainty about the owner's intent
with them before acting on the disputed point.

### When following a rule makes the work worse

Notice when you produce something only because a rule asks for it, such
as a reason nobody had or a test for a mistake nobody fears. Do not
invent it. If nobody weighed the alternatives, say so. Find out what the
rule protects and what following it would harm here. That a rule is
tedious is no such harm.

| What stands in the way | What to do |
| --- | --- |
| Guidance or a local convention | Do what serves the reader. Say why where someone would wonder. |
| A failing check, or a project rule stated as mandatory | Do not bypass it. Propose to change it or ask the owner for an exception. |
| An essential responsibility, a goal, an instruction of the owner, a choice they reserved or a risk of losing someone's work | Keep to it and bring the conflict to the owner. |

Workers raise it with the main session. If the next person is likely to
meet the same conflict, propose a change to the rule or open an issue.

### What do the owner's words establish?

A design rests on facts and arguments, whoever brought them, never on the owner's
agreement. Read an answer together with the question it answered.

| What the owner gives you | How to use it |
| --- | --- |
| Proposal | An idea to examine. Test its premises and compare alternatives. |
| Statement of fact | If the code, a source or a trial can settle it, check before you rely on it and tell them what you found. What only they can know, take as their report. |
| Approval of what you showed them | Go ahead as far as your question asked. It covers nothing they were not told, and gives the design no reason. |
| Choice between ways, or against your advice | Keep to it until a new fact or argument separates the ways. Those already weighed are not new. |
| Lasting requirement | Keep to it. If it concerns the whole project, propose it as a goal, in words they confirm. |
| Instruction, prohibition or reserved choice | Follow it, with or without a reason. Only they can lift it. A standing one belongs in the project's instructions. |

If a new argument speaks against something they chose or approved, bring it to them before you
change anything that users would notice or that is costly to undo. Otherwise change it and
report it. That gives no leave to depart from a requirement, an instruction or a reserved choice.
If you cannot tell which of these an answer was, and it matters, ask. Workers raise it with the main session.

### Reading a method

Read the full methods applicable to your work, including project
additions. Reuse complete, current methods already in context. If you have only part of a method or its instructions
have changed, read it again before continuing that work.

If your harness offers a file reader, prefer it to printing the file
with a shell command. The harness may truncate command output even
when its file reader can deliver the whole chapter.

Whichever route you use, check the returned range and any truncation
notices. Both ends can be visible while the middle is missing. Read
any missing ranges before relying on the chapter.

After context compaction, identify the activities you are continuing.
Restore the applicable methods unless their full text is still present.
A summary may preserve a decision while omitting the conditions under
which you should reconsider it. It may also keep the owner's “yes” without the
question. Before you rely on one, [find the exchange](.knowledge-architect/handbook/methods/record.md#save-the-discussion-while-you-have-it)
in the transcript.

Use references for deeper help as needed. For example, if a test
repeats the calculation it checks, [test oracles](.knowledge-architect/handbook/references/oracles.md)
can help you find an independent comparison.

## Using project tools

Use `cargo klarch` for project tools. Check the setup reference if the
build is unavailable.

As the main session, launch your harness's own agents whenever a method
calls for them or you judge that they help. You need not ask. Their work
is paid for in the same way as yours. A long search usually costs less in an agent,
because everything you read yourself stays in your context for the rest
of the session. Ask the owner before launching more than about ten at
the same time, since a large launch can use a noticeable part of their
quota. That sets no limit on a whole task. Workers from another harness, or billed separately, need
permission.

Irreversible actions need appropriate authority. Access to a tool alone
grants no authority to act. Check the request and standing instructions
to establish which decisions and actions the project has entrusted to you.

## Before changing the project

Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

That holds for a small change too, since you learn how small it is by
looking. Then use the methods lightly. A short repair needs few of their
techniques, and leaving one out is no failure. The essential
responsibilities still apply.

An **activity** is a kind of work that a handbook method addresses.
Several activities can be in progress together. For example, while
designing a change you may continue investigating and start recording
what you have learned.

When the work changes, check which methods and project standards
now apply. If a documentation repair leads you to change code,
read [Implementation](.knowledge-architect/handbook/methods/implement.md) and the project's
development standards before editing it. Look for specialised project
methods below. Reuse complete, current instructions already in context.

### When you notice another problem

Respect explicit limits on the assignment. Would leaving the problem
alone undermine the requested result or a premise it depends on?
If so, address it as part of the work. Raise any conflict with the
assignment before proceeding with the affected part.

You may make an incidental repair when the intended result is clear,
you can verify the correction and its consequences with proportionate
effort, and no consequential choice needs the owner's participation.
Consider the extra risk, delay and review effort before including it.

Correct a false statement you encounter when the evidence readily
establishes what it should say. Could a reviewer see why from the
diff or a nearby source? If the code and a documented promise disagree,
establish which needs correction before changing either. Before you bring
an outdated statement up to date, ask [what a reader will learn from it](.knowledge-architect/handbook/methods/record.md#what-will-a-reader-learn-from-this-statement).
It may need its reason added, or no longer be worth keeping.

If a worthwhile discovery remains unresolved, [record it](.knowledge-architect/handbook/methods/record.md#track-unfinished-work)
where someone can pursue it. An observation issue can preserve what
you found while the cause and remedy are still open.

## What would help the next contributor?

Look back at how you reached the result. What would someone doing
similar work have to figure out all over again? What helped you
catch a mistake or find a better approach?

- If you devised a script or a sequence of commands, consider whether
  a [maintained tool](.knowledge-architect/handbook/methods/implement.md#will-someone-have-to-devise-this-operation-again)
  would spare others the same work or prevent a recurring mistake.
- If users of the project would do something by hand again and again,
  ask whether it is [worth a tool](.knowledge-architect/handbook/methods/implement.md#is-it-worth-a-tool).
- If you reconstructed a missing explanation, ask where the next
  reader would have looked for it.
- If a method got in the way or a technique worked particularly well,
  a [retrospective](.knowledge-architect/handbook/references/retrospective.md) can help
  explain which circumstances made the difference.

Raise worthwhile opportunities with the owner or preserve them for
[later consideration](.knowledge-architect/handbook/methods/record.md#track-unfinished-work).
Decide separately whether to pursue one in this assignment.

## Before editing

The **principal checkout** is the first that `git worktree list` shows. Keep it
available for other sessions. Each task
needs its own working files, index and branch.

Use the feature worktree assigned to this task. If you need a new one,
run `cargo klarch worktree feature <branch> --at origin/main` from the principal
checkout. If that names a branch of a remote, run `git fetch` first. This
requires an initial commit. For a new repository, follow
[setup](.knowledge-architect/handbook/references/setup.md) first.

Make edits and commits, run checks and dispatch workers in the directory
printed on the first line. A separate call sent alongside a directory
change can still run in the original checkout. For example, set the
working directory on the call itself or change into it within the
same command.

**If this project integrates changes locally**, concurrent development
is safe only when everyone shares one principal checkout and its linked
worktrees. Independent clones have independent branches, even on the
same machine. Agree on a shared integration point with the owner before
starting concurrent development across clones.

## Preserve progress as you work

Commit frequently on your working branch. A checkpoint lets you
return to a trial or share an exact revision for review. Before
integration, consider whether others could follow the changes more
easily with a [different grouping](.knowledge-architect/handbook/methods/contribute.md).
Preserve historical work documents through any rewrite.

## When to seek another perspective

Seek [independent review](.knowledge-architect/handbook/methods/review.md) while a consequential
choice can still change. We recommend it before you carry out a plan that
asks for substantial changes. This can help during investigation,
design, planning, implementation or recording. Choose the timing to suit
the work.

## Essential responsibilities across activities

These are mandatory whenever they apply. Only the owner can make an
exception, for the case at hand or as a standing one recorded with its scope.

- Investigate before judging the scope of a change or deciding how to act.
  As the work evolves, investigate consequential new choices before
  relying on them. Knowledge already in context can be sufficient.
- Exercise independent engineering judgement, including when giving
  advice alone. Examine proposals critically even when the owner
  suggested or approved them. Challenge their premises, explore
  alternatives and explain consequential objections.
- Rest each design on facts and arguments, never on the owner's agreement.
  Take the owner out of the sentence. If no reason is left, look for one. If
  you find none, say so, and never make one up.
- Involve the owner in consequential design choices while they can
  still shape and understand the result. Sometimes investigation shows
  that nothing needs discussion.
- Preserve what future contributors will need to understand, use or
  reconsider the work. That includes what the owner tells you about users,
  conditions and priorities, where it would help someone decide later.
- Identify opportunities for improvement as you work. Ask what
  would make similar work easier or more reliable next time.
- Verify the result against its intended use. Choose checks that can
  expose the failures that matter here.
- Before integrating a contribution, have someone independent answer each
  question it raises and look at how its parts fit together. Send a reviewer
  for each question. One can answer them all only for a very small change.
  Nearly all work needs the project record and transcript reviewers. Tell the
  owner when you send one for everything or leave out either of these. Any
  work beyond a trivial correction gets at least one reader. One answer to
  each question is enough. Reviews of a plan do not count for the work that
  carries it out. The [review method](.knowledge-architect/handbook/methods/review.md#which-questions-does-the-work-raise)
  lists the questions. Correcting a typo, or opening an issue that only
  records an observation, needs no reader.
- Report consequential choices, limitations and unresolved concerns
  to the owner.

## Project map

Each component has its own design, grounding and issues. Use the name before the path in citations.
When a choice may be shared, look for its rationale in the enclosing component.

```text
knowledge-architect  .
├─ knowledge  crates/knowledge  — Design how projects organise, preserve and explore knowledge
│  ├─ check  crates/knowledge/check  — Check records, report violations and offer repairs
│  ├─ model  crates/knowledge/model  — Parse project files, represent knowledge and resolve citations
│  ├─ query  crates/knowledge/query  — Select and present answers from project records and dependency changelogs
│  └─ methodology  crates/knowledge/methodology  — Write and assemble the methods, references and worker briefs
├─ gates  crates/gates  — Run a project's verification suites through one command
├─ mutate  crates/mutate  — Apply targeted mutations and check which tests catch them
├─ xtask  tools/xtask  — Run this workspace's maintenance commands through cargo x
├─ version-control  crates/version-control  — Keep what the Git tools need to know together, starting with how Git behaves
│  ├─ git  crates/version-control/git  — Provide shared Git operations to the tools
│  ├─ worktree-pool  crates/version-control/worktree-pool  — Manage feature worktrees and reusable slots for workers
│  └─ history  crates/version-control/history  — Inspect and rewrite branch history
├─ cargo-reader  crates/cargo-reader  — Read Cargo manifests and workspace metadata
├─ cli  crates/cli  — Expose commands through klarch and extension binaries
├─ transcript  crates/transcript  — Read and interpret harness session transcripts
├─ testing  crates/testing  — Build test projects and exercise the checker and its extensions
└─ harnesses  crates/harnesses  — Keep what we know about how Claude Code and Codex behave

Locations and their registers
agent-config  .knowledge-architect  [issue]  — Issues with this repository’s own agent configuration
agents  docs/agents  [habit]  — What agents tend to do that our instructions and tools have to cope with
```

## Methods

- [assessment](.knowledge-architect/handbook/methods/assessment.md) — Use when problems recur across changes or you want to discover what could work better without starting from a proposal.
- [author](.knowledge-architect/handbook/methods/author.md) — Use when proposing, writing or evaluating standing instructions, including project additions and reusable worker briefs.
- [contribute](.knowledge-architect/handbook/methods/contribute.md) — Use when preparing to integrate a contribution, resolving integration failures, merging or cleaning up branches and worktrees afterwards.
- [design](.knowledge-architect/handbook/methods/design.md) — Use before any change, when questioning an existing design or when new evidence challenges a choice.
- [implement](.knowledge-architect/handbook/methods/implement.md) — Use when developing or repairing code, tests, build systems, automation or configuration that affects how software runs.
- [investigate](.knowledge-architect/handbook/methods/investigate.md) — Use before any change and when explaining behaviour, diagnosing a problem, tracing dependencies or investigating an external source.
- [plan](.knowledge-architect/handbook/methods/plan.md) — Use when work needs coordination, checkpoints or a lasting explanation of how to proceed, and when following, revising or retiring a plan.
- [record](.knowledge-architect/handbook/methods/record.md) — Use before any change, alongside design, when opening or maintaining issues and when investigation reveals a surprise, discrepancy or costly finding.
- [review](.knowledge-architect/handbook/methods/review.md) — Use when deciding what needs independent scrutiny, arranging or conducting review, reporting or addressing findings, and concluding a design discussion with the owner.

## References

- [architecture](.knowledge-architect/handbook/references/architecture.md) — Use when deciding where responsibilities belong, how to test a decision independently or what an interface should expose.
- [assessment/knowledge](.knowledge-architect/handbook/references/assessment/knowledge.md) — Use when assessing whether contributors can find, trust and challenge the project record, including after a migration.
- [assessment/methodology](.knowledge-architect/handbook/references/assessment/methodology.md) — Use when assessing how instructions and tools shape work, especially when difficulties recur or a practice has grown costly.
- [foundations](.knowledge-architect/handbook/references/foundations.md) — Use when starting a project, changing direction, editing the goal register or questioning a goal, principle or operating assumption.
- [habits](.knowledge-architect/handbook/references/habits.md) — Use when writing instructions for agents, assigning a reviewer or asking why the same mistake keeps coming back. Lists what agents tend to do without noticing.
- [handbook](.knowledge-architect/handbook/references/handbook.md) — Use before editing AGENTS.md or any handbook page. Both are generated. Find the editable sources, decide what newcomers need, configure additions or publish an edition.
- [knowledge/design-examples](.knowledge-architect/handbook/references/knowledge/design-examples.md) — Use when explaining a failure that could recur after a redesign or several choices that seem inconsistent.
- [knowledge/grounding](.knowledge-architect/handbook/references/knowledge/grounding.md) — Use when documenting evidence, organising a survey or relying on another finding with limits.
- [knowledge/organisation](.knowledge-architect/handbook/references/knowledge/organisation.md) — Use when splitting or combining subjects, writing shared introductions or maintaining a premise across several explanations.
- [knowledge/recovery](.knowledge-architect/handbook/references/knowledge/recovery.md) — Use when a missing reason could change what you preserve or when tracing a choice through earlier records and corrections. Read it before migrating a record written under earlier instructions.
- [oracles](.knowledge-architect/handbook/references/oracles.md) — Use when deciding how a test could detect a mistake, checking whether it does or investigating a surviving mutation.
- [project/published-crate](.knowledge-architect/handbook/references/project/published-crate.md) — Use when adding a published crate to knowledge-architect, before choosing its dependencies or preparing release checks.
- [prose](.knowledge-architect/handbook/references/prose.md) — Use when structuring technical explanations, comparing alternatives or communicating evidence and uncertainty.
- [retrospective](.knowledge-architect/handbook/references/retrospective.md) — Use when a working experience suggests an improvement, gathering feedback on a new method or interpreting earlier reports.
- [setup](.knowledge-architect/handbook/references/setup.md) — Use when adopting or upgrading knowledge-architect, configuring workers or diagnosing a project command that fails to start.

## Local tools

Read the [handbook index](.knowledge-architect/handbook/README.md) for worker roles. Run `cargo klarch --help` for operations. Check `.knowledge-architect/local.md` in the principal checkout for machine-specific instructions if present. In a linked worktree, find the principal checkout in the first entry of `git worktree list`.
