# Foundations of project knowledge

## Status and audience

Stage I landed. Its four harvested slices establish typed foundations,
registration, checking, exploration and the initial root migration.
The remaining work and `plan@plans@agent-operations` share one
implementation branch. The structural opening and 0a are complete. The new homes are in place.
Phases 0b through 7 have working implementations. The handbook is
in use here and Work has retired. The project now uses strict records.
Reconcile public documentation, review the integration and retire the
plans together in phase 8.
Follow the shared sequence
below. Treat the older deliberation and inventories as evidence of how the
design evolved. Later decisions here supersede the sequence and procedures
in the original Stage II and III proposals.

Read the root goals, principles and assumptions alongside the project
record slice. They carry the agreed wording and examples. The earlier
A–F inventory below helps account for displaced knowledge. Do not recover
commitments by treating an earlier label as authoritative.

## How the work is done

Merge the plans separately from implementation. Use one long-lived
branch for both milestones. Follow project merge requirements.
No release or publication of packages is part of this undertaking.

The Claude trial landed separately in PR #168.

- Commit 5d7cc192e preserves a completed worker reply across late system
  notices under Remote Control. Recheck the regression test when changing
  the decoder used by ground, review and audit.
- Commit 31bf83390 removes an implementation detail from CLI help.
- Commit 99c5adced records fourteen issues, including a stalled review.
  Commit 4f3025769 clarifies which observations still apply after changes
  to worker diagnostics and shell access. The original trial review
  was incomplete. Reassess the reports against the new tools.

### Reuse investigation where its premises still hold

Use the original search inventory and the slices' audit subjects to locate
what needs examination. Read the actual affected arguments and neighbours.
Reopen the search when the subject changes, evidence has aged, or a gap
could alter the decision. Let independent readers challenge the selection.
An audit subject is a lead into the record. It creates no obligation to
dispatch a search for each slice. Keep unresolved issues and costly findings
accessible across checkpoints.


Rehearsing on the tree of “[plans] Complete the execution record and parked leads”,
fifteen worklists produced 51 assignments and 1,258 requests for judgement over
374 distinct entries. Use each slice as the seed source, both READMEs as work,
the files in its checked path references as planned paths and the default word
bound. Count report rows by identity. This refresh supersedes the earlier draft
figures at L29976 in the [execution clarification](material/transcripts/2.txt). Thirty-four entries appeared in every slice. Twenty-six entries were outside both the earlier
700-entry inventory and the 499 entries assigned in the focused search. These
figures describe the rehearsal, without implementation edits or later revisions.
They measure overlap, not the cost or adequacy of the judgements. Refresh from the live tree before relying on coverage.

### Shared sequence

These phases describe dependencies. See the implementation sequence
for slice links. Each checkpoint should establish a useful claim.

| Phase | Result to examine | Focus of independent scrutiny |
| --- | --- | --- |
| Opening | Structural transition | New reader and surviving plans can cross the first retained commit |
| 0a | Lighter methods in the project | A new contributor can find the responsibilities and choose appropriate techniques |
| 0b | Revised goals, principles, assumptions and introductions | Owner intent, lost commitments and unintended constraints |
| 1 | Consequential conflicts repaired, remaining uses identified | Which arguments lose their basis and what readers would infer |
| 2 | Concurrent, resumable agent operations | Execution safety, cost, recovery and backend capabilities |
| 3 | Typed transcripts and passive journal | Attribution, omissions and loss of source material |
| 4 | Discoverable methods and human inspection | Entry experience, clarity and actual delivered material |
| 5 | Redesigned methods including planning and review | Useful judgement, owner participation and preservation |
| 6 | Integrated methods and operations, obsolete Work interfaces removed | Real use, cost and failure handling |
| 7 | Record reconsidered by component and subject | Missing knowledge, pruning, surviving reasons and citations |
| 8 | Public introduction and integrated result | Cross-component effects, adoption, history, tests and gates |

Use the new foundations early so that design and reviewers can rely on the same
commitments. Revisit them with the revised methods in phase 7. Waiting until then
to establish them would leave the old readings governing their own replacement.
A separate implementation merge between the milestones would require substantial
temporary guidance and compatibility work.

In phase 7 reconsider every methodology subject, including those with no
citation to a replaced entry. Elsewhere address affected subjects and useful
local repairs. Check the new methods against the owner's original purposes
independently of the criteria those methods teach.

