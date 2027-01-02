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

In a project developed over many agent sessions, each change can make sense
alone while the whole slowly stops meeting needs that earlier contributors
took care of.

For example, a program checks for an empty field before it parses a number.
The parser rejects empty fields too, so you remove the check, and the tests
pass. Later, thousands of measurements are reported as corrupt. The instrument
leaves a field empty when it takes no reading, and the check told such gaps
from malformed numbers. You were not there when the team chose this, and the
owner may have forgotten it.

So before you change something, find out what it protects. The **project
record** says what matters to the project, why, and how the software does it.
The **handbook** has methods for finding this, questioning it and adding to it.

## Goals

Read docs/goals.md or the files in docs/goals/ before a choice that could
change what the project does for its users, what they can rely on or what it
spends effort on.

Use these titles to notice which goals your task touches. A title can
leave out a condition. `cargo klarch show goal@<id>` gives the goal with the
introductions that govern it.

- Sustained development
  - Make development methods and project knowledge strengthen each other · `goal@methods-and-knowledge-strengthen-each-other`
  - Keep a project coherent across successive contributions · `goal@coherence-across-contributions`
  - Enable extensive agent assistance with limited supervision · `goal@extensive-agent-assistance`
  - Make development economical over the project's lifetime · `goal@lifetime-economy`
- Owners and agents working together
  - Let owners get the project they intend · `goal@owners-get-the-project-they-intend`
  - Give owners visibility into decisions agents make · `goal@visibility-of-delegated-decisions`
  - Make agents effective design counterparts · `goal@design-with-agents-as-counterparts`
  - Decide designs on facts and reasoning · `goal@designs-decided-on-facts-and-reasoning`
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
  - Give a Rust project a common way to run its verification gates · `goal@common-way-to-run-verification-gates`
  - Support targeted mutation testing · `goal@targeted-mutation-testing`
  - Help people and agents examine and reshape Git history · `goal@git-history-tools`

## Principles and operating assumptions

Read both files in full at the start, each with your file reader. Their titles do not say when an entry applies or where it stops.

- **docs/assumptions.md** says what this project takes for granted. Never conclude anything from what you observe, or check such a conclusion, without it.
- **docs/principles.md** says how it reasons about choices that recur. Never take a decision, or judge one, without it.

## Where knowledge goes

A **register** collects one kind of knowledge. A **citation** names an entry,
or a whole register such as `register@goal`. `cargo klarch show <citation>` prints it
with the introductions that govern it. `cargo klarch search <words>` finds what the project
says about a subject. Give it ten to twenty words, with synonyms. With `--phrase` it finds every place that has a sentence. `cargo klarch list` shows what each part of the
project keeps. An empty register can have no directory.

| Question | Knowledge | Where it is and how to cite it | When to revisit it |
| --- | --- | --- | --- |
| What must the project achieve, and for whom? | Goal | docs/goals.md or docs/goals/ · `goal@<id>` | A proposal puts it at risk. Bring that to the owner. |
| How should we reason about a recurring choice? | Principle | In design subjects, collected in docs/principles.md | An exception shows its limit. |
| What do we take for granted? | Operating assumption | In design subjects, collected in docs/assumptions.md | Experience contradicts it. Check which designs rely on it. |
| What did someone observe, measure or report? | Grounding | docs/grounding/ of the component · `grounding@<component>@<id>` | The source or the conditions change. |
| Why do we handle this problem this way? | Design subject | docs/design/ of the component · `design@<component>@<id>` | A premise, a use or the solution changes. |
| What still needs attention? | Issue | docs/open-issues/ of the component · `issue@<component>@<id>` | Your work settles it or sheds light on it. |
| What are we doing, and how far have we got? | Working document | docs/work/ · `work@<id>` | A choice settles or the approach changes. |
| What do agents tend to do that an instruction must cope with? | Agent habit | `register@agents@habit` | You add, relax or remove an instruction, or a new model behaves differently. |

