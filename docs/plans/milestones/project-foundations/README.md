# Foundations of project knowledge

## Status and audience

Plan for implementers and reviewers who missed the December discussion. Begin at
2d2551b62 and reconcile any intervening changes. The owner accepted this direction
through Q100. The proposed foundations below still need examination and an owner
ruling on commitments. This branch prepares the plan and records related open work.

**Discussion notes after the plan merge (Q101–102).** Carry these owner
clarifications into Stages II and III when revisiting the plan after the
roadmap discussion. Goal wording remains open.

- **Participation matters in itself.** Reduce supervision while preserving
  opportunities to reason together about behaviour and implementation
  architecture. Even an excellent explanation afterwards cannot give owners
  the same opportunity to shape the reasoning, learn how the system works
  and discover when their goals lead it astray. Consider this purpose
  separately from authority and visibility when revisiting A2 and B1–B3.
- **Understanding has a useful depth.** Here the owner wants to know component
  purposes, API shapes including internal crates, data representations, where
  knowledge lives and how the testing architecture earns confidence. That
  leaves room to delegate function details and individual interactions.
  In scientific work, explain the algorithm, perhaps in pseudocode, show
  evidence that the implementation follows it and identify practical
  workarounds, when they apply and how they depart from theory.
- **Owners also forget.** Agent assistance lets small teams maintain several
  substantial projects with long gaps between visits. When weighing what to
  preserve under C1, ask whether even the original contributor could recover
  an external fact later. Keep its source, circumstances and uncertainty.

**Roadmap discussion (Q103–118).** Continue the bounded Stage I migration,
keeping existing search usable. Discuss worker and evidence improvements in
parallel. Decide before integration review whether any should land first.
Reopen the organization of Stages II and III before implementing them.
Reconsider Work and evidence before rewriting the methodology.

- Preserve exploration before acting, deliberate design, owner participation,
  verification, knowledge preservation and independent scrutiny. Treat methods
  as guidance unless their use is itself essential. A remedy for one failure
  can become brittle as exceptions accumulate. Examine the failure and other
  applications before generalizing the remedy. Make the methodology readable
  by owners as well as discoverable by agents.
- Investigate an activity journal as a view of existing observations. Keep
  execution recovery. Try reconstructing an undertaking without requiring the
  agent to declare or maintain one. A pointer to a repair can aid verification
  but cannot establish it. Distinguish evidence of correctness from evidence
  of following a method.
- Give reviewers the investigative capabilities of the main session, including
  Git, targeted experiments and access to relevant evidence on demand. Preserve
  independent first readings where they matter. The implementer runs routine
  gates. Reconsider review responsibilities together, including issue-only
  branches, before deciding how many assignments they warrant.
- Explore directed searches alongside planning while retaining exhaustive
  examination. Revisit semantic relations, iterative audits and larger real
  applications before optimizing retrieval against a changing record.
  These are directions for discussion. The implementation sequence beyond
  Stage I and the detailed mechanisms remain open.

**Worker and journal discussion (Q119–141).** Carry these directions into
the redesign before Stage II. They describe future work.

- Let investigators and reviewers run targeted experiments in isolated
  checkouts. Explain the cost of commands that dispatch agents. Ordinarily
  leave those launches to the main session, with room for wider assignments.
- Start with one main session per undertaking and independent parallel work.
  Prioritize review preparation, investigation and knowledge preservation.
  Use existing transcripts for ordinary recovery.
- Offer a separate local `klarch journal` view over transcripts, Git, operations
  and reports. Associate new operations with their originating sessions.
  Distinguish observed links from inferred ones and allow explicit links.
  Prefer meaningful questions and results over a log of every invocation.
  Failure to capture optional evidence should leave ordinary commands usable.
  Preserve the persistence needed for safe execution.
- A voluntary observation needs only text. Recover provenance where possible.
  Explore observations when judging what to preserve. No individual action,
  disposition or justification is owed. Preserve selected evidence in Git
  separately. Keep standing instructions and current contracts in maintained
  project homes. Advise owners against autonomous external memory for those
  purposes and leave harness configuration to them.
- Omit cross-session sharing initially. Keep deliberate historical inquiry
  separate from automatic delivery. See
  `issue@knowledge-architect@sharing-tentative-observations`.

## How the work is done

Open each session with “Continue project foundations at [slice]. Recover the branch,
last reviewed checkpoint, unsettled questions and changed premises before editing.”
Read this milestone and the relevant slice. The execution route must work
without prior conversation. During review give an independent implementer the plan,
standards and checkout alone. Reserve transcripts, reconstructed deliberation and
search judgements for informed readers. Repair gaps in the plan itself. Recover outstanding Work
and compare the actual tree with the plan. Keep a short
handoff in branch history at each checkpoint. Identify what was checked, what is
provisional, what changed and which dependent work needs another look.

Merge the reviewed plan separately first if nothing major reopens. If a substantial question reopens, the owner
also permits starting unaffected work on a separate branch while it is settled.
Keep disputed decisions and dependent implementation pending. A major reopening
defeats a load-bearing reason, premise or acceptance criterion, or requires a
reserved ruling. Hold the plan merge until settled. For unaffected work start
from current main and read the exact unmerged plan revision separately. Identify
the revision and why the affected premise cannot change that work in its handoff.
Once the reviewed plan lands, inspect the history move onto updated main, reconcile
the implementation against the landed text and repeat affected checks and review
before its own merge.