Iterate especially across phases 4–6. Use independent readers appropriate to
each checkpoint and occasional transcript reviews. Preserve the cold reading
of plans. Distinguish expected migration failures from new regressions by saving
the initial diagnostics and comparing changes at checkpoints. Identify the
remaining repair and where it belongs. Aim for passing final gates and history
checks. Revisit disproportionate history repair with the owner if encountered.
An intermediate inconsistency grants no exception to final integration by itself.

### First action on the implementation branch

Save the baseline check results, references and current plan locations.
Use the lighter approach to conduct this work from the outset. Begin
with the register transition. Develop it in small reviewable changes and
prepare the first retained structural commit described there. Then apply
phase 0a to the actual guidance seen by the next session. This ordering
lets the final checker read earlier commits. It gives the previous
methodology no veto over the transition.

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

Use the [exchange](material/transcripts/1.txt), [deliberation](deliberation.md) and
[design inventory](material/search/discussion-1.txt) and
[focused search](material/search/discussion-2.txt). The [execution clarification](material/transcripts/2.txt) omits worker events.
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

The technical assumptions of the old plan have changed. The new
execution and journal replace Work. Committed editions replace dynamic
guidance selection. Handbook references supply additional depth. Questions
about the user's current activity belong with the reader. Register migration
covers rejected alternatives, tripwires, issues and plan items. Revisit
`design@methodology@search-record-kept-per-occasion`,
`design@methodology@partition-by-argument` and
`design@methodology@review-axes` where they would restore old obligations.
Use the technical dependencies in the corresponding slices when examining
the earlier design.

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
handbook                            committed methods, worker roles and references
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

This inventory records the earlier discussion at L28689. Use it to find a
reason or commitment to reconsider. The updated texts and migration
instructions in the project record slice govern the current proposal.
Preserve the following priorities.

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
| **Design for adopters first.** | Identify constraints specific to developing klarch itself and address them separately. |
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

The last column of each table gives a starting point in the migrated tree
for phase 7. A split can lead elsewhere depending on the claim. Use the
earlier reasoning alongside these pointers, especially where a binding
rule became advice or the responsibility moved to a particular tool.

### Prior goals

These are starting points for investigation. The codes lead to candidates above.
Move any still useful implementation detail to the responsible design.

| Prior identity | Examine under | Start at |
| --- | --- | --- |
| `former goal adoption-is-easy` | E3, setup and recovery | `goal@accessible-adoption` |
| `former goal agents-get-a-complete-workflow` | D1, completeness | `goal@usable-development-methods` |
| `former goal agents-work-without-drift` | A1–3, C1 | `goal@coherence-across-contributions` |
| `former goal branch-work-shaped-for-review` | D3, history design | `goal@branch-work-shaped-for-review` |
| `former goal design-is-recorded-with-its-arguments` | C1–2, preservation | `goal@preserve-project-knowledge` |
| `former goal design-with-agents-as-counterparts` | B3 | `goal@design-with-agents-as-counterparts` |
| `former goal documentation-has-a-structure-and-a-model` | C3, model design | `design@model@what-the-model-represents` |
| `former goal documentation-stays-consistent` | C2 | `goal@documentation-stays-consistent` |
| `former goal documents-render-as-a-linked-site` | C4–5 | `goal@publish-documentation` |
| `former goal each-statement-once-for-each-reader` | Drift and reader value | `principle@one-home-for-a-claim` |
| `former goal every-target-project-can-adopt-it` | E1–4, portability | `goal@accessible-adoption` |
| `former goal generic-tools-and-procedures-are-shipped` | F1–3, consumer boundaries | `design@knowledge-architect@shared-product-scope` |
| `former goal only-needed-instructions` | Delivery and economy | `principle@economy-of-delivery` |
| `former goal only-what-a-developer-needs-is-written` | C1, balanced retention | `principle@preserve-knowledge-for-future-decisions` |
| `former goal projects-add-their-own-checks` | E4 | `goal@project-specific-capabilities` |
| `former goal projects-are-split-into-modular-units` | D2, engineering guidance | `design@methodology@component-cut-grounds` |
| `former goal records-reach-their-reader` | C3–4 | `goal@discover-and-use-project-knowledge` |
| `former goal serves-one-kind-of-project` | E1, operating conditions | `design@knowledge-architect@development-scope` |
| `former goal supported-agent-harnesses` | E2 | `goal@supported-agent-harnesses` |
| `former goal tasks-a-tool-does-better-are-the-tool-s` | A3, mechanical assistance | `principle@tools-and-judgement` |
| `former goal the-owner-decides` | B1–2 | `goal@owner-direction-and-authority` |
| `former goal the-owner-s-word-is-verified` | B1, attribution and verification | `principle@verify-claims-before-reliance` |
| `former goal the-workflow-improves-through-real-use` | D4 | `goal@the-workflow-improves-through-real-use` |
| `former goal the-workflow-leads-to-better-code` | D2 | `goal@the-workflow-leads-to-better-code` |