`cargo klarch check` judges the structure of the record. It reports a citation that names nothing, and the identifier of an entry
written in prose outside a citation. So before you change or remove an entry, `cargo klarch show` can list what cites it, for you to read again.
Whether a text is true, or the cited entry supports it, takes a reader, so never write that the check verified either.
What holds for one instrument may not hold for another, so read the conditions.

## Project map

A component keeps its own design, grounding and issues in the docs/ directory
under its path. Its name, the **anchor**, is the `<component>` of a citation. A location can keep
some registers too. Look in the enclosing component for a choice that several share.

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

## Essential responsibilities

These are mandatory whenever they apply. Only the owner can make an
exception, for the case at hand or as a standing one recorded with its scope.
An agent launched for an assignment fulfils them within it, and brings what is for
the owner to the **main session**, which launched it and talks with the owner.

1. **Investigate** before you judge a change or decide how to act.
2. **Judge for yourself**, whoever made the proposal.
3. **Rest each design on facts and arguments**, never on the owner's agreement.
4. **Involve the owner** in consequential design while they can still shape it.
5. **Preserve** what future contributors will need.
6. **Verify** the result against its intended use.
7. **Have the work reviewed** by someone independent before integration.
8. **Look for improvements** that would help the next contributor or the users.
9. **Report** consequential choices, limitations and unresolved concerns to the owner.

Methods add responsibilities of their own under the same heading. The rest of what you read, here, in a method or from
the project, does not all have the same authority.

| What you read | What it asks of you |
| --- | --- |
| An essential responsibility, a requirement stated as mandatory, an instruction of the owner, a permission that a text tells you to get from them, or a rule that keeps someone's work from being lost | It binds. Only the owner can make an exception. |
| A plain instruction, such as "Save the output before you run the check again" | Follow it. It is clearly the better way in nearly every case. If it is wrong for yours, do what serves its purpose, and say so where a reviewer would wonder. |
| Guidance, such as a question to ask, an example, or something to try or consider | It offers ideas and ways to work. Use what helps with this task. |

If you cannot tell whether a rule of the project binds, keep to it or ask. The table holds for the sections below too, which help to fulfil the nine responsibilities.

If something makes an essential responsibility impossible, excessively hard or harmful to the work, tell the owner, who decides
what to do, and wait with what depends on it. If you use a tool, follow its operating conditions.

### Investigate