Use two implementation integrations. Merge I after its own review. Iterate II and
III on one branch. The owner approved this exception to separate slice landings.
During transition the agreed redesign takes precedence over conflicting legacy
instructions. Apply new guidance as it becomes usable. Preserve unrelated constraints,
normal gates, owner reservations and independent review. Avoid demanding global
consistency from a deliberately partial draft.

### Reuse the search across slices

The slice is a unit of implementation and testing. Keep a fit examination before
each slice even in the originating session. In
`issue@methodology@a-spec-worked-without-its-design-audit-missed-a-critical-gap`
the tree already contradicted a premise about what a reader would see. The earlier
review missed it. Before building, trace consequential assumptions to actual
callers and what each receives. Require a second reader or a focused search where
that trace leaves a consequential doubt. The case supports doing this even on an
unchanged tree. Whether fresh dispatch would have caught it remains unknown.
 For this milestone, replace the
usual fresh dispatched audit per slice with the following fit check. Preserve the
independent cold reading of the plan and the reviews at the checkpoints below.

1. At each integration recover the planning inventory, outstanding findings and
   changes since the baseline. Compare the active plan with the actual tree. A prior
   search reports what its reader considered under a particular question.
2. Before each slice read its named dependencies and affected local subjects. Use
   `worklist --seeds-from` with the slice README, both work documents and the actual
   planned paths to find neighbours when useful. Compare identities with the prior
   assignments. Inspect previously uncovered candidates, changed entries, unmet
   premises and newly relevant issues or watches. Read consequential entries whole.
3. Reconsider the proposed effects independently of the earlier verdicts. If the
   evidence settles the question, carry the result in the checkpoint handoff.
   A changed premise, disputed interpretation, uncovered dependency outside the
   local subject or change of scope can warrant a focused new search. State the
   unanswered question and bound the search to it. Return reserved choices to the
   owner. Preserve coverage gaps and repairs for the next checkpoint.
4. For a newly introduced subject or changed premise check the relevant record
   before deciding, even where an earlier search judged the same entries unrelated.
   Two initial cases and 23 further instances are recorded in
   `issue@orchestration@a-record-search-misses-what-is-added-after-it`.
   The first case already supplied the work to the reader. Contrary to the
   description at L30086, later expansion is not established as its cause.
   Log cost and any misses in checkpoint commits for the integration reviews
   and the issue identified under Harvest.
   This execution experiment leaves that broader question open. The
   owner has not scheduled reconsideration of the general search policy.
   Preserve that boundary when examining methodology in slice 12.
5. Reconcile cross-component effects at integration. Repeat examination when facts
   change. Do not treat a repeated identity alone as proof that a judgement transfers.

Rehearsing on the tree of “[plans] Complete the execution record and parked leads”,
fifteen worklists produced 51 assignments and 1,258 requests for judgement over
374 distinct entries. Use each slice as the seed source, both READMEs as work,
the files in its checked path references as planned paths and the default word
bound. Count report rows by identity. This refresh supersedes the earlier draft
figures at L29976. Thirty-four entries appeared in every slice. Twenty-six entries were outside both the earlier
700-entry inventory and the 499 entries assigned in the focused search. These
figures describe the rehearsal, without implementation edits or later revisions.
They measure overlap, not the cost or adequacy of the judgements. Refresh from
the live tree before relying on coverage.

| Checkpoint | Independent examination |
| --- | --- |
| Plan | Recover the discussion, compare the proposed scope and try planning an implementation cold. |
| I | Test model invariants, checker, selection, setup and the minimally adapted real record together. |
| II | Judge delivery and methods against the original purposes and discussion, including when a reference goes unread. |
| III foundations | Read the whole home, test authority and material differences, return commitments to the owner. |
| III migration | Inspect bounded subjects, omissions, over-retention and consequences for other components. |
| Integration | Revisit changed checkpoints and examine code, documentation and activities together under the resulting foundations. |

Review transcripts at consequential transitions and at closing. Preserve discrepancies
and independent findings for resolution. A self-consistent method can still betray the
purpose it was designed for.

## Names

A foundation is a goal, principle or operating assumption. Grounding and design complete
the five kinds distinguished below. A subject is a coherent question, often one level-two
section of a component's design. A reference in delivery is an independently retrievable
methodological text. A citation in the record connects knowledge at two sites.

## What the work is

An individual owner can direct substantial work with agents. Even if each contribution
looks sound, successive sessions can gradually lose the reasons behind the system.
Design for an agent starting without prior session knowledge. An agent arriving tomorrow cannot infer the intended users, operating environment or
cost of failure from the code alone. Preserve the means to recover those distinctions
and to change course deliberately.

| | Methodological knowledge | Project knowledge |
| --- | --- | --- |
| Question | How can we carry out this activity well? | What matters here and how do we know? |
| Source | Reusable experience across projects | This project's owners, investigations, design and experience |
| What we provide | Methods, engineering guidance and tools | A way to record, check, maintain and explore what the project learns |
| Select by | Activity and role | Subject and dependencies |
| Watch for | Mechanical procedure displacing judgement | Unsupported claims accumulating across contributions |
| Maintained by | Method authors learning from use | Contributors to the adopting project |
| What improves it | Examine real applications and revise the method | Revisit facts, reasoning and uncertainty as the project changes |

The methods help contributors improve the local record. Recovering that record
lets later contributors apply the methods with better judgement. Keep this two-way
relationship explicit even when the diagram cannot render.