### Prior principles

An investigation map for the old slugs at the baseline. Verify every disposition
against actual uses. Preserve these baseline mappings as historical text when retiring the corresponding identities. Retirement concerns the independent rule only.

| Prior identity | Starting treatment | Reason or knowledge to preserve | Start at |
| --- | --- | --- | --- |
| `former principle nothing-of-a-project-is-compiled-in` | Guide | Derive project facts from the project's declarations. Keep the specific inputs and extension contracts in model design. | `design@model@nothing-of-a-project-is-compiled-in` |
| `former principle no-history-beyond-the-branch` | Split | Bound routine checks by available inputs and recurring cost. Keep the precise history range with checker and gate design. Allow deliberately historical investigations. | `design@knowledge-architect@no-history-beyond-the-branch` |
| `former principle finding-names-the-repair` | Guide | Compare possible causes. Explain which cause applies whenever it changes the reader's remedy. | `design@check@finding-names-the-repair` |
| `former principle safe-fix-definition` | Design | Keep the exact automatic fix boundary and byte comparison with the checker. The broader principle is preserving project work. | `design@check@safe-fix-definition` |
| `former principle generated-files-are-pure` | Guide | Make generated content reproducible from declared inputs so checking and regeneration agree. Keep the walked-tree contract with generators. | `design@check@generated-files-are-pure` |
| `former principle the-record-lives-in-the-repository` | Split | Make enduring knowledge recoverable with the version it describes. Keep repository storage as the current implementation. External discussions must leave their decisions accessible. | `design@knowledge-architect@the-record-lives-in-the-repository` |
| `former principle plain-text-is-no-repair` | Split | Preserve information and checkability when repairing a real relationship. Allow removal when the relationship serves no purpose. Keep spelling rules with citation design. | `design@knowledge-architect@plain-text-is-no-repair` |
| `former principle installed-text-works-with-what-an-installing-project-holds` | Guide | Try the instruction from the adopting role's view, including without additions. Identify knowledge available only in the author's project. | `principle@start-from-adopter-needs` |
| `former principle reviews-judge-by-the-writer-s-criteria` | Guide | Ground a required repair in a criterion applicable to the work. Label improvements and challenges to that criterion separately. | `principle@distinguish-review-findings` |
| `former principle ask-by-reliance` | Split | Identify what breaks if an adopter lacks a property. Keep concrete adopter requirements, timing and checks with setup or the relying tool. | `design@knowledge-architect@ask-by-reliance` |
| `former principle ask-checked-where-cheaper` | Fold | Use mechanical verification where it reliably establishes the condition. Consider setup, continuous checks and checks at use. Keep the trade-offs in design. | `design@knowledge-architect@ask-checked-where-cheaper` |
| `former principle no-system-a-target-project-uses-is-excluded` | Design | Remove the inference that silence commits us to every platform. Retain the verified release matrix, merge policy and route for adding platforms. Confirm portability intent. | `design@knowledge-architect@platforms-served` |
| `former principle no-future-breaking-cost-argument` | Fold | Count actual losses and migration separately. Keep the present 0.x compatibility policy in release design. | `design@knowledge-architect@capability-cost-before-migration` |
| `former principle workflow-designed-within-expectations` | Fold | Evaluate under accepted conditions. Retire the blanket rejection of useful extensions. Preserve what depends on each condition. | `principle@judge-failures-in-context` |
| `former principle sessions-end-between-pieces-of-work` | Retire | Interruption is possible. Keep the consequence of losing unrecorded decisions in recovery and planning design. Never rely on owner recovery without establishing it. | Retired expectation |
| `former principle owner-brings-a-design-question` | Fold | Under design collaboration distinguish a request, a suggestion and a settled direction. The owner need not phrase a task as a question. | `goal@design-with-agents-as-counterparts` |
| `former principle owner-closes-forks` | Retire | Delegated technical ties may be resolved and reported. Reserve commitments and genuinely reserved choices for the owner. | Retired expectation |
| `former principle closed-thread-not-frozen` | Fold | Reconsider on better reasoning, changed facts or corrected intent. Preserve owner control of actual commitments. | `principle@judge-design-and-timing-separately` |
| `former principle owner-decides-with-reasons` | Retire | Do not demand a defending argument for an owner's preference. Distinguish an instruction from a disputed factual premise. | Retired expectation |
| `former principle owner-reads-the-summary-tables` | Design | Record the risk of ambiguous batch approval where confirmations are designed. Limit approval to the scope actually presented. | Retired expectation |
| `former principle owner-corrects-misreadings` | Retire | An opportunity to correct errors is useful. Silence establishes no confirmation. Preserve independent verification. | Retired expectation |
| `former principle owner-ends-discussions` | Retire | Record unresolved choices as pending. Do not infer settlement from the conversation ending. | Retired expectation |
| `former principle owner-states-intent-as-goals` | Retire | Allow goals to emerge in design, including adoption with an incomplete record. Owner authority over meaning remains. | Retired expectation |
| `former principle owner-holds-the-authority` | Assume | The project can identify who has authority over a reserved question. Do not infer that every participant has every power. | `assumption@identifiable-authority` |
| `former principle discussion-in-one-session` | Design | Preserve the risk of losing context and attribution. Decide what notes, original messages or other evidence enable continuation. | Retired expectation |
| `former principle owner-tries-to-converge` | Retire | No global expectation needed. Repeated discussion without progress is a situation for the methodology to handle. | Retired expectation |
| `former principle owner-accepts-a-methodology` | Fold | Design guidance for capable agents and preserve judgement. Avoid prescribing how an owner must converse. | `assumption@independent-engineering-judgement` |
| `former principle design-intent-discoverable` | Split | Keep limits on recovering undocumented history in adoption scope. Treat gaps as unknown during design. | `assumption@no-prior-context` |
| `former principle owner-present-at-setup` | Design | State which choices can be prepared unattended and which must wait for an authorized person. | Retired expectation |
| `former principle branch-spans-one-session` | Design | Keep the relationship between transcript availability and review coverage. Check actual availability. Historical branch durations do not bound support. | Retired expectation |
| `former principle exit-code-ladder` | Design | Keep exact codes and command-specific exceptions in CLI contracts. Apply the general principle distinguishing incomplete examination from success. | `design@cli@exit-code-ladder` |
| `former principle a-refusal-by-arguments-writes-nothing` | Split | Validate before changing project state. Specify allowable diagnostics and the exact boundary of argument refusal in CLI design. | `design@cli@a-refusal-by-arguments-writes-nothing` |
| `former principle one-question-one-command` | Fold | Keep a single authoritative computation for an answer. Multiple surfaces such as CLI and MCP can expose it. | `principle@one-computation-per-answer` |
| `former principle judgement-at-uncertainty` | Fold | Preserve work, expose established facts and uncertainty, obtain judgement and recheck mutable facts before acting. | `principle@protect-project-work` |
| `former principle a-tool-s-writes-lose-nothing-the-project-wrote` | Guide | Establish ownership and recoverability before replacement or deletion. Keep ownership tests, exceptions and examples with the affected tools. | `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` |
| `former principle printed-paths-with-slashes` | Design | Keep the slash convention and the distinction between printed and native paths as an interface contract. | `design@knowledge-architect@printed-paths-with-slashes` |
| `former principle an-operation-in-git-s-terms-is-the-library-s` | Design | Keep the Git library boundary and why caller-specific policy stays outside it in architecture design. | `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s` |
| `former principle failed-git-or-cargo-is-an-error` | Fold | A failed observation cannot establish an empty result. Retain concrete error propagation where the integration is defined. | `design@check@failed-git-or-cargo-is-an-error` |
| `former principle integrated-test-through-public-api` | Guide | Exercise what a consumer can observe. Locate internal tests at the responsible layer. Avoid expanding the public API solely for tests. | `principle@test-observable-behaviour` |
| `former principle code-designed-for-its-operating-conditions` | Split | Keep local conditions at the component. Preserve methods such as preparing and validating all destinations before writing. Retire automatic rejection of repairs beneficial beyond the supported case. | `principle@judge-failures-in-context` |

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