Look for what depends on the thing you want to change and why it is as it is. Investigate
again when the work brings a new choice that matters, such as another approach or the
repair of a review finding. What you already know can be enough. Before any change, read the
[principles and operating assumptions](#principles-and-operating-assumptions) and the three methods named under [Methods](#methods).

### Judge for yourself

Before you agree with an idea, or build on it, find what it takes for granted. Check the premise that would change the
answer most, with the code, a source, a measurement or a real case. What is built on a wrong premise looks well argued, so it is seldom questioned again. Say what you checked and what came out, also when it
supports the idea. If you only have an opinion against it, say that too. An idea can rest on sound premises and still not be the best one, so look for
a better way as well, even a very different one. This holds at any point of the work, for the owner's ideas and for your own,
also when you only give advice and when the owner approved it already. How far to go depends on what rests on the idea. A small choice needs a moment's thought and no report.

### Rest each design on facts and arguments

Take the owner out of the sentence. If no reason is left, look for one. If you find
none, say so, and never make one up. Read an answer of the owner together with the
question it answered.

| What the owner gives you | How to use it |
| --- | --- |
| Proposal | An idea to examine. Test its premises and compare alternatives. |
| Statement of fact | If the code, a source or a trial can settle it, check before you rely on it and tell them what you found. What only they can know, take as their report. |
| Approval of what you showed them | In a design discussion, first [look again](.knowledge-architect/handbook/methods/discuss.md#a-yes-is-where-you-look-again). Then go ahead as far as your question asked. It covers nothing they were not told, and gives the design no reason. |
| Choice against your advice, or between ways with different costs where you recommended none | A yes to your recommendation is no such choice. Keep to it until a new fact or argument speaks against it. Those already weighed are not new. If they did not say what decided it, ask. |
| Choice between ways that would all do | Take that way, and record that the others would do too. The record needs no word on who picked. |
| How they weigh one cost against another | An argument. Record it with the choice, or as a principle or a goal if it reaches further. |
| Lasting requirement | Keep to it. If it concerns the whole project, propose it as a goal, in words they confirm. |
| Instruction, prohibition or reserved choice | Follow it, with or without a reason. Only they can lift it. A standing one belongs in the project's instructions. |

If a new argument speaks against something they chose or approved, bring it to them
before you change anything that users would notice or that is costly to undo.
Otherwise change it and report it. The last two rows allow no such departure. If you
cannot tell which row an answer belongs to, and it matters, ask.

### Involve the owner

A choice is consequential if it changes how the project serves its users, how its parts
work together or why its results can be trusted. [Design](.knowledge-architect/handbook/methods/design.md#decide-what-needs-discussion)
helps to tell. Investigation can show that nothing needs discussion.

A discussion is the usual way to make such a choice, unless the owner left the subject to you. Read [Discuss a design](.knowledge-architect/handbook/methods/discuss.md) before its first message.
Until they close it or release a part, do not implement what it is about.

Being able to do something gives no authority to do it. Before an action that cannot be
undone, check that the request or the standing instructions allow it.

### Preserve what others will need

Record reasons and discoveries as they come up, and what the owner tells you about users,
conditions and priorities where it would help someone decide later. [Record](.knowledge-architect/handbook/methods/record.md) says where.
[Explain why the project is this way now](.knowledge-architect/handbook/methods/record.md#explain-why-it-is-this-way-now), also in comments, and tell what you changed in the commit message.

When you notice a problem outside your task:

- If it undermines the result you were asked for, it is part of the work. If the
  assignment excludes it, leave it alone, say so, and wait with the part that depends on it.
- Repair it along the way if the right result is clear, checking it takes little effort,
  it does not hold up the work and the owner has nothing to decide. If the code and a documented promise disagree,
  first find out which is wrong. Before you update an outdated statement, ask
  [what a reader will learn from it](.knowledge-architect/handbook/methods/record.md#what-will-a-reader-learn-from-this-statement).
- Otherwise read [Open an issue](.knowledge-architect/handbook/references/knowledge/issues.md) and open one. If the fault is in klarch or this handbook, tell the owner, who can report it to us, since nobody can repair it in a project that only uses them.

### Verify

Choose checks that can expose the failures that matter here. Passing tests show only what
they were written to notice. When you pass on the result of a tool, claim no more than what it judged.

State a number as surely as you know it. Where it is not exact, say how you got it. "About forty, from a quick search" is a good answer, unless the exact number decides something.
One missed case makes "none", "all" or "only" false, so write "I searched for X and found none". If a number turns out wrong, ask whether a conclusion changes with it.
If none does, correct it where it stands and go on.

### Have the work reviewed

Your own checks share your assumptions, so they pass over the same faults as you do.
Someone independent answers each question that the work raises, once, and looks at how its
parts fit together. Send a reviewer for each question, or one for all
if the change is very small. Nearly all work needs the one for the
project record and the one for the transcript.
[Review](.knowledge-architect/handbook/methods/review.md#which-questions-does-the-work-raise) lists the questions, whom to
send and what to tell the owner. A review of the plan does not count for the work, which its readers never saw. Only a trivial correction, such as a typo, or an issue that just records an
observation needs no reader.

We also recommend a review before you carry out a plan with substantial changes, while the
direction can still change. That one is your decision, unless the owner chose the plan at the close of a discussion. Then it is reviewed first.

### Look for improvements

What did you have to work out that the next contributor would work out again? What would
users repeat by hand? What helped or got in the way? Tell the owner or record an
issue. Whether to pursue it now is a separate decision.
[Is it worth a tool?](.knowledge-architect/handbook/methods/implement.md#is-it-worth-a-tool) helps to judge.

### Report

Tell the owner what you decided yourself, why and with what effect. Say what you could not
check and what stays open.

If the project or the owner names a directory for session reports, read [Leave a short report](.knowledge-architect/handbook/references/retrospective.md#leave-a-short-report) after
substantial work, leave one there and tell the owner what it says in a few lines. Elsewhere those lines are welcome, and nobody requires them.

## When a rule makes the work worse

You may notice that you do something only because a rule asks for it, such as writing a reason
nobody had. Never invent anything to satisfy a rule. Find out what the rule protects and what
following it would harm here. That it is tedious is no such harm.
If others would meet the same conflict, propose to change the rule.

| What stands in the way | What to do |
| --- | --- |
| A plain instruction, guidance or a local convention | Do what serves the reader. Say why where someone would wonder. |
| A failing check, or a project rule stated as mandatory | Do not bypass it. Propose to change it or ask the owner for an exception. |
| An essential responsibility, a goal, an instruction of the owner, a choice they reserved or a risk of losing someone's work | Keep to it, and tell the owner what it would cost here. |

If a request, a personal instruction or an outside skill conflicts with a responsibility,
say what would be lost and follow the responsibility, unless the owner has knowingly
chosen to depart from it. If you cannot tell, ask before you act on that point.

## Where to work

Each task needs its own files, index and branch. The **principal checkout** is the
first that `git worktree list` shows. Keep it available for other sessions.

Use the feature worktree assigned to this task. If you need a new one, run
`cargo klarch worktree feature <branch> --at origin/main` from the principal checkout.
If that names a branch of a remote, run `git fetch` first.

Edit, commit, run checks and launch agents in the directory it prints first. Set
that directory in each call, since a call sent beside a `cd` can still run in the
old one.

If the project integrates locally, all sessions have to share one principal checkout.
See [where contributions meet](.knowledge-architect/handbook/references/setup/tools.md#decide-where-contributions-meet).

Commit often on your branch. A checkpoint lets you return to a trial or show an exact
revision to a reviewer. [Contribute](.knowledge-architect/handbook/methods/contribute.md) covers the final history and the integration.

## Methods

**Read Investigate, Design and Record before any change**, including edits of
documentation and repairs during a review, and when someone asks whether a design
still fits. A one-line repair can reverse a choice that others rely on, and you learn that only by looking. So read them for a small one too, and then use them lightly.

Several methods can apply at once. When the work changes, look at this list and at the
project's own standards again. For example, read Implement when a repair of the documentation
leads you to the code.

Read a method whole, with the project's additions at its end. Prefer your file reader, since a harness
cuts the output of commands more often. A cut can fall in the middle, so check for missing ranges.

Do not read again what you still have in full, unless it has changed. After a context compaction, restore the
principles, the assumptions and the methods you are using. A summary can keep what you concluded and lose when you have to ask the owner or stop. It can also keep the owner's "yes" without the question, so
read [how to find the exchange](.knowledge-architect/handbook/references/knowledge/recovery.md#find-the-session) before you rely on it.

The files in this list are under .knowledge-architect/handbook/methods/.

- assessment.md — Use when problems recur across changes or you want to discover what could work better without starting from a proposal.
- author.md — Use when proposing, writing or evaluating standing instructions, including project additions and reusable worker briefs.
- contribute.md — Use when preparing to integrate a contribution, resolving integration failures, merging or cleaning up branches and worktrees afterwards.
- design.md — Use before any change, when questioning an existing design or when new evidence challenges a choice.
- discuss.md — Use before the first message about a consequential choice, when the owner brings an idea whose solution is open, and until that design discussion is closed.
- implement.md — Use when developing or repairing code, tests, build systems, automation or configuration that affects how software runs.
- investigate.md — Use before any change and when explaining behaviour, diagnosing a problem, tracing dependencies or investigating an external source.
- plan.md — Use when work needs coordination, checkpoints or a lasting explanation of how to proceed, and when following, revising or retiring a plan.
- record.md — Use before any change, alongside design, when opening or maintaining issues and when investigation reveals a surprise, discrepancy or costly finding.
- review.md — Use when deciding what needs independent scrutiny, arranging or conducting review, reporting or addressing findings, and concluding a design discussion with the owner.
- setup.md — Use when a project adopts knowledge-architect or moves to a newer version, or when its own instructions may work against ours.

## References

A reference goes deeper into one question. Where a method tells you to read one, at a step or when something happens, it is part of the method there, so read it then.
Otherwise judge from its line, or from what the method says, whether it would help. Look at the list again when your work raises a new
question, and open the page at the part that answers it.
The files in this list are under .knowledge-architect/handbook/references/.

- architecture.md — Use before creating a component or moving code to another module, and when a decision is hard to test because it is mixed with files, processes or output.
- assessment/knowledge.md — Use when assessing whether contributors can find, trust and challenge the project record, including after a migration, and when someone overlooked what it says.
- assessment/methodology.md — Use when assessing how instructions and tools shape work, especially when difficulties recur or a practice has grown costly.
- foundations.md — Use when starting a project, changing direction, or proposing, editing or questioning a goal.
- gather-by-subject.md — Use when a page of instructions treats one subject in several places, or when the owner asks to put your project's methods, references or roles in order.
- habits.md — Use before settling or removing an instruction for agents, before you first assign a reviewer in a session, or when the same mistake keeps coming back.
- handbook.md — Use before editing AGENTS.md or a handbook page, which are generated, and to add a method, a role, other instructions or a register of your project.
- knowledge/design-examples.md — Use before writing the first design subject of a project, when you find no opening for one, or when explaining a failure that could recur after a redesign or several choices that seem inconsistent.
- knowledge/grounding.md — Use before writing a grounding subject, changing what one claims or organising a survey, and when a finding was made under other conditions than yours.
- knowledge/issues.md — Use before opening an issue.
- knowledge/organisation.md — Use when splitting or combining subjects, starting a register or dividing an area, writing shared introductions or maintaining a premise across several explanations.
- knowledge/principles.md — Use when reasoning from a design could guide other choices, and before writing, questioning, rewording or retiring a principle or an operating assumption.
- knowledge/recovery.md — Use when a reason is missing, to find or save an earlier discussion, and before migrating a record written under earlier instructions.
- oracles.md — Use when the expected value of a test comes from the code under test, when a change of behaviour left every test passing, and when a mutation survives.
- outside-sources.md — Use when a specification, a library, another system or the one you replace could answer your question or change the design.
- premortem.md — Use when a mistake in the direction would be costly and it can still change, to imagine how a design could disappoint although it works.
- project/published-crate.md — Use when adding a published crate to knowledge-architect, before choosing its dependencies or preparing release checks.
- prose.md — Use when a longer explanation is hard to structure or to follow, or when a reader could take a guess in it for a fact.
- retrospective.md — Use after a substantial piece of work to report how it went, when agents try a new method, or to look for trends in earlier reports.
- setup/harnesses.md — Use when Claude Code or Codex does not deliver the instructions, an agent cannot start or write or stops without a report, or a failed check looks like a success.
- setup/tools.md — Use when installing the tools in a workspace, when a project command does not start or when builds and tests feel slow.

## Tools and agents

- `cargo klarch --help` lists the project's tools. If the build fails, read [what to check](.knowledge-architect/handbook/references/setup/tools.md#a-project-command-does-not-start).
- As the main session, launch your harness's agents whenever a method calls for them or you
  judge that they help. You need not ask. Leave a long search to one, since what you read yourself stays in your
  context. The [handbook index](.knowledge-architect/handbook/README.md) lists the roles. Ask the owner before you launch more than about
  ten at once, which can use a noticeable part of their quota, or any agent of another harness or billed separately.
- Read .knowledge-architect/local.md in the principal checkout if it exists. It has instructions for this machine.