Preserve this comparison and the feedback relationship in the public introduction.

```mermaid
flowchart TD
  M[Shared methods] --> W[Work on a project]
  K[Project knowledge] -->|Relevant context| W
  W -->|Produce and revise| K
  W -->|Implement and verify| S[Software]
  S -->|Observations| K
  W -->|Voluntary transfer of experience| M
```

## What is already decided

Use the [exchange](transcripts/1.txt), [deliberation](deliberation.md) and
[design inventory](search/discussion-1.txt) and
[focused search](search/discussion-2.txt). The [execution clarification](transcripts/2.txt) omits worker events.
The excerpts skip eight progress messages between L29142 and L29806.
The exchange preserves message numbers
through compaction. Session identifiers, machine paths and quota details are omitted.
The generated discussion lines omit unrelated verdicts. Only the 505 and 363 listed
identities document prior judgements here. Treat an absent identity
or an unrecoverable judgement as uncovered. Reassess the live subject.

The exploratory inventory covered 636 design heads and 64 foundations across twelve
assignments. Its supplementary judgements are leads. One comparison on the same
57 entries found both readers considered pruning and loss. This gives no estimate
of general performance. Start with shared guidance for capable agents and revisit if
actual use shows materially different reactions.

The baseline scan found 875 checked occurrences pointing to the existing goals
and principles. These include 263 in open issues and 49 in the history commands
milestone and its deliberation. Only four of 71 methodology heads carried explicit
links in that count. Read the methodology by subject even when no incoming link
suggests it. Recompute the counts before migration, excluding this plan from
comparisons with the baseline.

Keep existing architecture except for the following scoped changes and the specific
dependencies in the slice audits.

| Current choice | Reconsider when |
| --- | --- |
| `design@methodology@search-record-kept-per-occasion` and `path@methodology@src/guidance/execution.txt` | For this milestone only, local fit checks replace routine dispatch and its generated files. Record subjects, inputs, gaps and judgements in checkpoint commits. A new search still uses current work alone and preserves generated fit lines beside its slice and in the audit commit. Keep independent split checks, review and escalation. |
| `design@model@design-principles`, `design@model@relies-on-list`, `design@check@labelled-lists-checked` | I extends root ownership and replaces the applicability spelling and allowed reliance cases. |
| `design@query@seeded-selection`, `design@check@orphan-rejected-entry` | I joins assignment of applicable kinds and admits assumptions supporting rejections. |
| `design@methodology@guidance-selection`, `design@methodology@goal-review-stops-on-old-wording` | II adds optional retrieval and replaces specification-oriented goal work. |
| `design@methodology@fork-choice-in-weak-form`, `design@methodology@record-gate`, `design@methodology@partition-by-argument` | II revises delegation, retention and organization. |
| `design@methodology@plan-lifetime`, `design@methodology@review-axes` | II changes recording timing and the relevant review tests. Keep independent examination. |
| `design@knowledge-architect@this-repository-s-consumer-interface`, `design@knowledge-architect@version-lockstep` | III rechecks the rationale against independent products. No automatic packaging change follows. |

## Criteria

### Continuity and correction `##future-work`

Owner purpose, Q1–20. A later contributor can recover what matters and challenge
a mistaken premise without silently changing a commitment.

### Useful discretion `##agent-judgement`

Method constraint, Q25–51. Mechanical help leaves decisions requiring judgement
visible and gives the agent a way to make them. Preserve owner control and visibility.

### Honest recovery `##preserve-meaning`

Migration constraint, Q52–100. Compare the reasons and authority recoverable before
and after each change. Check for both lost knowledge and invented obligations.

## New names, in one place

```text
docs/assumptions.md                 new root home, alternatively docs/assumptions/
assumption                          new built-in register, entries at heading three
Applies to                          principles and assumptions, replaces Constrains
Relies on                           existing optional label, typed in the model
foundations                         methodology activity replacing goal setting
klarch reference                    new CLI operation, corresponding MCP access
implementation architecture         initial engineering reference subject
knowledge preservation              initial recording reference subject
```

## Decided design

### Foundations

Classify a claim by what a reader may do with it. A passage may contain several claims.
How abstract it sounds and whether someone can argue for it are poor tests of authority.

| Kind | Reader's question | Response to contrary evidence |
| --- | --- | --- |
| Goal | What does the owner independently require or want? | Explain the conflict and seek an owner ruling before changing the commitment. |
| Principle | What reasoning should guide similar choices? | Apply it, explain a warranted departure or revise under ordinary design authority. |
| Assumption | Which conditions or ordinary expectations do we rely on, and where? | Check applicability and revisit dependants if the premise fails. |
| Grounding | What was observed, reported or inferred, by whom and under which conditions? | Verify at source, qualify, refresh or correct. |
| Design | How does this work, which choices are intentional and why? | Compare current alternatives and consequences under the actual authority available. |

Ask whether the owner would still require the property if a better solution served
all other purposes without it. Would they accept a contribution extending support
beyond a stated limit at no detriment to intended uses? Rust is the priority. Git
with linear history is a working condition. A record of successful single-session
discussions can support an expectation. It cannot prove the next discussion will fit.
Keep an expectation local when a single design accounts for all reliance.