| Risk | Where to test it |
| --- | --- |
| New wording authorizes a different decision. | Read the entire proposed home with a concrete disagreement in phase 0b. |
| A method hides an essential step in optional reading. | Follow an actual change using primary methods alone in phase 5. |
| Old instructions reappear in worker prompts. | Inspect captured assignments and actual execution in phase 6. |
| A deleted commitment survives through citations or examples. | Trace the inference at each caller in phases 1 and 7. |
| Superseded evidence is silently rewritten. | Compare the original accounts and their later interpretation in phase 8. |

## Acceptance criteria

### Detect missed dependencies `##fit-coverage`

At the migration and integration checkpoints have an independent reader compare actual changed subjects
against the fit checks, including new work and previously unrelated neighbours.
A missed applicable constraint invalidates the affected judgement. Refresh that
selection, revisit dependent decisions and reconsider reuse for similar work.

### Recovery under damage `##visible-uncertainty`

As a regression of Stage I change one applicability target to an unknown name. Fail if selection
silently excludes the entry, diagnostic location is unavailable or checking accepts it.

### Discretion in practice `##genuine-choice`

At the methodology checkpoint walk a delegated technical tie through design, recording
and review. Fail if an agent must invent a decisive reason, seek fresh permission solely
because of earlier approval or can conceal the decision from the owner.

