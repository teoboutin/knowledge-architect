# Handbook

## Methods

- [assessment](methods/assessment.md) — Use when problems recur across changes or you want to discover what could work better without starting from a proposal.
- [author](methods/author.md) — Use when proposing, writing or evaluating standing instructions, including project additions and reusable worker briefs.
- [contribute](methods/contribute.md) — Use when preparing to integrate a contribution, resolving integration failures, merging or cleaning up branches and worktrees afterwards.
- [design](methods/design.md) — Use before any change, when questioning an existing design or when new evidence challenges a choice.
- [discuss](methods/discuss.md) — Use before the first message about a consequential choice, when the owner brings an idea whose solution is open, and until that design discussion is closed.
- [implement](methods/implement.md) — Use when developing or repairing code, tests, build systems, automation or configuration that affects how software runs.
- [investigate](methods/investigate.md) — Use before any change and when explaining behaviour, diagnosing a problem, tracing dependencies or investigating an external source.
- [plan](methods/plan.md) — Use when work needs coordination, checkpoints or a lasting explanation of how to proceed, and when following, revising or retiring a plan.
- [record](methods/record.md) — Use before any change, alongside design, when opening or maintaining issues and when investigation reveals a surprise, discrepancy or costly finding.
- [review](methods/review.md) — Use when deciding what needs independent scrutiny, arranging or conducting review, reporting or addressing findings, and concluding a design discussion with the owner.
- [setup](methods/setup.md) — Use when a project adopts knowledge-architect or moves to a newer version, or when its own instructions may work against ours.

## References

- [architecture](references/architecture.md) — Use before creating a component or moving code to another module, and when a decision is hard to test because it is mixed with files, processes or output.
- [assessment/knowledge](references/assessment/knowledge.md) — Use when assessing whether contributors can find, trust and challenge the project record, including after a migration, and when someone overlooked what it says.
- [assessment/methodology](references/assessment/methodology.md) — Use when assessing how instructions and tools shape work, especially when difficulties recur or a practice has grown costly.
- [foundations](references/foundations.md) — Use when starting a project, changing direction, or proposing, editing or questioning a goal.
- [gather-by-subject](references/gather-by-subject.md) — Use when a page of instructions treats one subject in several places, or when the owner asks to put your project's methods, references or roles in order.
- [habits](references/habits.md) — Use before settling or removing an instruction for agents, before you first assign a reviewer in a session, or when the same mistake keeps coming back.
- [handbook](references/handbook.md) — Use before editing AGENTS.md or a handbook page, which are generated, and to add a method, a role, other instructions or a register of your project.
- [knowledge/design-examples](references/knowledge/design-examples.md) — Use before writing the first design subject of a project, when you find no opening for one, or when explaining a failure that could recur after a redesign or several choices that seem inconsistent.
- [knowledge/discussions](references/knowledge/discussions.md) — Use to find what the owner said and the question they answered, as after a compaction, and before saving a discussion.
- [knowledge/grounding](references/knowledge/grounding.md) — Use before writing a grounding subject, changing what one claims or organising a survey, and when a finding was made under other conditions than yours.
- [knowledge/issues](references/knowledge/issues.md) — Use before opening an issue.
- [knowledge/organisation](references/knowledge/organisation.md) — Use when splitting or combining subjects, starting a register or dividing an area, writing shared introductions or maintaining a premise across several explanations.
- [knowledge/principles](references/knowledge/principles.md) — Use when reasoning from a design could guide other choices, and before writing, questioning, rewording or retiring a principle or an operating assumption.
- [knowledge/recovery](references/knowledge/recovery.md) — Use when a reason is missing or unconvincing, before a substantial search through history, and before migrating a record written under earlier instructions.
- [oracles](references/oracles.md) — Use when the expected value of a test comes from the code under test, when a change of behaviour left every test passing, and when a mutation survives.
- [outside-sources](references/outside-sources.md) — Use when a specification, a library, another system or the one you replace could answer your question or change the design.
- [premortem](references/premortem.md) — Use when a mistake in the direction would be costly and it can still change, to imagine how a design could disappoint although it works.
- [project/published-crate](references/project/published-crate.md) — Use when adding a published crate to knowledge-architect, before choosing its dependencies or preparing release checks.
- [prose](references/prose.md) — Use when a longer explanation is hard to structure or to follow, or when a reader could take a guess in it for a fact.
- [retrospective](references/retrospective.md) — Use after a substantial piece of work to report how it went, when agents try a new method, or to look for trends in earlier reports.
- [setup/harnesses](references/setup/harnesses.md) — Use when Claude Code or Codex does not deliver the instructions, an agent cannot start or write or stops without a report, or a failed check looks like a success.
- [setup/tools](references/setup/tools.md) — Use when installing the tools in a workspace, when a project command does not start or when builds and tests feel slow.

## Worker roles

- [architecture](roles/architecture.md) — Use when a responsibility, an interface or a representation other parts rely on changes. Asks whether someone could change it later without understanding everything around it.
- [cold](roles/cold.md) — Use when someone will act on a plan or a guide without having seen the discussion behind it. Give it only what that reader would have.
- [correctness](roles/correctness.md) — Use when code, tests or automation change behaviour. Looks for consequential failures and asks whether the tests would notice them.
- [fitness](roles/fitness.md) — Use when a plan or a change affects what users can do or were told to rely on. Asks whether it serves the need without breaking an existing promise.
- [foundations](roles/foundations.md) — Use when a goal changes, or when a project starts or changes direction. Asks whether the commitments still fit together and say what the owner wants.
- [general](roles/general.md) — Use for a very small change, for work that raises no specialist's question, or to see how parts that specialists examined fit together. Otherwise send the specialist of each question.
- [instructions](roles/instructions.md) — Use when instructions an agent receives change. Tries them as delivered and asks whether the reader can act on them.
- [knowledge](roles/knowledge.md) — Use when a design, a finding or the reasons behind the code change, even if no record was edited, or when an issue closes. Asks what is missing from the record, what readers could not find and which conclusions elsewhere no longer hold.
- [searcher](roles/searcher.md) — Use to answer a question that takes reading across code, records, history or external sources, to challenge a selection independently or to examine a whole collection.
- [specification](roles/specification.md) — Use when the project claims to follow an external specification, a format or a paper. Name the source and its version and leave out your own reading of it.
- [transcript](roles/transcript.md) — Use when you settled something with the owner or carried out substantial work without them. Compares the exchange with the result and with what the owner was told. Give it the transcript and the reports the session received.