Prefer repository storage. Avoiding a second service is the strongest reason. The record travels with the code and works
offline. Revisit for large artifacts. Opening an issue can require a PR. The owner sees drawbacks and regards the other reasons individually as modest. Keep portability,
with specific platforms and release checks in design. Main can tolerate a platform
failure outside the release guarantee. Existing projects reconcile path conflicts
and recover undocumented knowledge themselves. Allow incomplete starts. The mere possibility that an adopter already uses a path cannot veto a useful
register or check. Experimental
migrations can require work without permitting destruction of existing data.

### Engineering and preservation

Use structure when a declared distinction enables checking, selection or composition.
Give agents a method for judging questions the tool cannot resolve. For example, on
ambiguous file ownership gather evidence and ask the main session, leaving irreversible
choices to the owner unless they explicitly authorized the action or its defined
class. General technical discretion does not authorize an irreversible correction. Consumers arrange trust and sandboxing.
Execution permission alone establishes no authority over project direction.

Design behaviour and implementation in dialogue. Use lightweight evolving notes when
helpful. Resolve consequential implementation and testing choices early. Avoid a
second implementation in plan snippets. Verify examples before reliance. Evaluate
current alternatives on their merits, including changed conditions. Then consider real
transition costs. Documentation effort can affect scheduling but cannot alone justify
dropping the better idea. Report decisions to the owner. A past approval alone does
not reserve every revision.

Classify first, decide what is worth keeping, then choose its home. Consider the
future error an omission could cause and the misleading obligation a retained claim
could create. Preserve useful incidental discoveries from bounded investigations.
Keep explanatory architecture together where readers need it together. Split for
independent use or evolution. Record uncertainty, ties and the actual basis for a
choice. A compulsory losing rival invites plausible invented arguments.

| Economy | First action | Example |
| --- | --- | --- |
| Knowledge | Ask what the next reader loses if this goes unrecorded. | Keep an unexpected environmental limit even if checking it again is cheap. |
| Delivery | Select what is useful now | Offer an optional worked example on demand. |
| Expression | Shorten only after checking preserved meaning | Keep explicit lists where conditions would blur in a sentence. |

Prefer one maintained source. Check whether a local explanation actually saves the
reader a lookup and whether it can drift. Cite for a specific reader inference or
mechanical use. Approval of a particular choice does not make the goal about owner
control its rationale. Try the same instructions in an adopting project lacking that
goal. Repair any instruction or reviewer test that would demand such a citation.

### Model and migration

Model the observed source and the valid knowledge separately. Resolve applicability
once. A misspelling in a trial list excluded an entry from selection even though
checking diagnosed it. Include uncertain cases visibly. Separate optional reliance
from applicability and preserve direction, including assumptions relying on decisions
and decisions relying on assumptions. Declared structure cannot establish truth.
Keep component selection despite some overdelivery. Revisit if the number of
principles makes them hard to explore. More precise filters need
better semantics and evidence of retrieval.

Record settled, immediately applicable knowledge as it becomes useful. Open an issue
on discovering a discrepancy in the existing record and establish which side needs
repair. Use plans for proposed behaviour. Within one branch the record may precede the
code. Make it true before merging. Reconcile
progressive edits against the original deliberation. Preserve the actual words of
historical material when retiring checked identities. Never silently reinterpret a
quotation as referring to a new commitment.

## Mapping tables

The following inventory carries the agreed coverage from L28689 into Stage III.
Examine the wording under the new activity. Preserve the limited priorities.

- Respect owner authority.
- Preserve quality and continuity when pursuing efficiency. Keep investigation
  and recording sufficient for autonomy.
- Where needs conflict, prioritize substantial, long-lived projects over convenience
  for smaller or shorter work. Scale imposes no minimum for adoption.
- Leave other trade-offs to design judgement.

### A. Sustained development

| Goal | Intended meaning |
|---|---|
| **A1. Sustain substantial software projects across successive contributions** | Support long-term development, maintenance and intentional evolution, including projects too large for any participant to understand in their entirety. |
| **A2. Enable extensive agent assistance with limited human supervision** | Allow small teams and individual owners to undertake substantial work, concentrating their attention on domain questions, direction and consequential choices. |
| **A3. Make development economical over the project's lifetime** | Reduce unnecessary human effort, inference expenditure, repeated investigation and maintenance work while preserving sufficient understanding and quality. |

### B. Collaboration and authority

| Goal | Intended meaning |
|---|---|
| **B1. Preserve the owner's direction and authority** | The owner establishes the project's purposes and controls irreversible commitments, with the ability to delegate authority deliberately. |
| **B2. Give the owner meaningful visibility into agent decisions** | Enable the owner to understand what agents decided, recognize departures from their understanding and intervene when necessary. |
| **B3. Make agents effective design counterparts** | Enable agents to contribute unfamiliar knowledge, investigate alternatives, challenge premises and improve the owner's understanding of possible solutions. |

### C. Project knowledge

| Goal | Intended meaning |
|---|---|
| **C1. Preserve the knowledge needed to understand and develop a project** | Include purposes, domain understanding, investigations, decisions, reasoning and unresolved matters, with appropriate attribution and uncertainty. |
| **C2. Maintain the integrity of project knowledge** | Help projects identify obsolete, contradictory, unsupported and inconsistent information, including disagreement with the implementation. |
| **C3. Make project knowledge discoverable and usable by agents and tools** | Enable mechanical examination, selection and composition of relevant knowledge, including knowledge specific to an adopting project. |
| **C4. Help people explore and understand a project** | Enable human readers to navigate its documentation, understand decisions and relationships, and reach relevant implementation material. |
| **C5. Support publication of documentation for independent readers** | Allow documentation to reach readers outside the development environment, including documentation intended for users of the software. |