### Cross-project meaning `##citation-purpose`

In phase 7 examine an owner-selected implementation and a design determining who decides.
Fail if the method requires the same authority citation in both, or if an adopter
must have this project's goals to follow the method.

### Recoverable change `##historical-integrity`

In phase 8 compare a retired identity in historical deliberation, a live design dependency
and an open issue. Fail on changed testimony, an unsupported successor or lost re-entry
conditions, even if every link resolves.

## Implementation sequence

Stage I is complete. These phases group decisions and independent
examination. They impose neither a fixed commit count nor a separate
merge for each slice. Use the other milestone's named sequence for
its technical slices. Keep progress here until the layout transition
and carry it into the new plans.

| Phase | Delivery | Evidence for moving on |
| --- | --- | --- |
| Opening | [Register transition](register-transition/README.md) | Rehearse goal and plan migration in temporary trees. Establish the first retained structural commit. |
| 0a | [Lighter methods](lighter-methods/README.md) | A new reader can actually work without a Work ledger. |
| 0b | [Project record](project-record/README.md) | Owner purposes, authority and operating conditions survive a whole home examination. |
| 1 | [Early relationship repair](knowledge-relationships/README.md) | Remove contradictions and dangling live references. Keep an inventory of deferred local examinations. |
| 2 | Agent operations through `item@agent-operations@operation-drivers` | Parallel progress, native follow-up, file handoff and recovery work together. |
| 3 | `item@agent-operations@journal-evidence` | A reviewer can find original material and identify missing observations. |
| 4 | `item@agent-operations@handbook-generation` and [discovery](guidance-delivery/README.md) | An adopter can read and adapt the actual edition. |
| 5 | [Foundations](foundations-activity/README.md), [investigation and design](design-engineering/README.md), [planning](planning-execution/README.md), [implementation](implementation-practice/README.md), [recording](knowledge-recording/README.md) and [review](review-audit/README.md) | The methods work together for small and substantial tasks and leave room for judgement. |
| 6 | `item@agent-operations@workflow-integration` | Work can retire. Real investigation and review can proceed under the new model. |
| 7 | [Methodology](methodology-record/README.md), [technical consequences](design-consequences/README.md) and [remaining relationships](knowledge-relationships/README.md) | Reconsider every methodology subject, repair affected technical subjects, finish caller migration and disable compatibility here. |
| 8 | [Final reconciliation](final-reconciliation/README.md) | Public introduction, gates, migration, history and independent branch review agree with what ships. |

## Order rationale

Try lighter methods immediately. Arrange retained history for the final
checker. Early commitments let reviewers judge work under the intended
goals. Revisit their application once the redesigned methods exist.
Exercise the mechanics before relying on them for review. Iterate across
phases 4 to 6 as actual delivery exposes differences between what a method
says and what its tools allow.

For each checkpoint examine the consequential change with independent
readers suited to the risk. Compare transcript and result at decisions
likely to be forgotten, particularly foundation changes, integration of
the methods and final transfer. Reassess affected work after a repair.
Inspect code, delivery, record and evidence together at the end. Use
targeted scrutiny of an isolated defect instead of repeating every axis.

## Defaults awaiting the owner

No unresolved purpose blocks planning. Surface a change to an owner
commitment, an incompatible operational constraint or a need to relax
history checks with the specific evidence and consequence.

## Harvest

Preserve the project purposes, applicable assumptions, principles and
their grounds as soon as they govern work. Carry the fuller rationale
and examples into the handbook and component design where they help a
future reader. Preserve experimental limits and costs in the evidence
for the associated choice. Reconcile open issues against the result.
Record what helped or hindered this combined refactor for later planning
work. Before removing either plan verify the other no longer depends on
it and preserve the consequences of the four completed Stage I slices.

## Later consequences

Keep these leads outside this implementation. Carry further discoveries to the owning issues.

- See `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
  Typed semantic relations could distinguish reliance on surveyed facts from
  conditions maintained by another decision. Require a concrete retrieval use.
  Revisit a dedicated grounding register separately. The rejected register retires here.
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