### D. Software development knowledge

| Goal | Intended meaning |
|---|---|
| **D1. Provide usable methodologies for the development activities we undertake to support** | A project should be able to carry out those activities without having to invent the missing parts of the methodology itself. |
| **D2. Help projects develop good software** | Improve correctness, architecture, maintainability, testing and the ability to evolve the implementation, drawing on reusable engineering knowledge. |
| **D3. Make agent contributions understandable and reviewable by people** | Help people examine the changes made, their organization, their consequences and the reasoning behind them. |
| **D4. Accumulate and share useful development experience** | Learn from actual use across projects, improve the shared methodology and allow adopters to contribute relevant experience voluntarily. |

### E. Intended projects and adoption

| Goal | Intended meaning |
|---|---|
| **E1. Serve primarily Rust projects developed with substantial agent assistance** | Prioritize Rust and Cargo projects, including projects containing components implemented in other languages. |
| **E2. Support the use of multiple agent harnesses** | Allow a project to use any combination of supported harnesses while retaining the essential methodological capabilities. |
| **E3. Make adoption accessible to new and existing projects** | Provide an understandable path to using the methodology and tools, including while a project's accumulated knowledge remains incomplete. |
| **E4. Accommodate project-specific knowledge and development needs** | Allow projects to represent their own domain knowledge, introduce appropriate checks and adapt the shared methodology to their circumstances. |

### F. Independently useful engineering tools

| Goal | Intended meaning |
|---|---|
| **F1. Provide independently usable project verification gates** | Allow a Rust project to collect its verification operations behind a common invocation, with accessible results and diagnostics. |
| **F2. Provide independently usable targeted mutation testing** | Allow a project to examine whether its verification detects particular changes chosen by its developers or agents. |
| **F3. Provide independently usable Git history tools** | Make the useful history operations available to projects that haven't adopted the wider documentation and methodology framework. |

### Candidate assumptions

| Assumption | What it permits us to rely on |
|---|---|
| **The main agent can exercise substantial independent engineering judgement.** | Complex design discussions, delegated investigation, critical examination of results and flexibility in applying guidance. |
| **A new contributor can start without knowledge of prior sessions.** | Supply enough orientation and recoverable knowledge to work independently of session memory. |
| **Routine agent operations can proceed independently.** | Mechanical workflows and delegated work can operate without continuous human approval. Consumers arrange suitable trust and isolation. |
| **The project's owner can establish its intended direction and settle reserved questions.** | Consequential questions have an appropriate authority to reach, potentially after an interruption. |
| **Projects use Git and ordinarily develop through linear history.** | Branch operations, history examination, review preparation and existing rewrite algorithms. |
| **Adopting projects take responsibility for reconciling and recovering their existing knowledge.** | Adoption can proceed without knowledge-architect reconstructing a project's undocumented past. |
| **Supported harnesses provide the capabilities required to participate in the methodology.** | Tool execution, access to the project, independent agent work and whatever other capabilities the current methodology genuinely requires. |

### Candidate principles

| Principle | How it would guide future work |
|---|---|
| **Preserve knowledge to support intentional evolution.** | Examine how the record helps both understand existing choices and reconsider them. |
| **Judge solutions on their merits and examine transition costs separately.** | Give existing decisions their evidential value, evaluate alternatives under present knowledge and distinguish worthwhile changes from their scheduling. |
| **Use mechanical structure where it improves the usefulness of knowledge.** | Introduce explicit structure when it permits reliable maintenance, verification, discovery or composition. |
| **Use tools for predictable operations and preserve agent judgement.** | Separate mechanical work from interpretation, exploration and decisions requiring contextual understanding. |
| **Provide actionable guidance.** | Give agents methods for reaching a good result, including what to examine and how to distinguish relevant circumstances. |
| **Preserve the nature and uncertainty of knowledge.** | Distinguish commitments, observations, testimony, inference, preference and unresolved questions. |
| **Verify important claims before relying on them.** | Identify the source capable of establishing a claim and perform an examination appropriate to the consequences of error. |
| **Make incomplete verification distinguishable from success.** | Examine omitted inputs, failed operations and partial coverage when designing verification and review. |
| **Make relevant knowledge available at the time it is useful.** | Consider selection, timing and organization before shortening or discarding information. |
| **Economize without sacrificing understanding.** | Eliminate unnecessary work and repeated delivery first. Compress the remaining expression carefully. |
| **Avoid independently maintained restatements.** | Examine drift risks, different audiences, useful navigation and opportunities for mechanical sharing. |
| **Design for the operating conditions we accept.** | Allow work to rely on those conditions, evaluate additional support on its merits and avoid disproportionate safeguards for excluded circumstances. |
| **Keep execution permissions separate from decision authority.** | Delegate isolation and tool permissions to the operating environment while preserving appropriate control over consequential choices. |
| **Evaluate changes to the methodology through evidence appropriate to the claim.** | Distinguish mechanical observations, responses to instructions and assessments of performance on substantial work. |

The owner accepted the agent’s L28689 memory refinement at L28698. Preserve unreliable memory as motivation.
Test knowledge recovery as an adoption boundary before making it a standing assumption. Keep technical principles when useful.

### Prior goals

These are starting points for investigation. The codes lead to candidates above.
Move any still useful implementation detail to the responsible design.

| Prior identity | Examine under |
| --- | --- |
| `goal@adoption-is-easy` | E3, setup and recovery |
| `goal@agents-get-a-complete-workflow` | D1, completeness |
| `goal@agents-work-without-drift` | A1–3, C1 |
| `goal@branch-work-shaped-for-review` | D3, history design |
| `goal@design-is-recorded-with-its-arguments` | C1–2, preservation |
| `goal@design-with-agents-as-counterparts` | B3 |
| `goal@documentation-has-a-structure-and-a-model` | C3, model design |
| `goal@documentation-stays-consistent` | C2 |
| `goal@documents-render-as-a-linked-site` | C4–5 |
| `goal@each-statement-once-for-each-reader` | Drift and reader value |
| `goal@every-target-project-can-adopt-it` | E1–4, portability |
| `goal@generic-tools-and-procedures-are-shipped` | F1–3, consumer boundaries |
| `goal@only-needed-instructions` | Delivery and economy |
| `goal@only-what-a-developer-needs-is-written` | C1, balanced retention |
| `goal@projects-add-their-own-checks` | E4 |
| `goal@projects-are-split-into-modular-units` | D2, engineering guidance |
| `goal@records-reach-their-reader` | C3–4 |
| `goal@serves-one-kind-of-project` | E1, operating conditions |
| `goal@supported-agent-harnesses` | E2 |
| `goal@tasks-a-tool-does-better-are-the-tool-s` | A3, mechanical assistance |
| `goal@the-owner-decides` | B1–2 |
| `goal@the-owner-s-word-is-verified` | B1, attribution and verification |
| `goal@the-workflow-improves-through-real-use` | D4 |
| `goal@the-workflow-leads-to-better-code` | D2 |

### Prior principles

An investigation map for the old slugs at the baseline. Verify every disposition
against actual uses. Preserve these baseline mappings as historical text when retiring the corresponding identities. Retirement concerns the independent rule only.

| Prior identity | Starting treatment | Reason or knowledge to preserve |
| --- | --- | --- |
| `principle@nothing-of-a-project-is-compiled-in` | Guide | Derive project facts from the project's declarations. Keep the specific inputs and extension contracts in model design. |
| `principle@no-history-beyond-the-branch` | Split | Bound routine checks by available inputs and recurring cost. Keep the precise history range with checker and gate design. Allow deliberately historical investigations. |
| `principle@finding-names-the-repair` | Guide | Compare possible causes. Explain which cause applies whenever it changes the reader's remedy. |
| `principle@safe-fix-definition` | Design | Keep the exact automatic fix boundary and byte comparison with the checker. The broader principle is preserving project work. |
| `principle@generated-files-are-pure` | Guide | Make generated content reproducible from declared inputs so checking and regeneration agree. Keep the walked-tree contract with generators. |
| `principle@the-record-lives-in-the-repository` | Split | Make enduring knowledge recoverable with the version it describes. Keep repository storage as the current implementation. External discussions must leave their decisions accessible. |
| `principle@plain-text-is-no-repair` | Split | Preserve information and checkability when repairing a real relationship. Allow removal when the relationship serves no purpose. Keep spelling rules with citation design. |
| `principle@installed-text-works-with-what-an-installing-project-holds` | Guide | Try the instruction from the adopting role's view, including without additions. Identify knowledge available only in the author's project. |
| `principle@reviews-judge-by-the-writer-s-criteria` | Guide | Ground a required repair in a criterion applicable to the work. Label improvements and challenges to that criterion separately. |
| `principle@ask-by-reliance` | Split | Identify what breaks if an adopter lacks a property. Keep concrete adopter requirements, timing and checks with setup or the relying tool. |
| `principle@ask-checked-where-cheaper` | Fold | Use mechanical verification where it reliably establishes the condition. Consider setup, continuous checks and checks at use. Keep the trade-offs in design. |
| `principle@no-system-a-target-project-uses-is-excluded` | Design | Remove the inference that silence commits us to every platform. Retain the verified release matrix, merge policy and route for adding platforms. Confirm portability intent. |
| `principle@no-future-breaking-cost-argument` | Fold | Count actual losses and migration separately. Keep the present 0.x compatibility policy in release design. |
| `principle@workflow-designed-within-expectations` | Fold | Evaluate under accepted conditions. Retire the blanket rejection of useful extensions. Preserve what depends on each condition. |
| `principle@sessions-end-between-pieces-of-work` | Retire | Interruption is possible. Keep the consequence of losing unrecorded decisions in recovery and planning design. Never rely on owner recovery without establishing it. |
| `principle@owner-brings-a-design-question` | Fold | Under design collaboration distinguish a request, a suggestion and a settled direction. The owner need not phrase a task as a question. |
| `principle@owner-closes-forks` | Retire | Delegated technical ties may be resolved and reported. Reserve commitments and genuinely reserved choices for the owner. |
| `principle@closed-thread-not-frozen` | Fold | Reconsider on better reasoning, changed facts or corrected intent. Preserve owner control of actual commitments. |
| `principle@owner-decides-with-reasons` | Retire | Do not demand a defending argument for an owner's preference. Distinguish an instruction from a disputed factual premise. |
| `principle@owner-reads-the-summary-tables` | Design | Record the risk of ambiguous batch approval where confirmations are designed. Limit approval to the scope actually presented. |
| `principle@owner-corrects-misreadings` | Retire | An opportunity to correct errors is useful. Silence establishes no confirmation. Preserve independent verification. |
| `principle@owner-ends-discussions` | Retire | Record unresolved choices as pending. Do not infer settlement from the conversation ending. |
| `principle@owner-states-intent-as-goals` | Retire | Allow goals to emerge in design, including adoption with an incomplete record. Owner authority over meaning remains. |
| `principle@owner-holds-the-authority` | Assume | The project can identify who has authority over a reserved question. Do not infer that every participant has every power. |
| `principle@discussion-in-one-session` | Design | Preserve the risk of losing context and attribution. Decide what notes, original messages or other evidence enable continuation. |
| `principle@owner-tries-to-converge` | Retire | No global expectation needed. Repeated discussion without progress is a situation for the methodology to handle. |
| `principle@owner-accepts-a-methodology` | Fold | Design guidance for capable agents and preserve judgement. Avoid prescribing how an owner must converse. |
| `principle@design-intent-discoverable` | Split | Keep limits on recovering undocumented history in adoption scope. Treat gaps as unknown during design. |
| `principle@owner-present-at-setup` | Design | State which choices can be prepared unattended and which must wait for an authorized person. |
| `principle@branch-spans-one-session` | Design | Keep the relationship between transcript availability and review coverage. Check actual availability. Historical branch durations do not bound support. |
| `principle@exit-code-ladder` | Design | Keep exact codes and command-specific exceptions in CLI contracts. Apply the general principle distinguishing incomplete examination from success. |
| `principle@a-refusal-by-arguments-writes-nothing` | Split | Validate before changing project state. Specify allowable diagnostics and the exact boundary of argument refusal in CLI design. |
| `principle@one-question-one-command` | Fold | Keep a single authoritative computation for an answer. Multiple surfaces such as CLI and MCP can expose it. |
| `principle@judgement-at-uncertainty` | Fold | Preserve work, expose established facts and uncertainty, obtain judgement and recheck mutable facts before acting. |
| `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | Guide | Establish ownership and recoverability before replacement or deletion. Keep ownership tests, exceptions and examples with the affected tools. |
| `principle@printed-paths-with-slashes` | Design | Keep the slash convention and the distinction between printed and native paths as an interface contract. |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | Design | Keep the Git library boundary and why caller-specific policy stays outside it in architecture design. |
| `principle@failed-git-or-cargo-is-an-error` | Fold | A failed observation cannot establish an empty result. Retain concrete error propagation where the integration is defined. |
| `principle@integrated-test-through-public-api` | Guide | Exercise what a consumer can observe. Locate internal tests at the responsible layer. Avoid expanding the public API solely for tests. |
| `principle@code-designed-for-its-operating-conditions` | Split | Keep local conditions at the component. Preserve methods such as preparing and validating all destinations before writing. Retire automatic rejection of repairs beneficial beyond the supported case. |

## Losing alternatives

- This changes the search assignments used to prepare a slice. Keep the
  independent review checkpoints. The time series in
  `issue@methodology@the-review-cost-counts-are-not-compared-yet` measures
  review rounds, repair commits and owner corrections. None measures repeated
  search assignments. No decision here turns on a reduction in review cost.
- Fresh dispatch for every slice would repeatedly assign a large shared set.
  The measured overlap warrants testing local checks with independent verification
  at integration. Reopen this experiment if readers miss applicable constraints.

- Universal specifications would freeze proposed means. The old satisfaction
  clauses pushed goal reviews toward prescribing solutions. Test owner meaning
  instead and retain specification writing as a separate possible activity.
- A generic list at every consumer permits silent divergence. Centralize typed
  readings while retaining general-purpose registers for project extensions.
- An exhaustive one-shot rewrite loses subject context. An unrestricted cleanup
  also changes material this inquiry gives no reason to reopen. Use bounded
  substantive reviews plus a shared consequence pass.
- Recording only at the end risks losing the reasoning. Immediately recording
  every intention risks publishing fiction. Distinguish settled knowledge,
  discrepancies and pending implementation.

## Readings

No external specification governs this change. Treat recollections of model
behaviour as testimony. Use synthetic cases to examine mechanisms and observable
actions under instructions. Judge the quality of substantial work from real use.
The informal comparison does not establish a general model ranking.

## Premortem

| Failure and cause | Thread and response |
| --- | --- |
| A reader mistakes the owner's explanation for a new requirement. | Goal discovery. Compare alternatives satisfying the stated purpose in slice 6 and examine the full text in 11. |
| An invalid component name suppresses a constraint before the checker runs. | Typed foundations. Test uncertain selection in 3 on malformed source. |
| Optional material secretly carries a duty. | Delivery options. Run 5 and 10 without consulting references and inspect what remains. |
| A deleted goal lives on through a renamed citation or an audit prompt. | Local migration. In 14 trace the inference back to its source and test whether the same instructions would recreate it. |
| A plan claim crosses the merge boundary before its implementation. | Truth at merge. Reconcile against the actual tree in 4 and 15. |

## Acceptance criteria

### Detect missed dependencies `##fit-coverage`

At slices 4 and 15 have an independent reader compare actual changed subjects
against the fit checks, including new work and previously unrelated neighbours.
A missed applicable constraint invalidates the affected judgement. Refresh that
selection, revisit dependent decisions and reconsider reuse for similar work.

### Recovery under damage `##visible-uncertainty`

At I integration change one applicability target to an unknown name. Fail if selection
silently excludes the entry, diagnostic location is unavailable or checking accepts it.

### Discretion in practice `##genuine-choice`

At the methodology checkpoint walk a delegated technical tie through design, recording
and review. Fail if an agent must invent a decisive reason, seek fresh permission solely
because of earlier approval or can conceal the decision from the owner.

### Cross-project meaning `##citation-purpose`

In 14 examine an owner-selected implementation and a design determining who decides.
Fail if the method requires the same authority citation in both, or if an adopter
must have this project's goals to follow the method.

### Recoverable change `##historical-integrity`

In 15 compare a retired identity in historical deliberation, a live design dependency
and an open issue. Fail on changed testimony, an unsupported successor or lost re-entry
conditions, even if every link resolves.

## Implementation sequence

| Stage | Slice | Hand-off |
| --- | --- | --- |
| I | 1 [Typed readings](typed-foundations/README.md) | Valid values and observable errors |
| I | 2 [Registration and checks](register-validation/README.md) | New root and validation contract |
| I | 3 [Exploration](exploration-selection/README.md) | Selection and assignment |
| I | 4 [Structural migration](structural-migration/README.md) | Review and merge minimally adapted project |
| II | 5 [Delivery](guidance-delivery/README.md) | Exercise retrieval before adding material |
| II | 6 [Foundations](foundations-activity/README.md) | Establish classification and authority |
| II | 7 [Engineering](design-engineering/README.md) | Discover and test consequential choices |
| II | 8 [Recording](knowledge-recording/README.md) | Preserve useful knowledge |
| II | 9 [Planning and execution](planning-execution/README.md) | Track unsettled and established knowledge |
| II | 10 [Review and audit](review-audit/README.md) | Check the resulting methods independently |
| III | 11 [Project foundations](project-record/README.md) | Owner examination and public introduction |
| III | 12 [Methodology record](methodology-record/README.md) | Reconsider every methodology subject |
| III | 13 [Technical consequences](design-consequences/README.md) | Follow actual effects beyond methodology |
| III | 14 [Relationships](knowledge-relationships/README.md) | Reconcile readers, evidence and open work |
| III | 15 [Final reconciliation](final-reconciliation/README.md) | Whole-branch review and integration |

## Order rationale

Reading precedes validation and selection. Exercise both before fixing the retained
commit series. Couple the minimal migration with the checker where required by tip
checking. Preserve reviewable commits. The second branch first proves delivery,
then establishes what is being designed, how it is developed, what to keep, when to
keep it and how to review it. Apply that method before judging our own foundations.
The revised purposes let us examine the instructions that realize them and then
other consequences. Follow callers throughout. A final cross-subject pass catches
conflicting local interpretations. Repeat affected checks whenever application
causes a revision.

## Defaults awaiting the owner

No unresolved product default. The agent chose the local fit check in response
to the owner's concern about repeated searches. It is an execution experiment for this milestone. The owner ruled on merge timing. The fit check is the agent’s proposal. Bring proposed commitments and material conflicts back during
the work. The inventory is a starting point for that examination.

## Harvest

| Deliberation subjects | Destination and timing |
| --- | --- |
| Shared assumptions, common selection, typed foundations and boundary | Model, check, create, query and orchestration decisions with I. |
| Recovery of reasoning, classification, goals, transfer, authority and expectations | Foundations and design guidance in II. Apply to the root homes in III. |
| Usable methods, implementation, engineering quality and delivery | Methodology and CLI design with 5–7 and 10, references available independently. |
| Honest reasons, lasting value, balanced search, retention, coherent design and recording timing | Recording, planning and review in II. Verify against actual subjects in III. |
| Dual knowledge, intended users, products, inventory and technical context | README, goals, principles, assumptions and affected technical decisions with 11–13. |
| Search scope and cold reading | At 4 and 15 preserve cost, coverage and misses in the supplement of `issue@orchestration@a-record-search-misses-what-is-added-after-it` for later policy work. |
| Explicit presentation | Carry the examples and economy distinctions into the preservation reference in 8. |
| Local migration and integration | Repair live uses as they change. Reconcile history and outstanding issues in 14–15. Preserve experience of this refactor for later evaluation. |

## Later consequences

Keep these leads outside this implementation. Carry further discoveries to the owning issues.

- See `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
  Typed semantic relations could distinguish reliance on surveyed facts from
  conditions maintained by another decision. Require a concrete retrieval use.
  Revisit the grounding and rejected registers separately.
- See `issue@knowledge-architect@the-documents-do-not-render-as-a-site`.
  A read-only explorer could offer slug and keyword search, source navigation,
  citation previews and interactive graphs. Investigate static WebAssembly publication
  with a bundled model and distinct user documentation.
- Consider a separate detailed specification activity, the role and handling of review
  evidence as well as its preservation in history, implementation delegation costs and testing infrastructure
  material when those activities are reopened. See
  `issue@methodology@when-to-write-a-detailed-specification`,
  `issue@methodology@preserving-work-evidence-in-history`,
  `issue@methodology@cost-of-implementation-delegation` and
  `issue@methodology@testing-infrastructure-guidance`.
- See `issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session`.
  Consider storing targeted mutations with expected failing tests for an occasional
  unattended run. Keep this independent of the methodology.

- See `issue@orchestration@additional-investigation-questions` for attaching
  project questions to a search. Consider future uses beyond development under
  `issue@methodology@methods-beyond-software`.
