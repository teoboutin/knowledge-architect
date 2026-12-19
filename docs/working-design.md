# Working design for project foundations and agent operations

Discussion draft after Stage I, starting at commit 266025191. No implementation
has begun on the combined redesign. Keep this document current during discussion.
Transfer its decisions, grounds, alternatives and outstanding questions into the
two plans before submitting them for review. A reader of either finished plan
should be able to work without this draft or the conversation.

The milestone `milestone@plans@project-foundations` holds the original design, the A–F
inventory and notes through Q141. Its four harvested slices stand. The sequence
below supersedes its proposed execution order for the remaining slices.
Question numbers locate discussion, including qualifications in both the
proposal and reply. They confer no authority on their own.

## Progress and next steps (Q595–597)

Stage I landed. We have worked through the foundations, methods, handbook,
agent execution, journal, review and adoption. A first independent comparison
of the draft with discussion from Q93 through Q597
recovered qualifications and examples. Earlier foundations material remains
in the existing milestone and the proposed registers.

1. Execution, journal, handbook and structural model boundaries are settled.
   Reconcile the implementation sequence and checkpoint coverage.
2. Revise project foundations and write the enabling milestone for agent
   operations and delivery. Give them one implementation sequence. Retain
   enough deliberation to explain alternatives, uncertainties and failure
   cases even when little of it will belong in the permanent record.
3. Check both plans against the discussions and give them to independent
   cold readers. Integrate the plans before beginning the joint refactor.

Leave wider audit redesign, semantic relations and retrieval optimization
for later. Keep technical instructions for authoring and validating handbook
additions in scope. First record and use our own principles. Then draw on
that experience to teach adopters how to design methods of their own
(`issue@methodology@help-projects-design-their-own-methods`).

## Why these changes belong together

The project ships methods for developing software. It also gives each adopter
a way to maintain its own domain knowledge. The methods help contributors
recognize what to preserve. The resulting record helps the next contributor
work effectively without sharing the previous contributor's memory.

A small team can build more than any member can hold in mind. Even an owner
can forget why a particular operating condition matters after switching projects.
A new agent can make an impressive isolated change while missing its effect on
a distant component. Over many contributions, missing knowledge and inadequate
verification can compound. Design for that sequence of contributions.

Structure has different costs in the two products. A typed declaration of
reliance makes an otherwise invisible dependency available to tools. Requiring
an agent to declare that it considered the dependency provides little assurance
that it understood the consequence. Give the reviewer the means to examine
the consequence independently.

## Agreed execution strategy (Q215–225)

Finish design and write both plans first. Review and merge the planning work
separately. Revise foundations and add a milestone for agent operations and
methodology delivery. Give the plans one integration sequence and implement
both on one long-lived branch.

### Transition to lighter methods

Use the distinction between responsibilities and techniques during planning
itself. The owner wants this change early because otherwise the procedures
we are reconsidering also dictate how we can reconsider them. Consult the
relevant methods. Preserve investigation before action, owner participation,
knowledge worth keeping, verification and independent scrutiny. Choose a
way to achieve each that addresses the risks of the work. For example,
compare the whole goal draft against the owner's original reasoning instead
of requiring a boundary report per goal.

In phase 0a, change the project itself, including the entry instructions,
guidance and review briefs contributors actually receive (Q232). A direction
read only by someone opening these plans misses the next agent starting
elsewhere. Identify any hard tool requirements that would still force
the old procedure. Allow direct independent investigation and review during
the transition. Exercise this on the foundations migration before revising
each activity in depth. Keep the existing safety, publication and integration
constraints. The later delivery and execution work makes this usable across
adopting projects and removes obsolete mechanics.

In 0a make the existing orchestrated operations optional, including ground
and review (Q267–269). Preserve their internal contracts when selected.
End the general duty to maintain Work, including manual obligations and
dispositions. Keep independent scrutiny proportionate to the consequences.
One independent reader checking the substance of an issue may cover an
issue-only branch. Keep project requirements and tell readers which checks
they can perform directly.

The owner expects to defer other development during the transition (Q270).
A separate merge is possible. Its benefit depends on who needs the change
on main. The two plans still land first.

#### Trial and integration boundary (Q271–272)

Finish both plans, integrate the Claude trial fixes and findings separately,
then merge the planning work. Try 0a on the joint refactor branch. Have a reader start from the actual entry
instructions, trace a bounded change and a consequential design through
their methods, and identify anything that still forces declarations or
loses a necessary check. Verify the affected tools and project gates.
Use the foundations migration as real work. A separate session can start
from a checkpoint in its own checkout with the matching binary and guidance.
An exploratory probe can establish what a harness delivers or which action
an agent takes. Judge the quality of the method on real work.

Choose real-task smoke tests as opportunities arise. The main agent prepares
a prompt for the owner to send to a fresh session. Identify the task,
checkout and any limits on publication or integration. Keep the behaviour
under investigation out of the prompt when explaining it would supply the
very knowledge the session should discover. No checkpoint requires a trial.

Consider another session where it can answer a question the implementing
session's familiarity obscures. Examples include whether a newcomer can
discover an appropriate capability and whether a reviewer can independently
pursue a finding. Reconsider a separate merge if another line of work
needs the lighter method on main, the change stands on its own and we can
avoid the old procedural cost while preserving verification quality.

The earlier Claude trial on claude-trailing-events separates three concerns.

- Commit fe6b4a591 reports a worker reply discarded after a same-session
  system notice under Remote Control. The shared Claude adapter affects
  ground, review and audit. Recheck the fix and its regression test before
  relying on this path or replacing the decoder.
- Commit c981e5222 removes an implementation detail from CLI help.
- Commit cdb16215f records fourteen issues, including a stalled review.
  Preserve these observations for the affected phases. Recheck their
  applicability as the tools change. The reported review was incomplete.

At main 266025191 a trial Git merge of the first two commits was clean.
Including the third conflicted in the methodology, orchestration and query
issue indexes. This only tests mergeability. Recheck the changes against the
then-current main and complete independent review before integration.

#### What currently forces a procedure (Q266 investigation)

Follow the instructions a contributor actually receives. An operation
can require evidence to run without the project requiring everyone to use
that operation. Keep these sources of authority distinct.

| Where a constraint comes from | Example in this checkout | Consequence for the transition |
| --- | --- | --- |
| Project requirement | The repository guide requires review before merge, a linear branch, checks and a pull request. Publication needs separate owner authority. | Preserve explicit project requirements and distinguish them from the techniques offered to satisfy them. |
| Shared instructions | The introduction tells agents to follow activity guidance. Session guidance requires opening concerns with evidence. The orientation response repeats this. | Change the introduction template, this checkout's block, orientation and affected activity text together. |
| Operation contract | The merge review command requires session evidence and derives a set of assignments. The ground operation stores its investigation in Work. | Decide when to choose each operation. Its requirements still apply whenever it runs. |
| Mechanical integration check | The checker can compare the managed introduction to its template. Commit checks examine references. | Keep these checks working. Changing only the checked-in block can fail verification. |

Two paths illustrate the difference.

- A small correction to an existing decision can involve design, bounded
  work and recording. Today the bounded method asks for an inventory
  beside a commit draft and extensive deliberation in the message.
  Even a change requiring no design faces the merge procedure. Check
  that an independent reader can inspect the correction against its source
  and that the author can run the relevant checks without a Work ledger.
- A change in the meaning of a goal can affect many decisions. Design
  calls for a search on the emerging proposal, planning calls for another
  on the draft and execution requests an audit search. Preserve the reason
  to recheck changed premises. Test whether a reader can use an earlier
  investigation for unchanged questions and explore newly affected callers.
  Independently compare the result with owner intent and inspect the plan
  from the position of someone without the discussion.

Inspection of the CLI found separate paths for check and commits. The
MCP verify tool requires a Work id. A merge preview for a planning change
with no session attachments failed before dispatch with the diagnostic
"required transcript review lacks session evidence". The preview started
no workers. The assignment selector always includes consistency, standing
state and closing transcript review at merge, with further assignments
depending on the changes. Project additions append to the shared guidance.
They cannot suppress contrary instructions already delivered.

For implementation, trace the introduction, guidance assembly and review
selector in methodology, orientation and MCP schemas in cli, the managed
entry comparison in check and the project's additions and guide. Revisit
the method decisions on configured workflow, review axes, search timing,
repair review and transcript coverage wherever the transition changes them.
Inspect actual output for a fresh contributor, including continuations.
These observations concern the current tools. They do not establish that
a future transition passes integration checks.

### Shared sequence

The following phases describe dependencies. Set the detailed slices during
design. Give each checkpoint a claim that can be examined on its own.

| Phase | Result to examine | Focus of independent scrutiny |
| --- | --- | --- |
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

## Foundations to carry forward

The owner accepted the single document and the revised wording of all 26
goals in `path@knowledge-architect@docs/proposed-goals.md` at Q233. Use that
text for migration. The earlier mapping tables help locate displaced knowledge.
Resolve durable slugs and individual caller destinations during migration.

| Group | Consequence of the discussion |
| --- | --- |
| A · Sustained development | Include solo owners and small teams maintaining substantial projects over many sessions. Judge economy over that lifetime, preserving investigation, understanding and verification. |
| B · Collaboration | Give owners the opportunity to participate in consequential design reasoning. Preserve authority, visibility into delegated choices and a capable counterpart as distinct needs. |
| C · Project knowledge | Preserve knowledge that even its contributor could lose. Keep developer navigation and publication for other readers, including users, independent of a particular interface. |
| D · Development methods | Include the owner's ability to inspect the methods that guide agents. Give agents access to independent workers with operational quality comparable to native subagents. Enable our developers to compose agent and mechanical operations programmatically. |
| E · Adoption | Keep primarily Rust, mixed-language projects, combinations of supported harnesses and project customization. Separate the development host from the platforms on which software builds or runs. |
| F · Independent tools | Retain gates, targeted mutation testing and Git history tools. No general public workflow programming framework is implied. |

### First whole-home proposal (Q226–230)

Read `path@knowledge-architect@docs/proposed-goals.md` together. The letters
and numbers are discussion labels. Choose durable identities with the caller
migration. The owner accepted these distinctions before seeing this wording.

- B4 makes participation a purpose independent of authority, reporting and
  the quality of the agent's contribution. A detailed report delivered after
  design can serve B2 and D3 while falling short of B4.
- D1 includes owner access to the actual methods. D5 concerns the agent's
  ability to delegate effectively. D6 concerns our developers' ability to
  build orchestrations from the project's capabilities (Q306). It creates
  no commitment to expose a consumer SDK.
- A3 concerns cost over a project's lifetime. Carry two principles forward.
  For economy of work, look for repeated investigations, unnecessary paid
  launches and predictable steps that tools can perform. For economy of
  knowledge and delivery, apply the three questions in the delivery section.
- Keep the platform and harness choices below in design. A project may
  deliver software on Windows while running its agent orchestration on Linux.
  Support for a main session alone makes no promise of native worker
  continuation from that harness.

The draft leaves the precise scope of decision reporting to method design.
Keep the owner's reservations about adding harnesses and changing supported
scope visible during migration. Use the limited priorities agreed at Q61.
Give long-lived projects priority in a conflict with convenience for smaller
work. Ease of adopting a new requirement in an existing project does not by
itself decide its worth. Preserve the distinction between helping a project
adopt the methods and taking responsibility for reconstructing its past.

### Reading the goals as a whole (Q231, Q233–234)

Keep the goal home in one document. The owner reads the complete set to
judge whether it expresses the project they intend. Use the single-file
shape of `design@check@heading-register-two-shapes` at migration. Preserve
readable grouping and check that every goal is individually discoverable.
Preserve the six level-two groups and level-three goals. Remove the split
home when installing the single document. Keep the approved motivation
where it helps readers interpret a goal. Put actionable reasoning guidance
in principles and independently revisable factual claims in their own homes.

The two independent readers (Codex Astra and Claude Opus) compared the first
draft with the earlier discussion. These are leads into transcript 1 of
the foundations milestone, using file lines. Check the original exchanges
when settling the wording.

| Reason or boundary | Where it changes the reading |
| --- | --- |
| 1138, 1860, 2996–2999, 3377 | Sound individual changes can accumulate into a poor whole. Investigation and writing by agents can put deep records within reach of small teams. Give team and project scale their own goal ahead of the Rust focus. |
| 792, 3005 | Rust is a deliberate priority grounded in firsthand use. Keep the scope distinct from the size of team or software. |
| 1442, 1840–1852 | Local expectations can be invisible to an agent. Recording a guess can give it standing it never earned. |
| 4504–4559, 4619–4621 | Assisted discovery includes constraints a contributor would never query. Adopters can build tools using the model. This does not select an API or promise a public orchestration framework. |
| 2794–2798, 3001, 3374, 4200–4204 | The science example illustrates what owners gain time for. People should still be able to run the full tests. Architecture can reveal better behaviour while the owner can still shape it. |
| 5419–5445, 5481 | Explain owner intent where it changes interpretation. Independently testable claims need their own evidence. |

A goal explains the purpose and the problem that makes it worth pursuing.
An actionable principle often helps people pursue that purpose across
different designs. Give the reader an occasion to apply it, an action and
a way to judge whether it helps. A principle can guide several goals.
Avoid manufacturing a principle or an argument for every goal. For example,
keep lifetime cost in A3 and explain how to choose between reducing work,
selecting material and shortening prose in the economy principles.

### Goal heading migration (Q235)

Use one fixed entry level throughout the built-in goal register. Change
that level from two to three in `path@model@src/foundations.rs`, where
`FoundationKind::level` supplies the register definition. This matches the
other two foundational registers. Preserve goals' own scope, reference
spelling and absence of an applicability list. Keep the one-level invariant
of `design@model@an-entry-is-a-heading-at-the-register-level`. With implicit
acceptance of both levels, the reader could mistake a group heading for a
goal missing its slug, or silently overlook an incomplete goal.

- Check grouped and ungrouped goals in single and split homes. Check a
  missing slug, a misplaced slug, a subheading and the final goal before a
  new group. Exercise the model, diagnostics, selection and individual
  retrieval. Adjust fixtures that rely on level two, examples and migration
  instructions. Do not rewrite quoted history.
- Verify that the approved draft yields six groups and 26 distinct goals
  after adding durable identities. A reader retrieving F2 alone needs to
  know it applies independently of workflow adoption. The section reader
  in `path@model@src/records.rs` starts at the entry heading. Examine how to
  deliver relevant group context without adding it to the previous goal or
  repeating it in each maintained entry.
- Account for `design@check@every-commit-judged-by-the-tip-checker`. If
  using fixed level three, include the structural switch and a mechanical
  heading migration of the existing goals in the first retained commit of
  the branch that changes the reader. Preserve old identities and meanings
  there. Introduce the approved text and retire callers separately. If 0a
  lands first, the structural switch can start the combined branch. If 0a
  stays on it, order the structural commit ahead of 0a during integration.

Longer term, a project might select its entry level in the manifest. Compare
with the existing custom heading registers if a concrete need arises. A
project setting still gives the reader a single level. Defer a general
configuration interface until its value warrants the additional combinations.

### Owner participation (Q101–102)

A questionnaire can collect missing facts. An explanation after implementation
can describe a result. Neither gives the owner the same opportunity to discover
that a goal leads astray, challenge a choice or learn through making it together.
Preserve that opportunity without demanding approval of routine implementation.

For this project, discuss component responsibilities, public API shapes including
those of internal crates, data representations, knowledge locations and how the
test architecture earns confidence. In scientific work also explain algorithms,
practical departures from theory and how to establish that the code implements
the intended algorithm. These examples calibrate depth for different applications.

### Operating assumptions and their boundaries (Q236–245)

The owner accepted the substance of S1–S7 in
`path@knowledge-architect@docs/proposed-assumptions.md`. S4a and S4b separate
availability of authority from cooperation. The labels are for discussion. Map actual
component applicability and durable identities before installation.

- Describe how to recognize the main agent's capabilities. Model names
  and tiers age quickly. The distinction between choosing a suitable agent
  and repairing an inadequate method matters when investigating a lapse.
- A1 and E1a already explain the motivation for S2. Even a harness with
  persistent memory can receive a new contributor. Keep the standing
  expectation independent of observed memory behaviour.
- S3 leaves isolation to adopters. We remain responsible for supervising
  processes we start and preventing accidental interference between workers.
- Distinguish the owner's authority in B1 from the availability of an
  authority who can settle a question. An owner may be unavailable while
  others remain free to work. A request to stop or redirect work is itself
  an exercise of authority.
- Examine Git and linear history separately. The former supplies capabilities
  used across the workflow. The latter is the ordinary case. In particular,
  `design@history@a-rewrite-refuses-a-merge-read-from-the-stored-parents`
  needs its own justification for a refusal. A read can support more inputs.
- Adoption boundary for E3. Adopters determine how to recover
  missing knowledge and judge the result. Our methods can still help them
  investigate. Avoid assuming that the work has already been done. Keep this
  division of responsibility with adoption design unless other decisions
  independently depend on an expectation about adopters.
- Keep the workspace building and gates running on Linux, Windows and macOS.
  Design agent orchestration for Linux. Reconcile the existing universal
  platform principle early. No restriction follows on adopter delivery targets.
- Distinguish a main harness, a fully integrated journal source and a worker
  backend. Require reliable session association for full journal integration
  and native continuation for full worker support. Maintain the supported
  combinations in design. Avoid binding a goal to today's provider list.

### Recover the intent of the earlier expectations (Q239, Q242)

The owner recalls early agents adding instructions for every way an owner
might frustrate a procedure. This motivates an explicit boundary on what the
method is expected to achieve. A cooperative owner can decline a request,
stop a discussion or change direction. The agent need not diagnose motives.
It can respect the change, leave unsettled choices open and preserve important
knowledge that would otherwise be lost.

Compare the following groups with the individual dispositions in the
foundations milestone's prior principles table. All sixteen expectations
under `principle@workflow-designed-within-expectations` are represented.
Preserve the reasons at the point where they affect the new design.

| Existing expectations | What to keep and where |
| --- | --- |
| The participant holds authority, the owner closes forks and is present for setup | S4a covers access to an appropriate decision maker. In setup and design, identify the particular decision that must wait. A technical tie may be delegated. |
| The owner brings a design question, tries to converge and accepts a methodology | S4b preserves shared purpose. Design can begin with a direct request. Leave room to explore or stop. S1 supports judgement over how to proceed. |
| The owner reads summary tables, corrects misreadings and ends discussions explicitly | Preserve the risks in attribution and recording guidance. Check what an answer actually covers. No promise of perfect owner attention or explicit closure. |
| The owner may reopen a thread and changes decisions through reasons | Preserve reconsideration in design guidance. Distinguish changed preferences from claims about the world. The owner need not prove a preference. |
| The owner states goals early and existing intent is discoverable | Preserve uncertainty in design and adoption. An incomplete record can be the starting point. |
| Sessions end between tasks, discussions fit one session and branches span few sessions | S7 keeps the ordinary coordination pattern. Check actual continuity and transcript coverage in planning, review and journal design. S2 precludes depending on memory or guaranteed owner recovery. |

For a proposed safeguard, identify the actual loss and ask whether it can
also occur with willing participants. For instance, an unanswered question
cannot authorize publication, regardless of why it went unanswered. Keep
that protection. A procedure for repeatedly extracting an answer adds cost
without protecting anything further. Apply the same reasoning to reviewer
findings. State any narrower technical operating conditions where the
affected component relies on them. Good faith in discussion supplies no
evidence that a file, command or input is safe.

S7 simplifies coordination within an activity. S2 explains why the results
still need to be intelligible to a fresh reader. A shared record of every
session's progress would impose reconciliation work even on unrelated
activities and could carry stale conclusions into another change. Start
with the main conversation and its workers. Follow the actual scope of the
work when it crosses that boundary.

### Proposed principles and the earlier rules

The discussion draft in `path@knowledge-architect@docs/proposed-principles.md`
groups recurring choices by the kind of judgement involved. These guide
our own design. Decide separately which methods to teach adopters. For
example, a reviewer of our methodology can apply P9 to a new requirement.
An adopter using that method need only understand what matters and why.

The owner accepted P1–P3 across the project (Q246–248). Replace the
old default that silence brings every imaginable situation into scope.
Requiring exhaustive exclusions makes ordinary engineering choices hard
to defend and encourages speculative safeguards. An unexpected case can
still expose a missing premise or a violation of an unconditional guarantee.

The owner accepted separate principles for structuring knowledge while
preserving judgement (P5a) and tracing losses between recording and use
(P12a). Keep repository storage and its rationale in design (Q249–251).

#### Select knowledge by its future use (Q253–255)

The owner recalls trying to control record volume by adding exclusions
to a broad instruction to record decisions. Each new exclusion left the
writer with the same unanswered question about what deserved preserving.
When revising the methods, teach contributors how to identify that value
before asking where an entry belongs.

For example, consider a future maintainer deciding whether to remove a
guard. The code may show exactly what input it rejects. The maintainer
may still need to learn which real use exposed the problem, who depends
on the protection and which trade-off justified rejecting that input.
Keep the parts that inform the choice. This example illustrates a way
to find useful knowledge without requiring a record for every guard.

Retain ease of verification as one consideration for facts and descriptions
of the implementation. A fact can be cheap to verify once someone knows
to ask. Keep a local consequence when the source alone leaves readers to
discover the connection. Reviewers should be able to explain what a
proposed addition or deletion would change for a later reader.

#### Can a new reader challenge the actual reasoning? (Q252–254)

When composing or reviewing a principle, ask what direction it gives,
why that helps, how to apply it and where its reasoning stops holding.
Use these questions to find gaps. Let the explanation take the form that
best conveys the relationships.

For reasoning, replace the current test of what the writer could recover
from files or a command. A writer who already knows the argument can easily retrace it.
A reader can derive a different argument consistent with every visible
choice. Defeating that argument later could convince the reader to reverse
a choice whose actual grounds still hold. Conversely, an invented defence
could keep a choice in place after its grounds have disappeared.

For a retained decision or principle, identify what the available evidence
actually establishes. Can a reader tell which consideration carried the
choice and why? Try varying a premise that would favour a plausible rival
explanation. Preserve the distinction where it changes the judgement.
An existing explanation can supply it. A known tie, preference or unresolved
question can be the honest answer. Keep a new justification distinguishable
from the original grounds.

Apply this during design while the reasons are available, and again when
selecting and reviewing durable knowledge. The value of preserving a reason
does not depend on predicting a particular future reversal. Leave the full
course of deliberation to history.

#### Engineering and verification (Q262–265)

The owner accepted the direction of P14–P20. Carry the three purposes of
verification into delegation guidance. A receiving agent can often check
whether earlier evidence still applies. Independent review serves a different
purpose and may justify a fresh investigation.

Use the P15 comparison when designing checker, search and review results.
For example, if a worker fails after another reviewer has demonstrated a
defect, keep the evidence for that defect and identify the gap in coverage.
A claim that depends on the missing investigation remains unsettled.

Separate the source of project facts (P19) from sharing the computation
that interprets them (P19a). Two interfaces can agree perfectly because
they share a mistaken assumption about our checkout. Conversely, both
can read the right declarations and interpret them differently. Test
these risks separately when designing the shared operations.

#### Disposition of existing principles

The sixteen expectations above and the following twenty-four rules cover
the earlier register. Use the prior principles table in the foundations
milestone to locate the individual identities. These destinations are
provisional until we examine the uses. Moving an exact guarantee into a
component's design leaves the guarantee in force.

| Earlier rules | Where to carry the reasoning |
| --- | --- |
| Compiled-in project facts and pure generated files | P19. Keep exact input sets and regeneration contracts with the model and generators. |
| History bounded by the branch | P11 and P15. Specify actual coverage in checker and gate design. Allow deliberate historical investigation. |
| A finding identifies the repair | P10 and P15. Distinguish causes when the remedy differs. |
| Safe automatic fixes | P17. Keep the byte comparison and eligibility rules with the checker. |
| Repository storage | P4. Preserve the choice and its trade-offs in storage design. |
| Plain text as a citation repair | P6. Preserve useful relationships. Specify their spelling with citation design. |
| Installed instructions work for adopters | P10. Try the instructions with only the information the adopter has. |
| Review by the writer's criteria | P16. Separate a challenge to a criterion from a violation. |
| Ask by reliance and check where cheaper | P2, P8, P10 and P11. Explain the dependency and choose when to check it in the relying tool. |
| Platform coverage and future breaking changes | P2 and P1 respectively. Keep the support matrix, merge and release requirements and present 0.x migration policy in design. |
| Workflow within expectations | P2 and the operating assumptions. Examine the loss a safeguard would prevent. |
| Exit codes and failed Git or Cargo calls | P15. Preserve command contracts and specific error propagation. |
| Argument refusal before writes | P17. Keep exact refusal guarantees with the CLI. |
| One command per question | P19a. CLI and MCP can expose the same computation. |
| Judgement under uncertainty and protection of project writes | P8 and P17. Specify ownership tests at the operation. |
| Printed path separators and the Git library boundary | Keep the interface convention and architecture decision in their respective designs. |
| Integration tests through public interfaces | P20. Exercise the consumer's actual use. |
| Code within component operating conditions | P2 and P17. Keep narrower premises where relied upon. Examine the actual protection a guard provides and its cost. |

Repository storage lets a contributor search and check the record beside
the matching code, take both to another host and work without network
access. It avoids managing another service. The owner accepts the extra
cost of a branch to file an issue. Revisit the trade-off if the material
becomes too large to carry with a checkout.

### Preserve useful distinctions from design discussions (Q256–258)

The owner recalls using a strict evidence requirement to contain the
effects of overly prescriptive methods. Reconsider how much authority
a method needs before placing another restriction on changing it.
P9 illustrates this with the old recording question. P13 distinguishes
a proposal worth trying from a claim of demonstrated effectiveness.

#### Discover concepts during design (Q259–261)

The owner drew an analogy with mathematics. A name with a clear definition
lets people reason about a concept and its relationships without retracing
the examples that led them to it. Later discussions can examine what
follows from the definition, challenge a premise or apply the idea elsewhere.

Teach this alongside discovering principles. When two participants keep
qualifying the same word or an argument works in one example and fails in
another, try naming what differs. Define each term well enough to decide
which applies in a new case. Try a case where one property holds without
the other. Keep the distinction if it helps someone draw a better conclusion.

For example, a numerical solver may report convergence when its residual
falls below a threshold. Accuracy concerns how close the computed solution
is to the intended answer. A solver can satisfy the stopping criterion on
a coarse mesh while the discretization error remains large. The distinction
suggests varying the mesh resolution before tightening the solver tolerance.
These meanings belong with the numerical method that uses them.

Keep definitions with the knowledge they clarify. The same technique works
across the foundational categories. Include short comparisons where readers
will use them. For larger ones, explain when to consult the reference and
how to find it.

Keep the names with a comparison and an example while the reason for
distinguishing them is clear. A table helps
when readers can compare the same properties across cases. Use prose for
a causal argument and a diagram when the relationships carry the meaning.

Make clear when a list is illustrative, when cases overlap and when the
system actually defines a closed set. A useful vocabulary need not become
a required classification, a form for agents to fill or a new type in code.

| Distinction | Where the comparison helps |
| --- | --- |
| Methodological knowledge and project knowledge | Explain the product in the README alongside the relationship graph. See the draft goal introduction. |
| Observation, interpretation, desired outcome and lead | Help authors and readers of issues, plans and review findings distinguish what is established from what to investigate. |
| Goals, grounding, assumptions, principles and decisions | Teach classification by the question answered and by what would challenge the answer. Preserve the foundations milestone comparison. |
| Requirement, method, capability and reference | Apply P9 in delivery design and make the distinction apparent to adopters choosing how to work. A project can impose its own requirements. |
| Mechanical operation, investigation, judgement and creative design | Use P10 when authoring or reviewing guidance, including an adopter's additions. |
| Economy of knowledge, delivery and expression | Use P12 to locate savings and examine what could be lost at each step. |
| Harness behaviour, instruction following and engineering quality | Use P13 to choose evidence when evaluating proposed changes to methods. |

The following examples belong with the relevant activities. Offer each
comparison where it informs the reader's judgement.

#### Recording and design

A broadly reasonable inference can fail because of local knowledge.
These examples illustrate subjects to explore across the five kinds of
knowledge. They do not require a separate entry for each subject.

| Subject | Plausible inference | What could change the choice |
| --- | --- | --- |
| Compatibility | Preserve existing behaviour. | No external consumer relies on it yet. |
| Robustness | Repair invalid inputs automatically. | A correction could invalidate a scientific result. |
| Performance | Optimize for small inputs. | Production workloads contain hundreds of millions of elements. |
| Correctness | Accept small numerical differences. | A conservation property must hold. |
| Maintainability | Abstract over several implementations. | A single implementation must remain easy to inspect. |
| Scope | Accept several common formats. | The tool exists to interoperate with one specific format. |

#### Independent review

Two different questions shape an investigation. Which direction should the
reviewer look, and what are they trying to establish? Try combining them.

| Direction | Verification | Judgement |
| --- | --- | --- |
| Inward, starting with supplied knowledge | Does the implementation enforce the stated limit? | Is the response to exceeding that limit appropriate? |
| Outward, exploring beyond it | Does another caller pass values beyond the assumed range? | Does that caller reveal a use the design should accommodate? |

One reviewer can move between these questions. The table implies no
particular number of reviewers or passes.

#### Choosing where information belongs

| | Maintained knowledge | Historical evidence | Local journal |
| --- | --- | --- | --- |
| Purpose | Guide future changes | Recover earlier circumstances | Help investigate current work |
| How to rely on it | Consider its kind and present applicability | Establish what happened then | Check the observation and its context before reuse |
| Where to look | Current project tree | Explicit investigation of Git history | Relevant session and its workers |

### How to treat the current citations

At the Stage I tip, the model lists 483 exact spans naming the 24 goals and
457 naming the 40 principles across 286 documents in total. These include
inventory references. They are leads, not 940 independent arguments to rewrite.
The initial assumptions home is empty.

Keep a temporary inventory in the plan mapping old entries to their intended
treatment and questions for migration. Retiring a goal or principle while
leaving a compatibility entry discoverable would keep steering contributors
by the old rule.

Preserve a baseline and group callers by subject. Check what inference each
reference supports. Retain the identity when the meaning survives. Where it
changes, reconsider the argument and any displaced knowledge. Remove empty
citations. Preserve historical identity in historical accounts. A statement
that an owner chose a design does not by itself need a citation to owner
authority. Check whether our instructions would recreate that habit.

## Decisions constraining the enabling milestone

### Review and preservation (Q153–182)

Remove the durable identity of a general undertaking, obligations and required
dispositions. Keep state needed to run an operation safely. A recorded assertion
of compliance cannot establish sound work.

Prepare the scope of change and discover available evidence. Give reviewers the
subjects to examine and access to the material they may need. Leave investigation
to them, including targeted trials in disposable checkouts with reusable builds.
The implementer runs ordinary gates. Independent examination checks the resulting
project, including consequences outside the supplied knowledge. Use the transcript
to find overlooked work, overstatements of the owner's words, unsupported claims
and actions the owner should have heard about. Investigate the use of a method
when evaluating that method. Avoid treating compliance as an end of every review.

Exercise an entire change with no journal command from the main session.
Reviewers should still be able to find useful evidence. In the Claude trial
even reading both pages of a verdict missed closing sections present in the
original reports. In Stage I a worker transcript held mutation evidence.
Give reviewers paths to originals. Test association after a rebase, a failed
launch in another checkout and a later session merely inspecting an identifier.

Workers can investigate and build locally. Explain the additional cost of
launching agents. Ordinarily leave that choice to the main session unless
the assignment warrants further dispatch.

Keep three independent ways to preserve information.

- Observe what happened mechanically, especially worker requests and responses.
- Allow a voluntary text observation, optionally bookmarking an earlier exchange,
  several sources or a deliberately saved experimental artifact. Require no
  later disposition. Observations can help decide what to preserve.
- Record enduring knowledge directly, including after discussions without a plan
  or code change. Keep future implementation claims in plans until true at merge.
  Investigate existing disagreements between the record and implementation.

Maintain what remains useful for future work. Preserve selected historical
evidence for its investigative value, including substantial design discussions.
Use a conventional location independent of plans in Git history, under project
publication policy with proportionate screening. Explain how to retrieve material
manually. Keep automatic historical indexing and durable links to archived
exchanges out of the initial scope. When revisiting a reply, recover the actual
question it answered. Never inject historical notes as standing instructions.

Advise adopters against autonomous harness memory for standing instructions
and contracts. Leave configuration to them. The obsolete API incident in
`issue@knowledge-architect@sharing-tentative-observations` illustrates why
a plausible old note can misdirect planning.

### Journal and transcript (Q183–191)

A compaction summary can point to an exchange. Recover the original before
attributing a position to the owner. A tool request alone cannot establish
that the tool ran or that its intended effect occurred.

Default to the current session, its workers and operations. Allow explicitly
selected earlier sessions. Defer broad cross-session discovery and sharing.
Use a typed representation of sources, actors, positions, events and relationships.
Represent missing information and incomplete live observations explicitly.

Give each useful invocation a local identity. Several can share a shell call.
Record confirmed launch relationships and distinguish inferred associations.
Accept session-family identity where actor identity is unavailable. Refine later
when possible. Avoid adding receipts to ordinary CLI output.

Retain assignments, meaningful inputs and results, questions, reports and
failures independently of native transcript retention. Capture independently
what would be hard to recover elsewhere. Preserve optional journal information
separately from execution recovery. Missing journal capture should leave ordinary
operations usable. Refresh disposable indexes on demand, initially allowing
rebuilds. No automatic retirement of journal information initially.

#### Observations and their sources (Q319–322)

Keep the transcript model useful independently of the journal. Decode
typed observations before formatting text. Preserve tool arguments and
results in their recorded form where available. A native user message
may carry an automated assignment. Keep the recorded role distinguishable
from what we know about the actor. A repeated rendering of an answer in
one source need not represent another exchange.

| Question | Source to consult | Limit |
| --- | --- | --- |
| What did klarch launch and what can it safely continue? | Execution state | A requested action can have an unknown outcome. |
| What did the harness record? | Native transcript | The harness can omit, summarize or truncate content. |
| What can we establish about an investigation? | Journal observations linked to their sources | Some associations may be inferred or unavailable. |

Store meaningful klarch invocations with their exact inputs and outputs,
alongside typed representations where available. Bring in native transcript
observations on demand. A search can connect one shell call to several
klarch invocations, each to its assignments, and each assignment to a
report and a native conversation. Make the links traversable even when
only part of this history survives.

Share immutable artifact storage between execution and the journal. Give
each its own references to a report so that releasing the execution record
leaves the journal copy available without duplicating the bytes. Exercise
independent retention and loss of the native source. Keep original
observations separate from disposable indexes and derived views.

#### Where to capture a response (Q323–326)

Consider a search that produces three pages. The search computes
the full result before returning the first page. The caller pipes that page through
head and never asks for the others. A reviewer needs to distinguish
three observations.

| Observation | What it can establish |
| --- | --- |
| Operation result | What the search found, including the later pages |
| Invocation response | Which page and warnings klarch prepared for this caller |
| Harness record | What survived downstream processing in the recorded exchange |

Preserve the application payload at each interface. For the CLI, capture
arguments as received and relevant input, output and diagnostic streams
separately. For MCP, capture the tool name, arguments and tool result.
Exclude unrelated shell state and protocol traffic. Record known write
failures. A successful write cannot establish what the model read.
Link subsequent page requests to the result without repeating it.

Each capability selects the meaningful observations it contributes while
it has access to typed inputs and outcomes. Centralizing this decision in
a list of CLI commands would duplicate knowledge of what each operation
produces and miss calls through other interfaces. The shared delivery
code can attach the actual response to the same invocation.

| Example | Useful contribution |
| --- | --- |
| Search or review | Scope, selection, assignments, exchanges, reports and combined result |
| Worker guidance | Actual assignment delivered, including dynamic inputs. For ordinary handbook reading see Q367–370. |
| Documentation query | Query and result |
| Voluntary note | Text and available provenance |
| Continuation | Link to the result and the portion returned |

Exclude ordinary journal and transcript consultation from automatic
capture. Recording the investigation of earlier activity among the
events under investigation would obscure them and recursively duplicate
results. Native transcripts may still show those calls. Help, polling
and waiting ordinarily add no information worth retaining. A new report
remains worth recording even if the caller learns about it by polling.

#### Attribution and scope (Q327–330)

Keep one local journal per clone across its linked worktrees. Default
exploration to the current session family. Other sessions and observations
without a session require explicit selection. Preserve meaningful manual
invocations even when no session can be identified. Parallel sessions
can use the same checkout, so its path cannot select a session.

| Association | What it establishes |
| --- | --- |
| Project | Which project the observation concerns |
| Session family | Which main session and its descendants to consult |
| Actor | Which participant produced the observation, when known |
| Tool call | Which harness call the invocation came through, when known |

Keep these associations separately. A shared session identifier can
establish a family while leaving the actor unknown. One shell call can
run multiple klarch commands. Supply the execution identity to workers
through their environment, independently of native harness metadata.
A nested process can inherit that identity. It links the observation to
an execution without proving which descendant made the call.

Use reliable identifiers and known execution relationships to refine
associations. Leave ambiguous observations unresolved. For occasional
recovery a person or agent can compare commands, timestamps and working
directories manually. Similarity alone would risk quietly importing
unrelated work into a review.

Exercise two sessions issuing identical commands in one checkout,
a native child sharing the parent's session identifier and a manual
invocation between them. Check default visibility and explicit retrieval
before and after a transcript supplies additional reliable identifiers.

#### Exploring observations (Q331–334)

| Journal operation | Use |
| --- | --- |
| List | Discover the activity in a selected scope |
| Show | Inspect an observation, its provenance and nearby links |
| Search | Find observations by text, regular expression and typed filters |
| Note | Leave a voluntary text observation, optionally with sources |

Show a short description and a usable identifier for each related item.
For example, a reviewer can follow a discussion to an investigation,
inspect its assignment and open one report. Let the caller decide which
links to follow. Keep independent transcript listing, reading and search
available for sessions outside journal coverage. Share the transcript
model and rendering across both routes. Defer more advanced retrieval.

At review dispatch, mark the point up to which journal exploration
defaults for that review. This keeps the reviewer's investigation and
concurrent findings out of the initial material. Allow explicit access to
later activity. Applying a default scope requires neither copying the
journal nor stopping new observations.

A possible implementation takes one journal position before dispatching
the first member of a review group. A reviewer queued behind a build
would then start with the same scope as an immediate launch. For native
sources use known positions where available and expose gaps. A source
discovered later may describe earlier work. Keep it discoverable without
silently treating it as material available at dispatch. Test with an
early report, a delayed reviewer and a transcript found after both start.

#### Historical evidence in Git (Q335–338)

Ask what a future investigation would gain from the original exchange.
A later reader may need to understand how an apparently sound decision
survived repeated corrections. The current decision can explain why it
stands today without reconstructing that process.

| Material | Usual treatment |
| --- | --- |
| Substantial design discussion | Preserve the relevant conversation unless there is good reason to omit it. |
| Goal setting | Preserve the discussion and a short account of its circumstances. |
| Investigation establishing an important external fact | Maintain useful findings and select original evidence worth revisiting. |
| Review uncovering an important misconception | Consider the report and the ensuing deliberation together. |
| Routine implementation and verification | Usually leave the detail in the journal or CI. |

For example, a consumer might use
`path@elsewhere@example-project/.knowledge-architect/history/2026-12-19-worker-execution/`.
Give it a short README explaining the subject, circumstances and contents.
Keep other files flexible. Export actual exchanges as readable Markdown,
preserving attribution, source positions, questions, qualifications and
corrections. Include tool calls and results selectively. Make omissions
and gaps apparent where they affect interpretation.

Provide selection, export and redaction. Examine the result under the
project's publication policy. Screen ordinary text proportionately. Routine
exports need no special approval ceremony or mandatory policy configuration.
Commit the selected directory and remove
it in a subsequent commit. Keep both changes through integration. A
squash spanning both would erase the material from the resulting history.
Use ordinary Git operations for publication and recovery. For example,
locate additions with `git log --diff-filter=A -- .knowledge-architect/history/`
and read a file with `git show COMMIT:PATH`. Verify this on the integrated
history while keeping the files out of the current tree.

### Execution (Q192–208)

Compose mechanical work, including filesystem operations between worker steps,
with independent investigations. Use an operation, its worker conversations
and their individual attempts as distinct identities. Keep the operation logic
testable over constructed inputs and events. Design around real operations before
generalizing. Preserve these capabilities in the detailed plan.

- Run independent workers concurrently within resource bounds. A question
  suspends only work that needs the answer. Preserve useful responses including
  malformed ones. Avoid automatic paid retries for presentation errors.
- Resume individual conversations natively for answers, clarifications and
  examination of repairs. Distinguish the revision examined at each exchange.
  State when a replacement has to reconstruct context. Reassign the environment
  explicitly, including scratch, checkout, target and obsolete paths.
- Use an ephemeral coordinator and independent runners that can preserve
  results after coordinator failure. Prevent duplicate paid launches. Distinguish
  absence of evidence from evidence that no launch occurred. Reconcile uncertain
  workers before reusing a lease. Released pool slots remain disposable.
- Require a working systemd user manager before paid dispatch on Linux.
  Keep the runner outside the transient scope it supervises.
  Process lifetime management protects resources. Host isolation remains the
  consumer's responsibility.
- Let the initiating call return while execution continues independently.
  When waiting, default to completion, failure or a need for intervention.
  Allow waiting for new partial results. A background wait can notify the
  main agent. Cancelling a wait leaves execution alone. Defer richer native
  notifications and optimization of shared caching across independent workers.

One useful integration trial would start three conversations and disconnect
the initiating caller. Collect a partial answer, continue A and interrupt C
while B runs. Use an intermediate filesystem operation on the results to
prepare another assignment. Reconnect and verify what can still be collected.
Exercise the sequence cheaply with controlled processes before live trials.

### Component boundaries for agent operations (Q273–276)

A reviewer asks for clarification while a second reviewer finishes. The
first question leaves part of the review open. The second report remains
available even if the coordinating process exits. Answering the question
may resume a paid conversation. Looking up the earlier exchange must never
launch a worker.

Today the CLI captures review sources, chooses a worker, creates Work
and starts a pass. The pass advances through ordered assignments against
the Work store. The worker driver acquires the checkout, delivers material,
calls the backend and records events. Work owns the operation transitions
alongside unrelated obligations. Removing obligations still leaves the need
to know whether a paid attempt started, what it returned and when its
checkout can be reused.

Separate orchestration and execution into crates. Give methodology the
reasoning and recommendations for selecting investigations. Orchestration
conducts the selected investigations. Design around concurrent review and
multi-step investigations before extracting shared abstractions. Keep
execution and journal persistence logically independent even if they share
storage infrastructure. The first reconciliation below fixes the responsibilities. Detailed interfaces remain open.

| Component | Question it answers | In the example |
| --- | --- | --- |
| Methodology | What guidance will help a person or agent do this activity? | Explain which questions deserve independent scrutiny. |
| Orchestration | Given the purpose of this operation, what should happen next? | Keep the question open, present the other report and route the answer to the right reviewer. |
| Execution | Which actions can run, which have run and which are safe to continue? | Run independent assignments within bounds. Persist attempts and reconcile worker lifetime before returning resources. |
| Agents and harness adapters | How do we conduct one exchange with the selected harness? | Continue the identified conversation and distinguish its new reply from earlier material. |
| Worktree pool | Which checkout can a worker use? | Lease and release a verified slot with its reusable build directory. |
| Transcript | What does a harness session actually contain? | Recover the question with its surrounding exchange and identify gaps. |
| Journal | What observations can contributors consult? | Find the report and its provenance even after the session is gone. |
| CLI and MCP | How does the caller express a request and receive an answer? | Expose the same operation through both interfaces and keep lookup distinct from continuation. |

Keep the direction of reliance explicit. Orchestration can request execution
without execution knowing the meaning of a review finding. Execution must
retain enough information to reconcile attempts if journal capture fails.
The journal can retain copies of meaningful exchanges independently of
execution cleanup. An observation in the journal cannot authorize a retry.
Share the identities needed to correlate them. Avoid making a journal entry
or the enclosing development task a prerequisite for running an operation.

As a first test, feed a review transition a question and a completed report
in either order. Check that the independent report remains visible and
that neither order relaunches the questioning worker. Supply an answer and
examine the requested continuation without running it. Separately exercise
the executor with a controlled process and a real checkout, including loss
of the coordinator after launch. This tests different failure modes from
an ordinary successful exchange with a harness.

#### First reconciliation with the workspace (Q598–601)

Trace one review across a caller disconnect. Today the CLI's ground/verify
module captures the sources and begins a Pass. The pass loads its ordered
steps from Work. Its driver and the search driver both construct the
orchestration crate's Execution around the Work store and a selected backend.
Even the type returned by the review owns a Work. Continuing reloads the
original request and checks the scope again. This explains why replacing
the command surface alone would leave the old unit of progress in place.

Cargo metadata shows that the CLI already assembles the two provider crates.
Each depends internally only on agents. The standalone transcript reader
depends internally only on Git. Keep those useful boundaries. The checker
and creation tools already depend on methodology. Keep handbook generation
usable there without pulling in execution, a journal or live clients.

| Internal crate | Proposed responsibility | Boundary to test |
| --- | --- | --- |
| agents | Define requests, native conversation handles, prepared invocations and provider observations. | Interpret a recorded exchange without processes, storage or Git. |
| claude and codex | Prepare and decode each client's live exchanges. | Change a provider flag or output format without changing lease recovery. |
| transcript | Decode native histories with their own discovery and attribution rules. | Read a session after sign-out, independently of dispatch configuration. |
| local-state (new) | Locate a project within the shared clone and publish and verify immutable bytes. | Inspect without creating state. Two projects in one repository keep distinct identities across worktrees. |
| execution (new) | Own dispatch claims, attempts, supervision, capacity, leases and atomic driver checkpoints. | A runner can finish after the caller and coordinator disappear. |
| orchestration | Own review and search decisions, assignments, joins, follow-ups and the interpretation of each driver's saved state. | Restore either driver without teaching execution its decision rules. |
| journal (new) | Keep independent observations, consult transcripts and build disposable views. | Recover the original report after execution maintenance. |

Retire work after its callers move. Extract the location checks and artifact
implementation while old callers still have tests. Leave old storage and
its cleanup rules isolated. In particular an older executable inspecting
unreferenced Work files cannot know about new references. Give the new
artifacts a distinct location. Keep SQL schemas and retention decisions
with their respective users. Start with retained bytes. Before reclaiming
shared bytes, account for both owners and publication in progress.

**A checkpoint across two domains**

A review decides to ask two reviewers. Its typed state includes the selected
subjects and assignment identities. Execution needs to commit that state and
the requests together, but has no reason to interpret a subject. Let the
driver supply a versioned encoding of its state and a typed batch of actions
with the expected checkpoint revision. Execution conditionally commits the
batch and the checkpoint together. Keep the encoding private to persistence.
Test the review's decisions directly with typed values. Check compatibility
before allowing a new coordinator to advance an old driver. An unknown
driver version should still permit inspecting a completed attempt.

The executable connects the runner to its adapter and the observation sink.
A runner saves the correlated answer to execution first. It can then offer
the journal a reference to the immutable report with the identity of the
observation. This works even when nobody is waiting. A crash between those
steps leaves a recoverable answer. Allow later collection from execution
to fill the gap using the same identity. Repeated collection of that
observation and two independent identical answers are different cases.
Exercise both. If the journal is unavailable, an ordinary review can still
finish. If execution cannot record a claim, dispatch cannot safely proceed.

**A reply survives an unsuccessful attempt**

The agents crate's WorkerSession currently collects one attempt. Its response
accessor requires clean exit and rejects conflicting events. Keep the raw
observations and replace this single success test with separate answers.

| Question | Example outcome |
| --- | --- |
| What did the adapter observe? | One correlated text reply, with the original bytes available. |
| What did execution observe? | The process exited unsuccessfully. A descendant may still hold the checkout. |
| What can the driver do? | Show the reply and the failure together. Leave the assignment open for judgement. |
| What can the pool reuse? | Keep this lease until supervision establishes release is safe. |

Exercise the same input with a clean exit but no reply. A successful process
does little to establish whether the review answered its question. Preserve
the distinction in both CLI and MCP views.

#### Exchanges and attempts in a reviewer follow-up (Q277–278)

The existing WorkerSession collects events for one attempt. A Claude
launch allocates a new UUID. The Codex decoder learns a thread identifier
from the stream. Both adapters parse the worker's text into WorkerResponse
inside provider decoding. A reply that fails this second parse can disappear
from the returned events even when the provider delivered useful text.
The shared process driver currently decodes captured output after exit.

Use a concrete follow-up to test the replacement. A reviewer reports a
defect in A. The main agent asks whether B fixes it. The launch fails
before a process starts, then a later attempt succeeds. The caller loses
the response and requests the result again.

| Identity | What it distinguishes | In this example |
| --- | --- | --- |
| Operation | The coordinated review | One review may involve several reviewers. |
| Conversation | One worker's continuing context | The same reviewer can recall its reasoning about A. |
| Exchange | A particular request and the observations answering it | The review of A and the comparison with B are distinct requests. |
| Attempt | One effort to execute that request | Both attempts to ask about B belong to the same exchange. |

An exchange can be identified by its position within a conversation.
It need not become another object a caller must manage. Preserve the
subject revision, comparison base when relevant, request and evidence
references. Reassign temporary resources per attempt. Keep the provider's
continuation handle separate from our identity and distinguish a requested
handle from one the harness has confirmed.

Reading the report after a lost response should perform no launch.
If a request may already have reached the provider, reconcile what is
known before considering another paid attempt. Sending a clarification
after a malformed reply is a new exchange. A missing native conversation
may justify a replacement with selected material and explicit provenance.
Do not silently substitute one for the other.

Separate what the harness reported from what the operation can conclude.

| Question | Responsibility |
| --- | --- |
| Which conversation responded and what text arrived? | The adapter decodes provider events, preserving observations even if a later event contradicts successful delivery. |
| Did the process exit and can its resources be released? | Execution checks process supervision and what may still be running. |
| Is the text a question, report or other usable response? | A shared interpreter checks the requested response format while preserving the original text. |
| Does it address the assigned question about B? | The operation applies its own checks and leaves substantive judgement to the receiving agent. |

Exercise the separation with a correctly delivered response in the wrong
format, a valid response followed by an execution error and a successful
follow-up in a different slot. In each case inspect what can be recovered,
which conclusions remain justified and whether another launch is requested.

#### Who owns the context of a worker? (Q312–315)

The present WorkerSession name can suggest that it holds the model's
context. It collects observations of one attempt. The current review
driver can supply an earlier response and a ruling to a new launch.
The harness owns the conversation and restores it on native continuation.
Clarify the Rust names and the source of each observation when designing
the interfaces.

| Question | Preferred source |
| --- | --- |
| What prior context should the model receive on continuation? | Resume the confirmed native session through its harness. Supply the new request and current environment, including changed paths. |
| What answer did this invocation deliver? | Read the harness output for this attempt. Preserve the final answer and contradictions independently. |
| What happened earlier, or what could be recovered after losing the output? | Consult the native transcript, checking session identity and boundaries of the particular exchange. |
| Did the command take effect, and is the slot free? | Check the actual effect, supervision and lease state. A conversation can resume even when a command's outcome remains unknown. |

Keep a small local conversation binding with an opaque native handle,
harness and any location needed to resume or inspect it. Link it to the
operation's exchanges. Retain assignments, final reports and artifacts for
investigation independently of harness retention. Avoid maintaining a
second full transcript by default or reconstructing model context from our
journal on ordinary continuation. Keep transcript observation available
for investigation without requiring an active watcher per worker.

If a worker was interrupted, first distinguish a surviving process from a
stopped one. Recover available results before spending another invocation.
If the caller chooses to continue, identify unresolved effects in the new
request. Never silently treat a previous answer as the answer to a new
exchange. An unavailable or ambiguous native handle needs an explicit
recovery choice.

#### Inspecting a running worker (Q315)

The owner regularly inspects running subagents in Claude Code. Provide
that ability on demand through the transcript reader. For example, while
waiting for a reviewer, the caller can see which paths it has investigated
and whether a slow test is the last action visible. Reading should work
without interrupting the worker or paying for another exchange. A quiet
transcript alone tells us little about whether the process is still alive.

A possible first interface returns recent messages and tool activity for
the selected worker, identifies the exchange where known and gives a
position for fetching subsequent activity. Allow a separate CLI invocation
to inspect while another waits. Avoid holding a database write lock across
the wait. Distinguish an unavailable transcript from one with no new events.

Both current file readers try to decode the last line even if the writer
has yet to finish it. Exercise inspection with a JSON record split across
two writes. The first read should show earlier complete events and leave
the undecodable tail pending. After the second write, refreshing should
show the completed event exactly once. Keep a malformed complete row
visible as a gap. If the file ends permanently with an incomplete record,
report the limitation when reading the finished transcript. Check source
identity before reusing a position after replacement or truncation.

#### Text replies and mechanical interpretation (Q277–280)

The owner accepted the four identities and the separation between delivery
and interpretation. Make ordinary text the primary reply format. Agents
can explain a finding, quote code and qualify a conclusion directly in
prose. The owner expects reliability with elaborate formats to vary with
model training. A malformed wrapper can otherwise hide the very evidence
that the investigation was meant to obtain.

The current review asks a worker to encode a Markdown document inside a
JSON string. The document must repeat an assignment key and supply six
ordered headings, including an end marker. The collector uses the fields
for declared coverage, mechanically opening concerns and handling gaps.
Reconsider each use as those responsibilities change. Keep association
with the assignment through execution records and harness correlation.

The harness can still emit structured protocol events. Decode those
separately and retain the original answer before interpreting it, including
when a later event leaves the attempt uncertain. Keep a small shared way
to request judgement. Introduce further annotations only where the
recipient can explain what it will do differently with the information.

#### A single intervention marker (Q281–283)

For ordinary review, give the reader the text in full or a way to retrieve
it in full. An unmarked reply establishes only that text arrived. It can
include findings, qualifications, incomplete work and unanswered questions.
No special spelling is required to report that nothing was found.

Use one optional marker on the first nonblank line of the final reply.
A worker that needs intervention explains the question or blockage in
the body alongside any findings already established. The proposed
spelling is `[klarch:question]`.
Recognize the marker only in the designated position. A quoted example
later in a report or in tool output should have no effect.

On a recognized request, notify the main session and let unrelated work
continue. Keep the answer and any paid continuation under caller control.
If the marker is malformed or the body is missing, expose the ambiguity
with the text. A reader can follow up on any exchange even when the worker
forgot the marker. Never infer that a process stopped, a review passed or a
launch was authorized from what the model wrote.

Where another operation needs to combine results by subject, consider
a small heading with an identifier followed by prose. The tool can supply
the identifiers and check them against the assignment. Keep unrecognized
or ambiguous passages visible. Do not silently attribute them or count a
missing section as a negative finding. Leave section syntax to a concrete
consumer. Ordinary reviews need none. Keep the shared protocol limited
to intervention.

Test recognition on unmarked prose, code examples containing markers,
a question accompanied by findings, an empty marked reply and a damaged
annotation. Verify that every original reply remains retrievable, that only
a recognized request signals intervention from the text and that interpreting the text
alone cannot trigger another paid attempt.

#### Checkable output files alongside a reply (Q297–298)

The owner recalls more reliable delivery when the old record searcher
could fill a report file, check it and repair local mistakes before
returning. That is an observation about prior use. The mechanical trial
below establishes what the checker can do, leaving the comparative effect
on agent performance open.

Separate the answer to the main agent from material a later computation
will read. A reviewer can return prose alone. A searcher producing many
classifications can edit a prepared file, run a focused check and return
the path with any observations useful to the main agent. This lets the
worker act on a precise diagnostic while it still has the relevant context.
It also avoids escaping a long document inside an answer or paying to
send the complete document through the conversation again.

Make expected output files part of the assignment. The operation can
prepare inputs and collect outputs between investigations directly,
without paying a worker to relay or reformat the contents.

| Participant | Responsibility |
| --- | --- |
| Operation | Name the expected file and supply the assignment, any useful template and a local check command. |
| Execution | Give each attempt its own scratch location outside the disposable checkout. Collect the requested bytes under the attempt identity. |
| Worker | Write the file, check and repair it where possible, and report its location, findings or remaining difficulty in ordinary text. |
| Operation | Apply the same individual validation to the collected bytes against the original assignment. Check relationships across files once the necessary results arrive. |

Give the worker the intended path in advance when the operation knows it.
The collector can then locate the file without parsing the answer. Preserve
available text and incomplete material for investigation on failure. A
request for intervention can accompany a draft. Do not treat file existence
or a report of a successful check as completion. A continuation can start
with an earlier draft copied into fresh scratch. Keep the prior version
identifiable.

The searcher before commit 25ec38900 used worklist --check on its own
directory before returning. The main session used worklist --verify on
the set. A local trial with the two assignments from the query tests
rejected a wrong word in a quotation, accepted the correction before the
second directory existed and verified both reports after it was added.
Current orchestrated search also checks demand declarations against the
assignment. The standalone command alone cannot certify that extra condition.
Share each operation's individual validator between worker and collector
so a local pass means the same thing on the same inputs. Reconsider the
demand declarations when removing obligations.

#### Supplementary files (Q299)

A worker can leave a reproducer, a table of measurements, a patch or
other useful material of its own initiative. Let the worker choose the
format and explain its use in the reply. A missing supplement does not
invalidate an otherwise usable answer. A file offered for inspection
carries no instruction to run it.

Propose a conventional directory within the attempt's scratch space for
files the worker wants to share. Let the worker organize the contents.
Make relative paths discoverable with the response, including when a
reproducer spans several files. The pool already preserves scratch across
checkout release. Keep private inputs, incidental files and build products
out of automatic collection. When another operation needs a supplement,
let the caller select it and preserve the version actually passed on.
A later use can give an originally optional file a specific role.

### Purpose-specific Rust drivers (Q300–303)

Make it easy for a knowledge-architect developer to add an orchestration
that uses what the tools know about a project. Write a Rust driver for
one purpose, such as a record search. The driver decides which work is
ready. Share capabilities for operating on the record, running workers,
collecting files and continuing conversations. A workflow language, an
external script format, a general dependency graph and the ability to
invoke another complete orchestration as a child are outside this scope.

Use a tree of tasks to reason about concurrency. The driver can start a
group of independent investigations and join their results where a step
needs them together. A branch can itself do several things in sequence or
open a smaller group. A join is local to the group that needs it. A question
in one branch must leave unrelated branches able to proceed, including
those still queued for capacity. Surface the question immediately.

For example, consider a systematic examination that specifically calls
for a checked file of classifications from each investigator.

```text
Search
  Prepare the selection from the project model
  Investigate in parallel
    A   Read entries → ask for judgement → continue → check file
    B   Read entries → check file
    C   Read entries → check file
  Join the required reports
  Combine and publish in assignment order
```

If only two workers can run, A waiting for judgement should free capacity
for C once A's process and resources are reconciled. A waiting conversation
needs its identity and earlier exchange. It need not keep a running process
or the previous checkout. Expose B and C as they finish. An incomplete
report can warrant intervention even after all workers have stopped.
The driver decides whether the available results suffice to proceed.

#### Implementation approach

Write the normal path in the vocabulary of the activity. Keep selection,
validation and aggregation as ordinary functions over typed inputs. Give
the driver a small number of calls for externally visible effects. Use
operation-specific state or action types where they clarify an actual
decision. Avoid requiring every driver to encode each function call as a
command and implement a second interpreter for those commands.

| Example | What operation logic decides | What needs an external action |
| --- | --- | --- |
| Prepare assignments | Select subjects and construct briefs from the supplied model | Read the repository and prepare scratch files |
| Run a batch | Identify investigations that can proceed independently | Lease slots and launch within the available capacity |
| Examine one report | Apply the individual validator to the delivered bytes and frozen assignment | Collect the file and retain the bytes examined |
| Combine reports | Check coverage and produce outputs in assignment order | Persist the resulting files and supply selected inputs to a later step |
| Ask for judgement | Identify which step needs an answer and present its context | Deliver the question and accept a reply from the main session |

The current search driver visits workers in a loop and returns at the
first unresolved assignment. In contrast, the query library already
checks one report independently and combines a complete set in assignment
order. Use this as a test case for the programming model without committing
to the old selection or reporting policy.

Exercise the example with the reports arriving in different orders.
After stopping and restoring the coordinator while A waits, B and C should
remain available. Answering A continues only that conversation. A failed
validation leaves a usable draft and diagnostic. It cannot itself request
another paid launch.

A second example crosses activity boundaries. An independent reviewer
returns a small reproducer. The main agent chooses to have the same reviewer
test a repair. Copy the selected reproducer to the new attempt's scratch
space and supply the changed revision. The worker can examine and run
the reproducer without publishing it, reusing the original checkout or
asking the main agent to perform the file transfer. Keep both observations.

Keep the tree as a way to express the driver's control flow. Persist the
decisions needed for recovery, such as the frozen selection, group members,
exchange identities and accepted results. A replacement coordinator can
reconstruct which work is ready from that data. Keep open files, live
processes and closures outside saved state. Do not recover by blindly
repeating a driver from its first external effect. Test whether the same
small set of execution capabilities suffices for both examples.

#### Checkpoints in an ordinary Rust driver (Q304–305)

Coordinate effects directly in the driver. Keep the substantive computations
pure and independently testable. Introduce explicit checkpoints where losing
progress matters. A short computation can simply run again on the same
inputs. For search, preserve the selection and assignment identities before
dispatch, the individual deliveries as they arrive, and the inputs used
to publish the aggregate. Use the same execution claims on recovery.

A driver should be able to request a batch, examine ready results and
decide whether to continue, wait or yield to the main agent. A join that
merely blocks until every worker succeeds would strand a question that
must be answered before the group can finish. Surface such events while
the coordinator continues with independent work. If all remaining work
needs outside input, the coordinator can exit at a checkpoint. Continuing
later depends on the saved state. No suspended Rust stack needs to survive.

#### Comparing concurrency implementations (Q307 investigation)

A local Rust probe launched short child processes with capacity two. A
returned a signal standing in for a question while B ran. C used the
released capacity. A follow-up started after both independent reports.
One version used standard scoped threads and a channel. Another used a
single-threaded Tokio runtime with asynchronous process waits and a
JoinSet. Both produced A, C, B, follow-up in three runs each. This tested
scheduling feasibility. It measured neither throughput nor recovery and
did not exercise a harness or a real lease.

#### Scheduling and limits (Q308–311)

Use ordinary synchronous Rust for initial drivers. Start only as many
independent runners as the operation can admit. Use channels or process
notifications to wake a coordinator and check persisted outcomes on wake
and after interruption. A missing notification must not lose a result.
Use scoped threads for bounded local work whose lifetime belongs to the
calling process. Independent runners must survive coordinator loss.
Keep the scheduling choice inside execution.

The current workspace uses blocking Git, filesystem and SQLite calls.
Tokio is absent from the lockfile. A runtime would still have to accommodate
these calls and independent processes. Reconsider it if multiplexing many
live streams or handling concurrent transport requests becomes a substantial
part of the implementation. The current MCP server handles calls serially.
A long wait there would block inspection and cancellation from that client.
Bound MCP waits and allow a longer background CLI wait. Ending a wait
leaves the operation running. Cancelling workers is a separate request.

Default to 20 concurrent workers across klarch operations in a clone,
including linked worktrees and parallel main sessions. Allow local
configuration and a smaller limit on an individual operation. Count active
attempts, including those whose coordinator has exited. A conversation
waiting for an answer after its process stops consumes no worker capacity.
Exercise the shared limit with two coordinators racing for the last place.

Most investigations involve reading and writing text. Twenty is the
owner's starting preference, not a measured machine capacity. Keep the
responsibility narrow. Klarch coordinates the launches it requests and
the slots it leases. Users choose workloads suitable for their machines.
A driver anticipating expensive builds can request fewer simultaneous
workers. Avoid a general scheduler with task weights, machine load
monitoring or accounting for unrelated sessions. Concurrency alone gives
no bound on total paid launches.

#### Preparing workers (Q316–318)

The orchestration knows which work the agents are likely to do. Choose
preparation by assignment. An adversarial reviewer might benefit from
compiling tests before launch. A documentation reviewer might need only
the checkout. Keep both free to build and experiment in their slots.

Allow project-specific preparation commands. A generic development build
can leave both a pinned release executable and tests with different features
cold. Decide the configuration format alongside the first concrete use.

Within a batch, perform the planned expensive builds one at a time, using
ordinary build parallelism and the persistent target directory of each
leased checkout. Launch each worker as soon as its prerequisites are ready.
For example, A investigates while B's tests compile. C can start immediately
if it needs no preparation and capacity is available. Avoid making a slow
build a barrier for the whole group.

This replaces the proposed division of build jobs among workers. Today
the pool suggests a job count based on the number of slots taken together.
That count says little about how many workers will build. The pool's
experience with concurrent cold builds motivates staggering predictable
costs. Accept that later experiments and independent operations can overlap.
Remove automatic job sharing from worker launches. Keep the question of
the standalone pool command's output separate.

Other preparation may apply once to the whole operation or separately
to each checkout. Use ordinary driver steps at the appropriate scope.
For example, compute a selection once and write each worker's input file
in its own scratch space. Introduce shared scheduling machinery only if
concrete operations need it.

### Boundary between agents and execution (Q286–289)

A useful separation test is replacing a harness while keeping the same
rules for timeouts, worker lifetime and checkout reuse. A second test is
replacing the Linux supervisor without changing what counts as a Claude
or Codex reply.

Today both adapters implement Backend::run by constructing a command and
calling the process driver in agents. The driver starts the process, waits,
then decodes bounded output from anonymous files. Orchestration acquires
and releases the lease around that call. A coordinator disappearing with
those file handles can leave a paid worker running without a collector.

Move control of worker launches to execution. Keep the following API sketch
illustrative. It describes the direction of calls between internal crates.

| Responsibility | Input | Result |
| --- | --- | --- |
| Agents defines a conversation request | Start or continue, message, target and assigned environment | Validated inputs including the provider handle for continuation |
| Harness adapter prepares a launch | Request and any preallocated provider identity | Program, arguments, working directory, environment changes, standard input and expected correlation |
| Execution supervises the launch | Prepared invocation, attempt, lease and limits | Captured output, exit observations and evidence about remaining processes |
| Adapter interprets provider output | Captured records and expected correlation | Session observations, usage, original answer and protocol diagnostics |
| Execution reconciles the attempt | Persisted observations, worker lifetime and lease identity | Available answer, uncertainty, and whether the lease can be released |

Keep process supervision out of the adapters. Keep provider flags and wire
formats out of execution. A runner can feed provider records to a decoder
as they arrive and finish decoding after exit. Preserve a confirmed session
identifier early. Capture recovery material in attempt-owned files with
explicit limits. Record truncation or capture failure. Avoid persisting the
inherited environment or treating a stored command as permission to run it.
Prepare a fresh invocation for continuation with the current lease and
paths. Only the provider conversation and the intended subject carry over.

Use internal modes of the same klarch executable for the ephemeral
coordinator and the independent runners. Keep the runner outside the
supervised worker group. A coordinator selects
ready actions and an independent runner owns one attempt through cleanup.
Claim the attempt durably before any paid launch and prevent two runners
from exercising the same claim. Record a unique supervision identity before
spawn. Loss of the runner between claim and confirmation can leave an
uncertain launch. A replacement must reconcile the attempt before release
or retry. The absence of a live process alone cannot establish that the
provider never received the request.

Treat these observations independently.

| Observation | Consequence |
| --- | --- |
| A correlated reply arrived | Preserve it even if later execution fails. |
| The harness exited successfully | Its exit status is known. Descendants may still use the checkout. |
| Supervision establishes the attempt has stopped using its resources | Release the matching lease once collection is safe, even after a failed exchange. |
| Termination is uncertain | Retain the lease and explain what still needs investigation. Other slots can remain usable. |

Require a working systemd user manager on Linux for initial supervised
worker execution. Check availability before launching a paid worker.
Keep the build, ordinary tools and independent tests usable without that
service. Keep this choice inside execution so another supervisor can be
introduced independently. A Linux child subreaper can observe orphaned
descendants while it lives. That alone gives a replacement runner no
equivalent view after a crash.

#### Investigation of runner loss

Distinguish a caller disconnecting, a coordinator dying and a runner dying.
Only the last takes away the process that would normally record the exit
status. On this host a mechanical stand-in printed a session identifier,
waited for a signal file, printed the same answer and exited with either
0 or 7. In four scope trials the runner was killed after the identifier
appeared and before the signal file was created. Each trial logged one
launch. The scope was still running with the same invocation identifier
after runner death. Output was captured in files owned by the attempt.

| Launch mechanism tested | What remained after the stand-in exited |
| --- | --- |
| Transient user scope around the stand-in | Both answers were available. The units were gone and neither exit status could be recovered from them. |
| Same scope with a small parent inside it | The parent waited for its child and atomically published the exit status. Both answers and both statuses were recoverable. |
| Transient user service retaining state after exit | In separate runs without a waiting runner, the user manager reported success with 0 and failure with 7. Both answers were available. |

A caller-only environment variable reached the scope and was absent in
the service under the tested settings. This matters when reproducing the
environment expected by locally installed harnesses. These trials used
ordinary local processes. They did not test a user manager restart,
machine failure, loss of the inner parent or interrupted storage writes.

#### Recovery boundary (Q290–292)

Use a runner outside one transient scope per worker attempt. Accept that
losing the runner can leave the exit unknown. The additional launcher
tested above could preserve more information in that case, but introduces
another process that can fail. The owner expects rare cases to justify
manual investigation. Offer the confirmed native session handle and
location of local output when known. A harness transcript may recover the
answer. Its availability, completeness and retention are uncertain. A
transcript alone cannot establish exit status or checkout availability.

Handle session interruptions, cancellation and process failures. Recover
what remains available after machine restart. Leave guarantees against
storage corruption, machine failure and a hostile host outside this design.
Prefer avoiding a second paid launch to automatic progress after an ambiguous
interruption. Keep useful evidence visible even when the outcome is uncertain.

#### Persistence and claims (Q293–296)

The Work store currently serializes an entire Work as a JSON snapshot in
a SQLite row. Saving compares both the previous revision and serialized
bytes. One worker's update can make another worker's copy stale. Retain
short transactions, project identity across checkouts, conditional claims,
conflict detection on repeated events and the tests for interrupted effects.
Give execution its own SQLite database in the existing ignored state area.
Keep prior Work data untouched. Do not interpret old obligations as queued
operations. Check for outstanding workers and leases during transition.

| Stored information | What must change together |
| --- | --- |
| Operation | Advance the operation's own decision state and publish newly requested actions in one transaction. |
| Conversation | Serialize requests to the same native context. Other conversations can progress independently. |
| Exchange | Associate the immutable request and subject with its conversation and preserve each subsequent attempt. |
| Attempt | Claim dispatch conditionally, identifying the runner and intended supervision scope. Attach observed session, output, termination and lease facts to that attempt. |

Use separate rows for independently changing attempts. Keep coordinating
decisions with the operation. Record a worker result even if the coordinator
has gone away. When incorporating a result, guard against applying it twice
or producing a duplicate follow-up. Keep transactions clear of external
processes and long file operations. Store large output in attempt-owned
files. A missing or truncated capture is a visible limit on recovery.

A durable claim means a runner has permission to try the action. It cannot
establish that the harness received it. A runner that fails the conditional
claim must never launch. A runner interrupted after committing its claim
may have launched. Reconcile available evidence before any retry. A stale
timestamp alone cannot transfer permission from a delayed runner. Ensure
an old runner can no longer launch before authorizing a replacement.

A local SQLite trial raced eight processes for a single ready row. The
winner appended a line to a file outside the transaction to stand in for
launch. A second set of trials interrupted the first process at different
points before allowing eight contenders to try the same action.

| Interruption | State seen by contenders | Total lines after contention |
| --- | --- | --- |
| None | Ready | 1 |
| Before the claim committed | Ready | 1 |
| After commit, before the append | Claimed | 0 |
| After the append, before recording completion | Claimed | 1 |

The last two cases were indistinguishable from the database alone. This
probe tested conditional claiming with a local file effect. It did not
exercise actual harness dispatch, cancellation racing with launch, delayed
runner reconciliation or duplicate initial requests from a caller.

Distinguish a repeated delivery of an identified request from another
intentional investigation with identical inputs. Reuse an existing request
identity on recovery. A newly submitted identical brief can legitimately
request an independent second opinion. Let callers discover recent operations
for the current session when the initial response containing an id was
lost. Show enough of the request, its target and its timing to distinguish
similar investigations. Start with discovery. Caller-supplied request keys
remain a possible addition for integrations that need reliable resubmission.

Retain completed execution information initially. Provide for explicit
maintenance and measure storage costs before selecting automatic retention
rules. Keep execution recovery independent of journal retention.

### Evidence to preserve during planning

Local Linux observations from Claude Code 2.1.347 and Codex CLI 0.179.0.
Recheck when relying on version-sensitive details. These probes examined harness
behaviour. They did not evaluate engineering quality on artificial assignments.

| Probe | Observation and limit |
| --- | --- |
| Invocation attribution | Claude Bash shared a session ID between parent and native child. Claude MCP also supplied a tool ID. Codex exposed shell and MCP call IDs. Nested launches could inherit unrelated parent identifiers. Redirected output lost printed receipts. |
| Transcript fidelity | The original Codex transcript retained MCP arguments and results missing from our full rendering. Client refusal could leave a transcript attempt without server execution. |
| Indexing | A prototype indexed roughly 102 MB of one real session with about 3.6 MB of offsets, kinds and IDs. It did less work than the Rust reader. Measure the actual representation before optimizing. |
| Continuation | Codex reused a reassigned path when resumed from a new directory without an explicit working root. With explicit environment reassignment both harnesses resumed in replacement checkouts, retained prior information and showed cache reads. Shared material alone did not reliably produce additional cache hits across different assignments. |
| Concurrency and interruption | On both harnesses one conversation continued while another worker ran. Killing Claude's process group left a command able to write later. Stopping a transient systemd user scope stopped the command in a separate trial. |
| Recovery | Two mechanical workers survived a killed coordinator. A partial waiter received one result. A replacement coordinator combined both results with one launch apiece. The separate claim trial covers interrupted local effects. Exercise lost runner identities and delivery failures in the implementation. |

After the concurrency trials, resumed the two interrupted native sessions
from new scratch directories. Both original harness processes had been
killed while a local command was running. Neither initial stream held a
final answer. The new requests asked for an earlier code word without
providing it or asking the worker to repeat the interrupted command.
Both harnesses returned the correct word under the original identity.
This was a new exchange in each session. It did not restart a suspended
process or prove what had happened to its command.

The Claude transcript acquired an interruption message reporting an unknown
tool outcome before the follow-up. The stand-in command had left its
completion file. A separate earlier trial with completed turns showed the
same Codex answer in multiple transcript event types. A transcript reader
needs to distinguish historical answers, harness-generated messages and
multiple representations of the same exchange. These observations cover
only the particular versions and sessions tested.

Two further mechanical probes on this host used a stand-in worker that
printed a final reply, spawned a child in a new Unix session and exited
successfully. Its user scope remained active. Stopping that scope prevented
the child's scheduled write. In a separate run a subreaper observed the
remaining child and waited until it had written and exited. Neither probe
tested recovery after runner death or work handed to an outside service.

### Planning as the discussion develops (Q281–285)

The owner used this evolving document to recover what we had discussed,
what we chose, what was already done and what still needed attention.
Those questions recur during the discussion itself. Waiting until the end
to assemble a plan would have left them to the conversation and memory.
The owner valued being able to change the shape of the explanation freely.
This is experience from one long discussion. A small decision can go
straight to its enduring home.

For the planning redesign, maintain the explanation while choices
are made. Group related decisions with their reasons, examples and open
questions. Mark a proposal as tentative wherever a reader might mistake
it for a choice. When ready to implement, read from the position of a
contributor who missed the discussion. Supply the missing order, concrete
work, verification and unresolved dependencies. Reuse the explanation
where possible so the writer need not reconstruct it and the owner need
not compare two independently maintained accounts.

Distinguish three uses of structure when deciding what to keep.

| Use | Example in the present implementation | What to examine |
| --- | --- | --- |
| Discover and relate documents | Plan directories identify milestones and slices. The harvested location changes how files are checked. | Which documents should be discoverable, editable and subject to current checks? |
| Address a particular item | A slug under Threads, Arguments, Criteria or Acceptance criteria can serve as a citation target within a plan. | Which references actually help a contributor follow an argument or locate a commitment? |
| Prompt consideration of a subject | The checker expects eighteen ordered headings in a milestone or standalone spec and five in a slice. | Does a reader or tool use the position or presence of this section? Would an example or a design question help the author more? |

The foundations milestone uses thread and argument citations in its
deliberation. This shows a use for addressable items without establishing
a need for the complete outline. Test readiness by having an independent
reader explain how to carry out the work and identify unresolved choices.
A complete list of headings cannot establish that the reasoning is sound.

Use writing guidance to keep a long document navigable. Consolidate
scattered conclusions by subject, resolve superseded wording and keep
open questions easy to locate. Offer outline examples. Move away from
mandatory section outlines while retaining useful navigation and references.

| Review perspective | Material | Question |
| --- | --- | --- |
| Outward, cold reader | Plan and project as a new implementer would find them | Can the reader act on the plan without reconstructing the conversation? |
| Inward, transcript reader | Plan and the discussion that produced it | Which decisions, qualifications, reasons or open questions were lost or overstated? |

Keep the cold reading independent of the discussion. A faithful plan can
still leave its implementer guessing. An actionable plan can implement
something the participants never agreed to.

One concrete consumer of a plan heading is the audit seed selector.
It reads citations under "What is already decided". Preserve the useful
selection behaviour or replace its input explicitly when relaxing outlines.

The existing checker still applies to the two plans being prepared.
Consider how much of this draft can become their actual text. Revisit
the outline in the later planning redesign unless its cost warrants
changing the agreed order of work.

### Method delivery and economy (Q209–214, Q218)

Give the managed introduction a short map of responsibilities, activities,
capabilities and the pinned command. Include the project introduction in the
root file. Remove mandatory orientation and session calls. Provide optional
environment diagnosis. Make machine notes discoverable even when an agent
incorrectly believes it knows the environment.

| Material | How to use it |
| --- | --- |
| Shared responsibilities | Establish what development must accomplish. |
| Methods | Require consultation for the activity. Exercise judgement over techniques and make binding responsibilities distinguishable. |
| References | Offer worked examples and deeper engineering guidance where useful. |
| Tool instructions | Explain invocation, results and recovery through help, schemas and diagnostics. |

Use the committed handbook for direct lookup of methods, references and
worker roles. Reserve CLI and MCP for operations. Make the actual assignment
available separately from the reusable role. Keep large
agent results recoverable across truncation. Give the requested information
first. Do not make an owner reconstruct instructions by simulating an operation.

Apply economy in order. Decide what knowledge earns maintenance. Select what
helps this reader now. Only then shorten expression, checking that the reader
can still distinguish the conditions, reasons and consequences. Restore headings,
lists, tables and worked examples where compression obscured a method. A longer
reference can reduce routine delivery cost while improving difficult cases.

#### Moving discovery into the root file (Q339–341)

The current installer and checker already agree on an exact managed prefix
and preserve project prose after it. This repository leaves that space
empty and delivers its repository guide and release routing through an
addition to session guidance. Removing the startup call without moving
that information would silently lose project requirements.

Keep the shared and project introductions distinct. Give
the introduction the shared responsibilities, a concise route from a task
to its method and the pinned command. Use the project section for purpose,
local entry points and conditions that a session must recognize before
selecting a method. Keep details specific to an activity or worker role
available when that method or assignment is assembled.

Aim for the introduction a new human contributor would also need.
Explain briefly why the methodology exists. A new session cannot reliably
reconstruct the project's knowledge, so contributors investigate before
acting, discuss consequential choices with the owner, preserve important
knowledge as it emerges, verify changes and seek independent scrutiny.
Show how to find help for each activity. Let projects introduce themselves
in their own words separately from this shared rationale.

Place information where the reader will first need it to choose an action.

| When the reader needs it | Where it belongs |
| --- | --- |
| On arrival, to recognize the work and discover capabilities | Root introduction |
| To decide how to conduct a substantive activity | Activity method |
| To investigate a technical difficulty in depth | Optional reference |
| To invoke a tool or interpret its response | Help, tool description or diagnostic |
| To understand a particular worker's remit | Assignment |
| To work with local machine conditions | Local document, discoverable from the introduction |

For example, contributors must recognize that publishing a new package
requires separate authorization before they decide to consult release
instructions. Details of the release procedure can wait until then.

Exercise the transition with an existing prefix and project prose, an
edited block and duplicate markers. The current setup path recognizes
only the exact current prefix. Preview replacement of a known old prefix
without rewriting project text. Surface uncertain ownership for inspection.
Check that moving this project's session addition keeps the guide,
release conditions and publication boundary discoverable on a fresh start.

#### Consulting methods during interleaved work (Q342)

Consult the method when undertaking a substantive activity. Exercise
judgement over the techniques it offers. Ordinary steps within the
activity can draw on the guidance already in context.

| Situation | How to proceed |
| --- | --- |
| Implementation reveals a decision worth preserving | Consult recording guidance if needed for the first time, then use both methods as work proceeds. |
| Several more decisions emerge while implementing | Reuse the guidance already understood. Changing files or activities does not itself call for another read. |
| Implementation reopens design after a long interruption | Revisit design guidance if its relevant considerations are no longer clear. |
| The project changed its instructions during the work | Check the changed guidance before relying on the earlier version. |

The useful question is whether the reader still has the relevant guidance
in context and can apply it. Avoid timers, consultation receipts and a
mechanical record of the agent's current activity.

#### Organizing methods around the contributor's purpose (Q343–346)

Use three groups for discovery. A primary method helps with an ordinary
development activity. A specialized method serves a more particular
undertaking such as revising project foundations or auditing the project.
Optional references offer depth on a subject such as testing architecture.
These groups need impose no particular source layout or order of work.

| Primary method | Question the contributor brings |
| --- | --- |
| Investigate | What do I need to understand, and how can I find out? |
| Design | What should we build or change, and how should it work? |
| Plan | How should we organize, communicate and carry out this work? |
| Implement | How can I realize the intended change and verify it? |
| Record | Which knowledge deserves preservation, and where? |
| Review | How can we independently examine the result? |

Investigation can end in an explanation for a prospective user, an
introduction for a new contributor or a diagnosis of a defect. It can
also inform a later decision. Starting one implies no commitment to a
change. Searching the record is one technique among others.

Retire bounded work as a distinct method. It gave smaller changes a way
around the cost of the general procedure. Its entry conditions sometimes
misjudged what a change needed. Teach proportionality within each method.
A one-line change to a public contract might warrant design discussion
while a large mechanical rename might need careful verification alone.

#### Planning how to carry out the work (Q346)

Decide how to execute a plan while writing it. A reader who missed the
discussion should understand which parts can proceed together, where
feedback is needed and what can safely land. Explain unusual choices
through the constraints of the work. For example, these two milestones
share a refactor branch because intermediate states can leave guidance
and execution inconsistent. Focused intermediate reviews can still catch
problems before the integrated result is ready for wider scrutiny.

| Where | Responsibility |
| --- | --- |
| Planning method | Help the writer choose an approach given dependencies, uncertainty and opportunities for independent verification. |
| Particular plan | Communicate the choices and reasons that a later implementer needs, including any project-specific limits. |
| Implementation method | Check the relevant assumptions against the actual tree. When a premise fails, identify affected decisions and revisit them while independent work proceeds. |
| Recording and review methods | Preserve knowledge as it emerges and examine the actual result in light of its intended purpose. |

Retire the separate plan execution method. Avoid copying a general
procedure into every plan. When ordinary implementation guidance suffices,
the plan can concentrate on the work itself. During migration distinguish
real dependencies from incidental prescriptions such as one branch per
slice, a fresh full search at each step or postponing recording until
the plan is removed.

#### Delivering and inspecting methods (Q347–350)

Give the main session a coherent method by default, including applicable
project additions. Describe circumstances and alternatives in the method.
When every technique reads as an order, delivering an irrelevant technique
can misdirect work. The previous approach tried to select precisely by
asking the agent to encode its circumstances in Work. This made the agent
describe a situation so that a mechanical selector could approximate a
judgement the agent was already equipped to make. Sending a second agent
to infer the same circumstances from the transcript would also add cost.

Make deeper material independently discoverable. Give the reader enough
information to decide which leads to follow. For example, in a design
method a visible section on implementation choices could offer these
illustrative routes.

| When this comes up | What the reference helps you do | Reference |
| --- | --- | --- |
| An operation combines decisions with processes or filesystem changes | Separate pure decisions from external actions and test transitions with constructed inputs | Implementation architecture |
| A test passes but might miss the defect it is meant to guard against | Choose a change that would violate the claim and check whether the test detects it | Targeted mutation testing |

Use the same explanations in discovery and at the point of use where
helpful. A passing mention of a title in unrelated prose can leave the
reader unaware that the reference addresses their problem.

Reserve most dynamic assembly for assignments. The driver knows the role,
subject, questions and available investigation material. Combine these
with shared worker guidance and project additions. A reader should be able
to inspect a role without launching a worker and recover a particular
delivered assignment from the journal.

Provide the complete assembled Markdown in the handbook with an index,
methods, references, role instructions and identifiable project additions.
Check that a human can see the whole method without reconstructing the
sequence of calls an agent might make.

#### Project customization (Q351–354)

Author project guidance in tracked Markdown files. Use the methodology
TOML manifest to declare the sources and where they participate. Preserve
authoring comments and reusable fragments. A contributor should be able
to see the assembled result in the generated handbook.

| Project intent | Mechanism | How a reader finds it |
| --- | --- | --- |
| Explain local verification requirements | Extend the implementation method | Appears with that method as project guidance |
| Ask a correctness reviewer to inspect an extra failure mode | Extend a named worker role | Appears in the handbook role and assignment |
| Examine a numerical method against local scientific constraints | Define a project reviewer | Discoverable alongside shared reviewers and independently assignable |
| Explain how the project evaluates a numerical approximation | Publish a project reference | Listed and retrievable alongside shared references |
| Guide contributors introducing a new numerical algorithm | Publish a specialized project method | Linked alongside shared methods in the generated catalog |

Extending a method helps a reader who has already chosen the activity.
A separately discoverable method serves a purpose the contributor can
recognize independently. Neither requires implementing a new orchestration.
Expose stable, discoverable identities for roles projects can address.

Allow projects to explain a different technique in their own guidance.
A shared recommendation can help the reader judge when the local approach
applies. There is little need to remove or patch shared paragraphs, which
would tie projects to internal wording and section order. Leave agreement
between recommendations to judgement. Check mechanically whether the
declared sources and targets exist and can be assembled.

#### Authoring and validation (Q355, Q357–358)

Qualify project methods and references with `project/`. Adding a shared
method in a later release should leave project lookups unambiguous. Show
both origins in one catalog for each kind.

Use common Markdown assembly for bundled and project sources. Move
substantial instructions out of Rust strings. Preserve `%%` authoring
comments in source files, including the project introduction. Omit
comments from assignments and the handbook. Exercise fragment expansion
and comments through both sources and keep examples inside code fences
unambiguous. The owner valued this facility in the earlier skill suite.

Check the full catalog, sources and extension targets against the tree
under examination, including staged versions. Report broken sources during
generation and checking. Never publish a method missing a declared addition
as complete. A failed assembly should leave the previous edition readable,
including the introduction and instructions for repairing the problem.

#### Generating the root introduction (Q356, Q359–362)

Generate and track the entire root AGENTS.md. This revises the earlier
idea of editing project prose directly after a managed prefix. Keep the
two introductions separately authored. Assemble in this order.

1. Shared rationale and responsibilities.
2. Project introduction from handbook-src/introduction.md under agent
   configuration. Use the same Markdown assembly, including fragments and
   source-only `%%` comments, as for the shared methodology.
3. All shared and project methods and references with short descriptions
   linked directly to the assembled documents.
4. Practical tool discovery and local configuration.

A new capability should be visible even when the reader never requests a
listing. Retain more specific leads inside relevant methods. The owner
expects little growth in methods. If references eventually dominate the
introduction, consider advertising broad reference categories there and
keeping the complete list available on demand. Check separately what
the harness actually loads.

Project prose is optional. Give adopters an obvious place to write it.
Propose creating the source during setup with a short authoring comment
and requiring its presence thereafter so accidental deletion is visible.
Allow empty and comment-only introductions. The current Markdown expansion
rejects empty results. Keep that diagnostic for methods and references.

Use ordinary index generation and check, including staged versions.
Preview setup's transfer of existing project prose before regenerating.
Exercise adding a project method only in the index while the working
tree has different content. A source comment alone should leave the
generated document unchanged. The history reader currently recognizes
the shared layout by the first line of the root file. Preserve recognition
of past layouts and avoid rewriting an old introduction using a later
binary's catalog.

#### Reading a method and exploring a result (Q363–366)

Present coherent Markdown. In a bounded response, put the completion
indicator at the end. When more remains, replace it with an actionable
continuation instruction. Keep precise positions and content identities
out of the ordinary prose. A missing ending suggests possible truncation.
Avoid asking a reader to verify byte counts or digests.

Ordinary Markdown files already provide uninterrupted reading. Apply
these transport considerations to dynamic results. There is no established
need for an external programming interface for methodology consumption. For large investigation results, present an overview
that helps the reader choose what to examine. Make details individually
accessible. Transport boundaries cannot determine relevance.

Reconsider the division between methods and references as each is
rewritten. For example, setup can help an adopter choose what to install
and how to verify it. A reference can walk through Cargo aliases, pinning
and checkout-specific build configuration.

#### Reading the assembled methodology without a build (Q367–371)

Before commit 25ec38900 this repository carried 37 Markdown files under
the installed skill and agent directories, totalling 913,757 bytes. The
design skill alone occupied 71,388 bytes. A contributor could inspect
those instructions in a checkout or on GitHub without running a tool.
With most selection left to readers, the assembled common methods and
project additions are again predictable from the tracked sources and
pinned distribution.

Generate and commit a handbook in every adopting project. Link directly
from the root catalogs to the assembled methods and references. Include
the reusable instructions for each worker role in the handbook. Keep the
actual assignments and exchanges in execution and the journal. Make a
fresh checkout with no usable build a test of discovery, including the
instructions for repairing the build.

Ordinary Markdown reading replaces static CLI and MCP lookup, listing,
preview and export proposals. Keep the executable for operations such
as generation, checking, investigation and dynamic worker dispatch.

| Question | Where to investigate |
| --- | --- |
| What methods were available in the committed project? | Read the handbook at that revision, including the project's additions. |
| What did an agent consult? | Inspect the native transcript if diagnosing a failure warrants it. A read may be missing or partial. |
| What was the worker actually asked to do? | Inspect the assignment preserved in the journal. |

The owner rarely needs to reconstruct individual consultations. Accept
the limits of transcript evidence. Do not instrument file reads or ask
agents to log them. Keep generated diffs local to changed documents.
Avoid timestamps and repeated global revision identifiers. Check additions,
changes and retired files against the selected tree. Keep prior editions
readable without regenerating them with today's executable.

#### Separating project sources from the handbook (Q372–375)

Keep two sibling directories under the agent configuration directory.
Use handbook-src for the project introduction, methodology.toml, Markdown
additions, specialized methods, references and fragments. Use handbook
for generated documents alone. Keep machine notes, local state and
historical evidence outside both. Explain the editable sources in the
authoring reference. Avoid repeating maintenance instructions in documents
that agents read in ordinary work.

Exercise duplicate identifiers, unknown and recursive fragments and unreadable
or ambiguous source declarations in setup and staged validation.

Allow ordinary relative Markdown navigation throughout the handbook
and root AGENTS.md. Verify destinations in each assembled document,
including in a staged tree. Exercise a project addition reused at different
depths. A navigation link helps a reader find material and carries no
claim that one decision depends on another.

Check project-specific knowledge references where they are authored.
Check the generated edition for currency and navigation. Avoid counting
each expansion as another independent citation or treating examples in
shared guidance as declarations about an adopting project. A broken
project citation in a reused fragment should lead back to that fragment.

Give a worker the complete reusable role instructions in the initial
prompt alongside the actual assignment. Use the same assembled text as
the handbook, including local additions. The worker needs this material
at launch. Supplying it directly saves a read and preserves the actual
instructions with the assignment. Compare the role portion of a captured
prompt with the generated document for the same inputs. Verify that
assignment-specific material stays out of the committed handbook.

#### Reconciling the model and handbook (Q602–606)

**One edition from one selection of inputs**

Keep the current crate boundaries. The documentation model already reads
documents from disk and memory. It can describe a malformed project.
Methodology can assemble a handbook without understanding a design entry.
Today both setup and checking use the introduction function, but the
checker reads the project additions separately. The working and Git tree
readers each know about the one TOML file. Adding more paths in each reader
would make a staged source easy to miss.

| Component | Input and resulting knowledge |
| --- | --- |
| model | Identify paths by their role in the selected layout. Expose authored documents, other input files, generated destinations and read failures from the chosen tree. |
| methodology | Take the bundled sources, command and project sources as values. Return a complete edition or located problems. Keep assembly independent of filesystem reads. |
| check | Compare the expected edition with the selected tree. Check destinations and navigation. Prepare changes through the shared generated file machinery. |
| create | Preview adoption or upgrade, including where existing prose will go. Assemble over the proposed source files before applying changes. |
| orchestration | Combine a selected reusable role with the dynamic assignment. Preserve what was delivered. |

Use the same path classification for working files, Git blobs and small
in-memory projects. Avoid adding a dependency from model on methodology.
A generated document can exist on disk even when no current source claims
it. Classify the generated directory by location before assembly so that
retired outputs and a failed assembly cannot feed prose back into the
project's record. Keep the project's authored Markdown in the record.
For example, one citation in a fragment included in three methods gives
one source location for repair and three places to check navigation.

**Compare the complete set**

The current generated list shared by index, staged index and automatic
repair supplies pairs of paths and desired text. A list of desired writes
alone cannot express retirement. Compute a difference including missing,
changed, retired and conflicting paths. Validate the entire edition and
destinations before writing. Retain the existing distinction between
refusal before writes and an I/O failure partway through publication.

For example, rename a project method only in the Git index. Leave unstaged
edits in the old generated file. Staged generation should update its catalog,
add the new destination and retire the staged copy of the old one while
leaving the edits on disk alone. After adoption, the whole handbook directory
belongs to the generator. Retire obsolete files there by location alone,
including a regular file without a generated notice. Reject competing
claims to destinations, such as an extension output in the handbook.
Keep migration of an existing root introduction an explicit setup operation.

**Which edition applies?**

| Question | Source |
| --- | --- |
| Is the current installation up to date? | The invoking distribution's bundled sources and the selected project's inputs. |
| Does staged generation see the right project? | Read all project inputs and existing outputs from the index. |
| What did an earlier commit contain? | Its recorded edition. Avoid asserting currency against the current bundle. |
| What should a reviewer of that commit receive? | Its committed reusable brief plus the invoking executable's current assignment and execution protocol. |

The last case makes the distinction concrete. Change a shared reviewer
between A and B. Use B's executable to review A, then ask that reviewer
to reassess B. Check the original brief, the changed brief and the new
assignment independently. Keep protocol instructions out of reusable
prose where a future change in transport could invalidate them. If a
role is missing or unreadable, explain the gap before dispatch and offer
an explicit alternative. Avoid silently substituting another edition.

There is a further distinction when developing knowledge-architect itself.
The executable is built from the checkout. Its bundled Markdown can differ
from the staged edition of our own distribution. The existing build origin
check establishes only a location. Treat the running bundle as the tool
input and verify publication from a clean
checkout of the resulting commit. Exercise an unstaged edit to a bundled
method separately from an unstaged edit to an adopter's project addition.

#### Recognizing adoption without reading a notice (Q607)

The root AGENTS.md sits outside the owned handbook directory. Today the
history reader distinguishes shared instructions from earlier layouts by
the first line of AGENTS.md. A project can already have its own file at
that path. Keep the old test for the old layout alone.

Use an explicit handbook layout declaration in the project manifest.
It identifies the format and grants the generator the root destination
alongside the dedicated directory. During adoption preview any transfer
of existing prose and conflicts in that directory before taking ownership.
Thereafter missing sources or outputs are diagnosable even if both the
introduction source and the generated file disappear. Inferring adoption
from those files alone would lose that distinction. Explain ownership in
setup, authoring guidance and repair diagnostics. Keep the generated
introduction and worker texts free of file management notices by default.
The owner is open to a short hint if it proves useful. Ownership never
depends on such a hint.

#### Reading project knowledge during change (Q608–610)

**Represent observations before depending on them**

A model can faithfully describe conflicting definitions. It should be
hard to accidentally use one of those definitions as the unique meaning
of an identifier. A different problem arises when an entry is identifiable
but its applicability cannot be read. Its text can still help a reader.

| What the caller needs | What can establish it | What remains open |
| --- | --- | --- |
| The observed sites for a name | The entity inventory retains the sites it found. | Missing inputs and ambiguous definitions. |
| A unique entry in a structurally checked tree | The existing manifest, tree and definition checks succeeded. | Whether its scope and references are well formed. |
| The scope or direct premises an author declared | The relevant typed reader succeeded. | Whether the scope is appropriate or the dependency is true. |
| A conclusion for this change | Examine the argument, circumstances and contrary evidence. | State the remaining uncertainty where consequential. |

In an isolated Git index, two assumptions with the same identifier gave
definition findings at both sites and stopped the next phase. Giving the
second a distinct identifier exposed its invalid component in the scope
list. Preserve that order for checking. This exercise concerned the staged
checker. It establishes nothing about coverage of every query.

Today the foundation check builds anchors and entities and returns unit
on success. Some callers construct them again. The generic records listing
uses the first site per identity. An exploratory listing, such as issues,
can call it without the foundation check. Preserve useful exploration
during edits. For affected queries expose ambiguity with its sites when
it matters and avoid making a global check a condition of looking around.

The owner expects inconsistencies to be infrequent and generally easy to
fix. Limit improvements to affected queries where ambiguity matters.

Return a view from the successful structural check. Keep its
indexes with the model and manifest they describe. Accept that view in
operations that need the guarantee, starting with one real caller. Avoid
a second parsed project, an unrestricted constructor for the guarantee
or a requirement to migrate every query at once. Check whether an extension
can change the inputs after the view is built.

**Typed readings and small projects**

Use Stage I's foundation entries as an example. Keep the original record
accessible alongside a typed reading or located problems. For optional
reliance distinguish no declaration, a readable declaration and a broken
one. Treat an absent list as no assertion about dependencies. Add typed
access where the revised checks or exploration actually use the distinction.
Custom registers can still use the common record representation.

Extend the existing test project helper to express the cases needed by
these readers. Derive expected identities, locations and links from the
fixture declarations independently of the production indexes. Allow raw
source for malformed examples. Compare selected in-memory cases with real
Git trees, including staged variants. Keep the broader validator and public
construction interface deferred as in the earlier oracle investigation.

**Composing small fixtures (Q611–612)**

The owner suggested combining cases to test interactions. A checked-in
example already makes a single project easy to inspect. Composition earns
its keep where the same change can be applied alone and alongside several
others, especially when sharing a document or changing what a name resolves
to. Keep representative projects on disk for realistic layouts and Git
behaviour.

In a temporary Rust probe, adapt the test helper's imports to the built
model library and supply ordinary functions taking a mutable Project.
Each adds its declarations to one project with parser and compiler
components. Observe through the existing Markdown reader after all
contributions. Nine combinations gave the expected counts of definition
sites, duplicate findings and resolved edges where definitions were unique.

| Contributions | Observation |
| --- | --- |
| Parser syntax rules and a parser decision citing them | Two sites and one resolved edge. |
| A separate formatting decision in the same design document | One site alone. Combined in either order, three sites and the original edge. |
| A competing definition of the parser decision | One site alone. Combined with syntax, three sites and two duplicate findings. |
| A compiler decision citing the parser rules | No resolved edge alone. Combined with syntax in either order, two edges, even though the decisions use the same local id in different components. |

The probe used one manifest and checked the entity inventory and edges.
It did not check complete projects, merge manifests or test filesystem
conflicts. Preserve the useful comparisons as tests when changing those
readers. Assert the actual targets independently as well as counts.

Start by composing contributions before rendering. Give them a common
layout, pass in names when useful and allow one contribution to cite a
definition another supplies. Preserve conflicting declarations for the
reader to diagnose. For a test of duplicate definitions, inspect both
sites before asking for a unique entry. Two complete files claiming one
path need an explicit choice of contents. Avoid inventing merge rules
for finished Markdown, manifests, line numbers or derived indexes.

Use this as a worked example in the testing reference. Show how to vary
one input while predicting which results should stay the same, which
should change and which comparisons depend on source order. The examples
illustrate metamorphic testing without requiring a particular framework.

**Retiring a register without losing its callers (Q613–614)**

The current citation recognizer returns no candidate for many unknown
kinds. In a temporary index, a missing rejected alternative in the
assumptions home produced one finding. Replacing just the kind with an
unknown name reduced recognized references by one and the staged check
passed. This simulates the recognition risk. It did not run a modified
checker with a register removed.

Inventory callers while the old definitions are readable. In the new
layout recognize the old rejected and tripwire reference spellings
explicitly and report them with advice to reconsider the purpose of the
reference. Keep them out of active discovery and new project scaffolding.
Use the existing treatment of retired harness references as a precedent.
Keep ordinary unrelated text and historical evidence distinguishable.

Coordinate retirement with the tip checker's examination of earlier
commits. A single branch will contain both registers for much of the
migration. The earlier recommendation to reorder the goal heading change
addresses only that change. Moving semantic migration of hundreds of
alternatives to the first commit conflicts with review by subject.

#### A migration window for adopters (Q614–618)

Provide temporary compatibility in the next release for selected older
shapes. Start from the cost of the adopter's decisions. A change that
requires reconsidering the grounds for hundreds of choices can dominate
a release upgrade. Keeping every earlier spelling readable indefinitely
would also burden each subsequent redesign.

**A consumer inventory**

A read-only survey of Thaum's main checkout found a 0.12.0 pin and an
embedded CLI with a rules extension. Counts below are textual leads from
its declared component homes, the rules location and, for issues, the
agent configuration location. These are counts of headings with slugs
and issue kind lines. No upgrade or extension build was attempted.

| Observed form | Scale | Proposed handling |
| --- | ---: | --- |
| Level-two goals | 13 | Move headings and check subordinate structure at upgrade. |
| Principles using Constrains | 15 | Review the scope while moving to Applies to. Create the assumptions home. |
| Rejected alternatives | 231 | Keep readable during migration by subject. |
| Tripwires | 81 | Keep readable including the rules location's explicit opt-in. |
| Issues marked todo, deferred or design | 94, 64 and 8 | Preserve old intent while allowing new issues in the new form. |

Of the tripwires, 38 are under rules and 37 under the engine. The rules
home describes reconsidering interpretations when an external specification
changes. A reminder tied to that event may belong beside a particular
interpretation or in the project's rule update method. Merely moving all
entries to component design would miss the location's purpose.

Instruction references pose a separate problem. A text scan of tracked
Markdown and Rust outside the Claude configuration, plans, rules archives
and surveys and the rules-corpus test projects found 381 backticked
occurrences of 73 distinct skill, agent or primer spellings. These include
examples and potential repetitions. A project-defined rule adoption skill
alone accounts for 37 occurrences. Removing a reference may remove a useful
instruction. Group by target to investigate intent and then examine the
uses. A spelling match cannot establish an appropriate replacement.

**Release boundary**

Use a single legacy flag in the manifest, off for new projects.
Read it from the selected tree. Keep it independent of the handbook
layout and checker version. Publish a list of supported forms and what
remains for the adopter. Reconsider removal after upgrading knowledge-architect and Thaum.
Leave the date open. Avoid a general registry of past product versions.

- Keep old rejected and tripwire definitions and references resolvable.
  Permit homes to disappear individually as they are emptied. Diagnose
  dangling references and retain duplicate detection. Reconcile explicit
  location declarations before disabling compatibility. Keep the retired
  registers out of ordinary scaffolding and recommended new work.
- Accept both issue forms during the window. Recognize an old Summary and
  Details body separately from a new introduction. An invalid new entry
  should not pass merely because legacy handling is enabled. Keep the
  old kinds distinguishable without guessing their new meanings.
- Provide an inventory of remaining old forms with locations and run the
  normal checks with compatibility disabled before finishing. Exercise
  both the migration and the final clean tree. Inspect the first parent
  of the transition for message citations. The tip checker reads each
  commit's declaration rather than applying the tip's flag to the range.
- Accept old instruction citations temporarily and report their original
  spellings and sites in the inventory as unresolved migration work. Give
  them no authority as live dependencies on the retired installation.
  Avoid restoring skill installation or relaxing ordinary citation checks.

Changing a pin alone cannot upgrade an embedded Rust client, its extension
or the project's local methods. Check those interfaces separately. Rehearse
a project with an additional register location and an old plan before
promising an upgrade path. The historical reader for a tree predating the
option also needs a deliberate test. Keep the bounded history exception
available if preserving all intermediate formats proves disproportionate.

#### Crossing the migration boundary (Q619–622)

**Which tree supplies the rules?**

The current history command judges each commit using the invoking checker.
For a message it can also read the first parent at reference depth. It
keeps reference failures common to both readings by source position.
A parent refused at manifest resolution cannot supply that evidence.
An unknown spelling silently ignored on one side could also conceal a
broken reference. Exercise references that resolve on one side only and
references that fail on both sides. Check lints separately.

| Tree | What to exercise |
| --- | --- |
| Parent before upgrade | Read the prior layout for references to entries removed in the upgrade. No live adoption inferred from historical files. |
| First retained upgrade commit | Opt into compatibility. Make required structural edits together, including the goal level, scope label and missing homes where applicable. Keep old identities for subsequent reconsideration. |
| During migration | Use the new forms for new work. Exercise a mix of old and new issues and references alongside converted plans in a working tree, a different index and earlier commits. |
| Last transition | Remove the option. Check that the parent still resolves a message naming a just-removed record. A stale reference in current prose must fail. |

Distinguish the old installed Claude suite, the current managed introduction
and the generated handbook. In our own branch, enabling legacy records
must be possible before the handbook is ready. During implementation
keep the current introduction usable through the earlier phases. Switch
ownership in the commit installing the handbook, with the new manifest
declaration. For adopters upgrading after release, supply the handbook
during upgrade. Historical support for the older entry layouts does not
require shipping the old methods.

**Moving existing plans at upgrade (Q619–620)**

Retire the old Rust plan representation. The compatibility flag does
not extend it. Preserve the material a contributor may still need without
maintaining mechanical navigation inside the old documents. The number
of citations overstates the migration cost. A text scan in Thaum found
538 thread and argument occurrences in non-harvested plan documents.
Their contents can remain together as earlier supporting material.

Include a short procedure in the release changelog.

1. Before upgrading, list active plans and find references from outside
   each one. Include slices, named items, path references, roadmap links
   and manifest paths such as extension exclusions. Keep a copy of the
   old index until the inventory is understood.
2. For a continuing plan, create its directory directly under docs/plans.
   Move the previous plan directory intact under material/previous/ where
   keeping it helps. Take the milestone as a unit, including its slices.
   Keep the existing name where unambiguous. Remove obsolete container
   indexes and directories once their contents are accounted for.
3. Give the plan a short current README with its title, purpose, progress,
   remaining work and a link to the earlier material. Identify any parts
   still guiding implementation and superseded instructions that might
   mislead a reader. Bring forward knowledge that needs ongoing checking.
   Let Git retain plans whose purpose has ended.
4. Update continuing callers. Where the whole plan suffices, point there.
   Where a specific commitment matters, bring it into a maintained section
   and cite that item. Regenerate the index and check the result. Inspect
   extension inputs separately when a moved directory had special handling.

A temporary copy exercise used the history commands and project foundations
milestones here and four plans in Thaum, including a standalone spec.
All 59 tracked files within those six directories survived byte for byte
under material/previous/. Each new README received the old title and a
relative link. This exercised file placement alone. No new reader exists
yet. The exercise established neither the continuing meaning of a plan
nor the validity of links from outside it.

Use a single plan identity and allow explicit heading identities unique
within that plan across its authored documents. Use the spellings
`plan@plans@worker-execution` and `item@worker-execution@delivery-order`
in a test project. Keep ordinary headings unrestricted. Follow the
existing anchor collision rule. Check for collisions with custom register
names. Files under material/ contribute no definitions and need no repair
of internal references. Exercise a link into material and a duplicate
slug there alongside a maintained item.

Apply this distinction to our own transition. The two plans driving this
refactor must remain usable as current instructions when the reader
switches. Retain their live content, update active references and move
supporting evidence separately. The unrelated history commands plan is
a better example of the short migration above. Test that the new reader
can find what remains to implement without reconstructing the earlier work.

**When the plan reader changes (proposal)**

Try placing the new reader and migration of current plans in the first
retained structural change alongside the goal heading migration. This
ordering concerns the history presented for integration. It need not
delay trying lighter methods. Check the effect on old queries, generated
indexes and the audit seed selector before discarding their inputs.
Avoid making the first transition's commit message depend on resolving
a retired plan item from its parent. Test that a parent with old plans
can still supply unrelated references. Where this proves disproportionately
expensive, revisit the history requirement before building a second reader.

**Migration inventory**

Provide a read-only `klarch migration` command using the same typed observations as checking.
Group by migration subject, then by location. For instruction references,
group repeated occurrences by old target with access to each site.
Explain what still uses compatibility and why. Include explicit manifest
opt-ins to retiring registers even if the corresponding homes are empty.
Avoid treating gaps in the scan as zero results. Running the ordinary
checker with the option removed establishes readiness to leave the window.
The inventory need not decide what to preserve or maintain a ledger of
work done. Exercise it with a staged tree that has already removed a
legacy home still visible in the checkout.

### Investigation (Q376–379)

Investigate relevant project knowledge sufficiently before relying on a
decision. Choose techniques according to the question. No particular form
of record search applies to every investigation. A defect report may
first need reproduction. An explanation for a prospective user may be
complete without any proposed change.

These purposes can overlap and change as the investigator learns.

| Purpose | Question | Example |
| --- | --- | --- |
| Understanding | How does this work? | Trace citation resolution. |
| Diagnosis | Why did this happen? | Explain why an apparently valid citation fails. |
| Grounding | What knowledge should inform a decision? | Find commitments constraining a change to the checker. |
| Impact analysis | What else could this affect? | Locate consumers of a representation. |
| Verification | Is a particular claim justified? | Check whether a documented limitation still exists. |
| Exploration | What possibilities have we overlooked? | Examine alternative representations. |

Organize guidance around four recurring questions. Use them to help a
reader pursue the investigation without requiring a written response.

- **What would we like to establish?** Identify the uncertainty and how
  resolving it could affect the work. Refine an imprecise question as
  evidence emerges.
- **Where could the relevant knowledge reside?** Consult goals and
  assumptions for intended uses and conditions, principles for criteria,
  decisions and rejected alternatives for reasoning. Check actual behaviour
  in code and experiments, and expectations in tests. Follow issues for
  limitations and history for earlier circumstances. External sources and
  contributors may hold facts the tree cannot supply.
- **What could change our understanding?** Look for contrary evidence,
  explanations with different consequences and effects beyond the initial
  scope. Seek an observation that distinguishes plausible explanations.
- **Have we established enough?** Identify what remains uncertain and
  which conclusions depend on it. Keep those limits visible in the answer.

| Reason to extend an investigation | How to judge the next step |
| --- | --- |
| Uncertainty | Would resolving a remaining doubt change the answer or repair? |
| Consequences | Could a plausible mistake silently invalidate many records or break a distant caller? |
| Opportunity | Would a modest additional check during costly exploration establish something valuable for future work? |

Stop when further work is unlikely to change the decision, support a
needed claim or produce knowledge worth its cost. Bound the investigation
itself. Preserve useful findings already obtained even if they reach
beyond its initial purpose.

The current record search selects from seeds, neighbours, attached entries
and scope rules, then partitions the selection and checks reports. A report
for every selected entry establishes neither that every relevant entry
was selected nor that its implications were understood. Preserve the
ability to distribute examination of a whole declared corpus. Distinguish
the scope requested, the material assigned and what was reported.

#### Exploring and examining the record (Q380–384)

| | Exploratory search | Systematic examination |
| --- | --- | --- |
| Purpose | Discover relevant knowledge | Examine a specified body of knowledge |
| Selection | Follow promising leads and contrary evidence | Establish the corpus explicitly |
| Possible division | Questions, perspectives or promising areas of a corpus | Groups of entries or questions to check across the corpus |
| Return | Findings and remaining uncertainty | Findings and an account of coverage |
| Risk to manage | Missing a consequential connection | Spending attention on irrelevant material |

Either approach can be used by a contributor working alone. When delegating
an ordinary investigation, prefer exploratory search. For example, ask
one investigator how a generated handbook would interact with document
checking and another what could go wrong during upgrades. Let them choose
where to read, including code, history and records outside the initial
leads. No mandatory independent review of a seed list precedes this work.

Use systematic examination when the question calls for coverage. Revisiting
every goal during the foundations redesign is one example. Keep selection
and partitioning useful independently of dispatch. Support an entire
register, a component or subject and the complete design record. Make
the scope clear when a project has custom registers.

Separate findings from accounting for coverage. A worker can report three
findings from forty entries without writing thirty-seven negative verdicts.
Show which assignments returned, what was incomplete and any gaps the
workers identified. A returned report alone cannot establish that every
entry was understood. Where the requested product is an individual
classification for each entry, a purpose-specific operation can check
a structured artifact against the selected entries.

Retire the current seeded expansion policy and mandatory verdicts.
Keep useful operations such as finding both incoming and outgoing citations,
listing candidate entries and grouping related material for reading. A
citation can lead to relevant knowledge in either direction. A fixed hop
count cannot establish where relevance ends. Separate corpus membership
from helpful reading context. Revisit retrieval algorithms with the later
work on semantic relationships.

#### Delegating an investigation (Q385–389)

Offer one or several investigator briefs for ordinary exploration. The
main session can ask about a suspected regression, a project decision
or external tooling. Supply the question and useful initial leads.
Return the individual reports to the main session for synthesis. Avoid
requiring another paid worker to aggregate them.

Keep listing, showing, textual search, citation navigation, selection and
partitioning available independently of worker launches. A partition
gives an investigator a focus. The question determines the coverage
needed. Keep three decisions separate.

| Decision | Example |
| --- | --- |
| Where to concentrate attention | Divide a large design register by component and then by subject. |
| What must be established | Find likely instances of an obsolete assumption, or assess every entry for a migration. |
| Where to seek evidence | Follow relevant leads into code, other components, history and related records. |

An investigator looking for likely instances can sample a partition,
skip unpromising entries and follow a citation into a neighbouring
partition. An investigator asked to assess every entry must address
that scope or report gaps and can still follow the same citation.
Overlapping investigations can be useful. Neither assigning a partition
nor collecting its report establishes exhaustive reading.

Prepare a proposed distribution mechanically before paid dispatch.
Expose scope, assignment sizes and worker count for inspection. Allow
callers to bound the number of workers without a mandatory confirmation
round. The total requested and the number running concurrently answer
different questions. Keep related material together where practical.
Supply enough identifying information for workers to retrieve context
as needed. Preserve broad access to foundations. Avoid automatically
copying every neighbour into every assignment.

Retire the custom register rule `search-whole-for` with the old selection
policy. Move the reason to examine a particular register and the conditions
that call for it into project guidance. Account for existing declarations
during migration so the project can preserve the intent. Add named
collections only if actual use warrants them.

#### Preparing assignments for one investigation operation (Q390–393)

Use one orchestration for exploratory search and systematic examination.
Express the difference in the briefs. Accept ordinary text, references to
existing documents such as a working design and supplementary material
prepared by the main session. A question with no selected corpus should
reach an investigator without requiring a worklist.

| Preparation | Example |
| --- | --- |
| Independent briefs | Examine competing explanations for a regression. |
| Shared question with different perspectives | Consider usability, architecture and migration. |
| Shared question with partitions | Look for obsolete assumptions across components. |
| Explicit coverage request | Reconsider every goal against the proposed classification. |

For a partition, provide navigable scratch files. An assignment can point
to an inventory of subjects, titles, identifiers and locations and a
searchable collection of selected entries. Let the investigator decide
how to read them and where else to look. Keep the question and the route
to these materials clear in the initial prompt. Avoid filling context
with the entire partition before the investigator can make that choice.

Use ordinary reports by default. Defer a general mechanism for declaring
classification schemes and report validators. A concrete operation that
uses structured results can supply its own format and validator. Earlier
examples of checked classification files illustrate that capability.
They impose no file contract on ordinary investigations.

### Design discussion and owner participation (Q394–398)

Help participants understand the problem, discover solutions, choose a
direction for reasons they can examine, understand the implementation
and acquire knowledge useful beyond this decision. What the owner learns
through participation matters even when the technically preferable choice
is clear. The depth depends on the application, as illustrated in Q101–102.

Judge involvement for the decision at hand throughout the undertaking.
An extensive refactor can follow an understood design. A small repair can
expose a consequential choice. Use these distinctions to decide how to
respond without asking for a classification of every implementation detail.

| Situation | Response |
| --- | --- |
| The choice belongs to the owner | Obtain a decision or explicit delegation where appropriate. |
| Participation could materially improve understanding or direction | Discuss while the owner can still shape the alternatives. |
| The agent has discretion and the choice matters to the owner's understanding | Decide and explain the reasons and consequences. |
| Routine implementation detail | Exercise discretion. |

Ask what changes for users and future contributors. Look for lasting
commitments, new concepts or representations, redistribution of component
responsibilities and material effects on performance, reliability,
correctness or verification. Would the owner expect to understand this
part of the project? What opportunity to influence it would be lost by
waiting until implementation was complete? Learn those expectations from
the owner and the project record.

When reconsidering an earlier choice, recover what the owner wanted,
which decisions they reserved and which commitments others now depend on.
Preserve those constraints. Prior approval alone neither reserves future
decisions nor counts against a better alternative. Compare the designs
under the same conditions, then assess the risks, costs and timing of a
transition. Reconsider the involvement needed in light of the consequences
today. A change can warrant discussion even where the agent has authority
to make it.

#### Techniques for advancing a discussion (Q399–403)

Give a short account of how to conduct and maintain a discussion, then
offer techniques participants can draw on as useful. Teach concept
discovery and the generation of alternatives in the method itself. Give
the reader a way to try each and a small example before offering a
reference with further worked cases.

**Understand the proposal.** Separate the intention (what someone wants
to achieve), a preference (what they independently value) and a premise
(what they expect to be true). Ask what would still matter if the suggested
implementation were unnecessary. Check technical premises. A preference
can settle a choice without establishing a technical fact.

**Elicit knowledge participants take for granted.** Walk through an
ordinary use or failure concretely enough that the owner can correct it.
Ask who notices, what they lose, what they tried before and what makes
this project different. For example, asking what happens on the next
lease of a slot exposes the need to keep its build cache across workers.

**Find distinctions that help participants understand each other.** When
a word needs repeated qualifications, compare two cases where the same
argument leads to different conclusions. Name what varies, define it in
terms both participants can apply and try a case where the distinction
changes a decision. A worker can give up its lease while the slot persists.
The distinction tells us which lifetime should govern cleanup.

The owner found named discussion subjects useful for following a long
exchange. Confusion arose when unlike things were named and listed as
peers. A heading can help someone return to a subject. A question number
can identify which proposal an answer addresses. A concept earns a name
when it helps people reason about this case or another. Use each where
helpful. Avoid requiring a slug, status or new concept for every proposal.
Compare like things in a table and explain connections between unlike
things in prose or a diagram.

**Generate alternatives.** Try separating responsibilities that change
independently, changing who performs an operation, moving it to another
time or removing a requirement to see what would break. For example,
once methods vary mainly with the project revision, assembling them at
generation time makes them available even if the build fails. Compare
plausible alternatives under the same conditions. Explain what favours
the strongest rival and what could change the recommendation. Avoid
quotas and invented competitors.

**Notice candidate principles while the reasoning is available.** Try
the argument behind a choice in another situation. Seek a case where
following it would lead astray. If it generalizes, explain when it helps,
how to apply it and where its limits lie. Otherwise keep a useful local
premise with the decision or leave an unresolved observation tentative.

#### Exploring implementation architecture (Q404–408)

Move between intended behaviour and implementation architecture as the
discussion develops. A constraint discovered while designing an interface
can suggest a better capability for the user. For example, generating the
handbook before consultation lets a contributor read it while repairing a
broken build.

**Walk through a representative operation.** Follow a concrete request
from its origin. At each step ask what information is available, who
decides, what happens outside the program and what the caller learns.
Vary the example where the answer could change. If a coordinator stops
after launching a worker, how can its replacement tell whether another
launch would duplicate work? Apply the same technique to a methodology
or document format. Follow a new contributor from the root instructions
to a specific project method and try again with no executable.

**Design the representations.** Identify distinctions the operation needs
and combinations that make no sense. Prevent inconsistent states through
types where practical. Decide what to validate at runtime and how to
represent uncertainty. An unknown command outcome must remain expressible
even when the conversation resumes successfully.

**Locate responsibilities and interfaces.** Ask what each component
must know, what it offers and what should change independently. Consider
whether a contributor can investigate the knowledge about one subject
without reconstructing several unrelated subjects.

**Separate decisions from interactions with the environment.** Introduce
the following concepts in the method itself. Give fuller examples,
composition techniques, tradeoffs and difficult cases in an implementation
architecture reference. These are design perspectives independent of crate
boundaries.

| Concept | Question |
| --- | --- |
| Model | What data do we operate on and what keeps it consistent? |
| Input | What operation or intention is expressed, independently of how it arrived? |
| Logic | How can small pure operations compose to determine the outcome? |
| Render | How do we communicate or materialize that outcome? |

For external effects, consider representing the current state and the
requested action as data. A backend performs the action and returns an
event. Exercise the transition with constructed events before testing
the backend against its environment.

**Design how to establish correctness.** Ask which mistakes a test must
distinguish and what infrastructure would let it do so reliably. If
testing recovery requires paid workers and a precisely timed interruption,
try separating the decision to launch from the launch itself. Test the
real interruption separately where process behaviour matters.

Imagine two competent implementers following the design independently.
Where could their results differ in a way that matters to this project
or its owners? Examine those choices before delegation. Leave ordinary
implementation freedom where the difference has no material consequence.
A diagnostic can be incidental in one tool and a consequential user
interface in another.

#### Keeping a discussion coherent and recognizing convergence (Q409–413)

Maintain a shared explanation of the current proposal, reasons, alternatives,
dependencies, open questions and consequential uncertainties. A short
conversation may suffice. For substantial discussions, revise the working
document as understanding changes. Incorporate corrections where readers
will use them. The transcript preserves the course of the exchange.

Occasionally reconsider the emerging design as a whole. Ask which earlier
choices have lost their justification, which responsibilities now overlap
and whether the combination has become harder to explain than the problem
warrants. For example, once contributors could judge the applicability
of complete methods, the case for assembling guidance at every consultation
weakened. This reopened how the entire methodology should be delivered.

A premortem can help with consequential choices, costly transitions and
failures that might remain hidden. Imagine faithful implementation followed
by disappointing results. What could explain them?

| Concern | Useful response |
| --- | --- |
| The implementation could depart from the design | Choose a check that detects the mistake. |
| A technical premise could be false | Seek a discriminating observation or experiment. |
| The design could serve the wrong need | Revisit the intended use with the owner. |
| The method could disappoint in practice | Identify what experience would justify reconsideration. |
| A failure arises outside intended conditions | Examine whether accommodating that case is worthwhile. |

Use the technique where it helps. Preserve material findings without
requiring an inventory of imagined failures. For example, a perfectly
implemented obligation system can still impose excessive paperwork.

Judge convergence against the next meaningful undertaking. Can a
contributor responsibly proceed, knowing which questions remain open
and what depends on them? A settled architecture can support a first
implementation step while later design questions await an experiment.
A discussion can also end with a decision to retain current behaviour,
a knowledge correction, a parked idea or a question awaiting the owner.

When a material premise or reason changes, revisit the affected choices
and their consequences. Later decisions can make an earlier one redundant
even if all original facts remain true. Keep independent work moving.

### Planning around the work (Q414–417)

Ask what would be difficult, unreliable or unnecessarily expensive
without a plan. The same session may benefit from one even when it will
start implementing immediately. A substantial discussion can also end
with a correction to durable knowledge and no implementation plan.

| Purpose | What the plan helps a contributor do |
| --- | --- |
| Communication | Understand the intended change and why it matters. |
| Coordination | See dependencies, parallel opportunities and how to integrate the work. |
| Continuity | Resume or delegate work without reconstructing the discussion. |
| Evaluation | Determine whether the result serves the intended purpose. |

Develop the working explanation into the plan. Consolidate the reasoning,
retain consequential qualifications and add what a contributor needs to
carry out and verify the work. A plan can develop unevenly. An experiment
may determine how later parts should be built. Keep the dependency visible
without inventing a sequence of branches, steps or commits in advance.

Use one mechanically recognized kind of plan with flexible subdivisions.
Retire the distinction between standalone specifications and milestones.
A milestone or slice can still be useful for explaining the work. Neither
needs to predict how it will be divided across branches or reviews.
Keep enough structure to discover a plan and navigate its contents.
The existing checker continues to govern the two plans being prepared
until the implementation changes it.

Allow supplementary material in whatever form helps the work. For example,
a raw survey can preserve costly observations while their implications
are still being examined. Later contributors can recover the source
material and judge what belongs in a maintained account. Preparing that
account can itself be substantial work. Keeping the survey with the plan
does not establish its claims or require immediate conversion. The design
of a grounding register remains deferred.

#### Plan structure and progress (Q418–421)

Give each plan an identified directory with a README.md and a title for
discovery. List plans in a generated index. Let authors organize the
remaining documents according to the work. Resolve a reference to the
plan as a whole. Support ordinary relative Markdown navigation within
it and optional addressable headings when another reader or document
needs to identify a particular item. Avoid assigning identifiers to every
heading or prescribing a sequence of sections.

Use a conventional material/ directory for arbitrary supplementary files.
A survey can quote obsolete entries, an experiment can use another
project's conventions and measurements can be in a non-text format. Keep
these files outside ordinary documentation-content checks. A plan link
to a supplement should still resolve. Exercise a Markdown survey that
quotes a missing citation and a plan document containing the same broken
citation in its own prose. Only the latter should raise a citation finding.

Replace frozen harvested slices with a short, maintained account of
progress. Help the next reader understand what is already usable, how
that changes the remaining work and which decisions or checks are still
open. Update that account when the answer changes. Remove superseded
instructions and preserve relevant reasons in the appropriate homes.
Git history retains earlier versions. Avoid duplicating a commit log or
requiring an update for each action.

When migrating active plans, read completed slices for consequences still
relevant to later work. For example, the history commands milestone has
two completed slices and a remaining path rewrite. Its new reader needs
to know what earlier commands and interfaces the remaining work can use.
Earlier implementation instructions can remain in history.

#### Maintaining and retiring a plan (Q422–425)

Decide when to integrate a plan according to the undertaking. An early
independent merge can make a design available across branches and sessions
and invite scrutiny before reversal becomes expensive. A plan for a single
branch can evolve alongside the implementation. Keep the opportunity for
useful independent examination in either case. The separate planning merge
chosen for the present refactor still stands.

Close an issue when its purpose has been fulfilled or transferred. For
example, a plan can take over an unscheduled idea once it preserves the
leads and intended outcome. A defect still affects users while its repair
is planned. Keep it discoverable until resolved. A design question can
close when answered even if implementation has yet to begin.

Apply ordinary principles of owner involvement to changes in the plan.
Reordering or splitting work may be routine. Reconsideration becomes
consequential if the original sequence protected a commitment such as
keeping a public interface usable throughout migration.

Transfer knowledge progressively. At retirement ask what useful knowledge
or unfinished work would become difficult to recover if the plan disappeared
today. Move remaining reasons and established findings to maintained homes.
Keep unfinished work with its leads in issues or other plans. Preserve
selected historical circumstances and let obsolete instructions remain
in Git history. Check references from continuing work while the plan is
still available. Avoid requiring a separate disposition for each passage.

#### The optional roadmap (Q426)

A roadmap helps contributors and owners decide what to tackle next across
undertakings. It can cover known work before its design exists. The owner
has used whole design discussions to order work in Thaum, where a large
external specification makes much of the eventual scope knowable early.
Keep that use possible. Defer a dedicated roadmap planning method.

| Home | What a reader comes to learn |
| --- | --- |
| Issue | What remains unresolved or worth pursuing? |
| Plan | How do we intend to carry out this undertaking? |
| Roadmap | Why pursue it, why now and what should precede it? |

Keep checked references to the work. Preserve the reasons for inclusion
and ordering on the roadmap itself. A reason can apply to a whole group.
Thaum explains why it prioritizes coverage of the classic game and which
limitations might surface late as a consequence of postponing variants.
An ordered list alone would lose the tradeoff. An upcoming release can
likewise explain why several otherwise unrelated items matter together
without ordering every pair.

Agents can update priorities or propose changes on their own initiative.
Remove the blanket requirement for owner instruction before adding or
moving a row. Apply the same judgement as for other decisions. Distinguish
an agent's recommendation from an owner commitment, particularly around
release scope. Revisit the current repository roadmap's opening description
when applying this change. Preserve what an owner actually chose.

#### Choosing an implementation approach (Q427–431)

Ask what one change needs from another. Different dependencies suggest
different ways to make progress.

| Dependency | Example | Planning opportunity |
| --- | --- | --- |
| Technical | An operation needs a new data representation. | Establish the representation first. |
| Knowledge | A design depends on whether a harness can continue an interrupted conversation. | Try the uncertain behaviour early. |
| Decision | An owner choice affects one of several independent changes. | Isolate the dependent work and proceed elsewhere. |
| Migration | A writer will produce a format existing readers cannot interpret. | Prepare readers before switching writers. |
| Verification | A claim needs an observation the current tests cannot make. | Build the means of observing it alongside the first use. |
| Coordination | Two contributors need a common interface. | Settle enough of its meaning to work independently. |

Ask which surprising result would invalidate the most subsequent work.
Where practical, seek that result early. For example, testing what happens
to a worker's subprocesses on interruption can change the supervision
design before several orchestration drivers rely on it.

Separate the reasons for dividing the work.

| Boundary | Purpose |
| --- | --- |
| Implementation step | Concentrate on a coherent piece of work. |
| Verification checkpoint | Establish a property important to subsequent work. |
| Review checkpoint | Obtain independent judgement while it can influence later choices. |
| Integration boundary | Share a state suitable for continued development. |
| Release boundary | Provide a state suitable for consumers. |

These can coincide or occur at different times. Offer examples of how
to combine them. Integrate independently useful additions incrementally.
Use a long-lived refactor branch when intermediate integration would
require substantial temporary compatibility work. Work in parallel where
responsibilities are clear, experiment where important doubts remain
and migrate progressively where representations can coexist. A plan can
combine these approaches without declaring a strategy.

Explain what an important checkpoint establishes and what remains open,
especially during deliberate intermediate inconsistencies. A generated
handbook passing structural checks establishes currency and navigation
within those checks. Whether a new contributor recognizes the method they
need remains a separate question. Choose subsequent verification or
review accordingly.

### Implementation (Q432–436)

Help the implementer understand what to accomplish and preserve, realize
the design in the actual project, respond to discoveries that challenge
it, verify the result and leave the project understandable for continued
development. These responsibilities apply with or without a written plan.

Consider new and preserved behaviour, invariants, failure handling,
operating limits and quality properties. Make expectations explicit where
that helps people coordinate or verify the change. Requiring a written
inventory for every edit can encourage an agent to invent a claim merely
to have something to test.

Distinguish intent, a design choice and its reasons, suggested implementation
and illustrative examples. Check proposals against real callers. Existing
code establishes what happens today. Tests express expectations whose
grounds may themselves need examination. When they disagree, investigate
which understanding needs correction before forcing one to match another.

Recognize design work arising during implementation. Adapt an unsuitable
example while preserving the agreed intent. When a premise fails or several
materially different solutions emerge, apply the relevant design techniques
and judge owner involvement for that choice. Preserve reasons while they
are available. An unresolved question can remain open without interrupting
independent work.

#### Experience informing verification and review (Q436)

The owner recalls routine Rust edits triggering the full implementation
procedure and tests being suggested for incidental details. In commit
c590b21c7 the only Rust change added a fragment and its hosts to a table
inside the tests. The commit reports changing the new filename and
observing an existing completeness test fail. This demonstrates that test
caught the mismatch. It leaves open what repeating the experiment for
each new row would add. The example does not establish that the general
completeness test was redundant or that a new test was added for this row.

The owner also described growth in validation of imported game states.
Thaum's engine rejection record for the untrusted state reader reports
327 refusal sites across 30 files. Checking relationships between fields
could not establish that some legal play reached the board. Some consumers
assumed it had. Tests could instead drive games and fuzzing could start
from logs. Removing the import surface changed which guarantees were
needed while preserving useful invariant checks. The owner's account
suggests that the goal wording and repeated adversarial findings encouraged
continued expansion. The counts alone cannot establish that cause.

When findings accumulate at a boundary, examine whether the capability
still serves a real use, whether its promise is feasible and whether
another representation can establish the needed property directly. Judge
unexpected inputs against actual operating conditions, caller expectations,
consequences and independent guarantees. Consider refusal or accepting a
known limitation as well as supporting recovery. In particular, distinguish
loss of deliberately disposable state from loss of work entrusted to a tool.

#### Choosing verification for a purpose (Q437–441)

Help the implementer reason through these questions. They guide judgement
without requiring a written answer per edit.

1. What property matters, and why?
2. Under which circumstances must it hold?
3. What could cause it to fail?
4. How can we establish that it holds?
5. What additional confidence would an automated regression test provide?
6. How can we establish that the test detects the intended failure?

Distinguish inspecting a particular edit from testing a general behaviour.
A contributor can read a new table row, run the existing completeness
check and inspect the assembled output. A new test that repeats the row
might only require updating two copies during the next legitimate change.

The owner recalls mutation testing initially discouraging weak tests.
Making targeted mutation easier while requiring evidence for each claim
may have encouraged low-value experiments. This is a proposed explanation
for the observed choices. Two historical examples illustrate why the
file extension alone says little. Commit d04705b91 reports changing a
package include list to ship test fixtures. Commit 64d050636 reports a
development dependency that escaped detection and a subsequent test for
the dependency rule. Distinguish whether the rule matters, whether the
check can detect its violation and whether repeating the experiment for
another change would teach us anything.

Teach establishing guarantees by construction in the architecture
reference. For instance, driving a legal sequence establishes how a state
was reached. The appropriate representation depends on what consumers
actually need. Where a constraint is difficult to encode, consider how
to detect its violation at a meaningful point in the computation.

For an adverse condition, consider supporting it, recovering, refusing,
accepting a limitation or removing the capability. Check which guarantees
still apply and what the user stands to lose. When fixes repeatedly
reconstruct missing history or defend against conditions no intended use
produces, both implementers and reviewers should question the capability,
its promise and the underlying goal. Surface a doubtful goal to the owner.

#### Designing useful oracles (Q442–446)

Teach the distinction in the implementation method. A driver brings the
system into a situation. An oracle judges some property of the result or
state. When a defect escapes, ask whether the tests failed to reach the
situation or failed to recognize what happened. Another example using
the same incomplete check can miss the same defect.

| Approach | Question | Example |
| --- | --- | --- |
| Prevent by construction | Can the representation or interface exclude the defect? | Derive a game state through legal play. |
| Detect through observation | What could reveal a violation wherever it occurs? | Compare an incrementally updated view with a fresh projection. |
| Exercise through testing | Which executions would expose it? | Vary the actions that change what each player can see. |

These approaches can reinforce one another. For example, after a player
loses sight of an entity, replay the delivered updates and compare the
result with the view computed from current state. Reuse this check across
scripted games and generated sequences. Compare at the points where the
views should agree. A final comparison alone can miss a transient error.
Agreement cannot establish that the projection itself implements the
visibility rules correctly. Test those rules independently.

Use targeted mutation when the answer could change confidence or the
verification strategy. Replace blanket mutation requirements for changed
logic. Check that the selected test ran against the intended change and
failed for the relevant reason. For a surviving mutation, examine whether
the driver reached it, whether its effect was observable, whether the
oracle could detect it and whether the distinction matters. Reconsider
the property itself before prescribing another test.

Give the first testing reference particular depth on reusable oracles,
invariants, testable interfaces, verification scopes, complementary
techniques and targeted mutation. Include worked examples and explain
how to find candidate oracles, assess independence, choose a comparison,
control cost and reproduce failures. Retain the broader investigation
in `issue@methodology@testing-infrastructure-guidance`.

#### Sharing engineering experience and evaluating oracles (Q447–450)

The owner wants a central place to keep useful engineering techniques
for reuse across current and future projects. Keep a technique available
as a reference when it helps with a particular problem. Teach it in the
method itself when it changes how contributors ordinarily approach the
activity. For example, separating drivers from oracles can change the
first question an implementer asks about an escaped defect. Worked
strategies for designing reusable oracles deserve depth in the reference.

| Dimension | Question to ask |
| --- | --- |
| Property | Which violations can the check recognize, and what could still be wrong when it passes? |
| Reach | Which situations and executions actually exercise the check? |
| Independence | Which mistaken assumptions or computations could affect both the implementation and the expected answer? |

Choose where an oracle can observe the most relevant executions. An
inexpensive invariant at an operation boundary can catch errors across
many callers. A component can check consistency across its data. Run costly
reconstruction or an independent reference implementation in test infrastructure.
For example, compare an index against a reconstruction from journal entries.
Regenerating a handbook with the same assembler checks currency while sharing
any misunderstanding of the assembly rules.

Exercise important oracles themselves. Supply a deliberate violation and
a nearby legitimate case. Where constructing the violation directly
would bypass the mechanism under examination, introduce a plausible
fault and check that the intended oracle detects it.

#### Feasibility in the documentation model (Q450 investigation)

Distinguish a bad document from a bad representation of that document.
Two definitions of one identifier are a project defect. Keeping both
sites so the checker can diagnose them is correct model behaviour.
Silently losing one during indexing would be a model defect.

The test-only Project helper in `path@model@src/model/project.rs`
already constructs heading entries from declarations. It produces source
documents from which the production readers derive their indexes. The
disk and memory comparison in `path@model@src/model.rs` checks records,
edges and incoming citations for two components using the same local id.
The three helper tests and that comparison passed during this investigation.
The comparison catches differences between input paths. Shared scanning
can still give both readers the same wrong answer. The tests also check
specific expected sites and links independently.

Start with these fixtures when evolving typed entries. Try deriving
expected identities and citation destinations from the inputs supplied
to the helper before rendering, then comparing them with observations
from the reader. Include missing targets and duplicate sites. Limit the
comparison to properties the fixture declares. Free prose can introduce
additional references, and a model assembled from documents lacks parts
of a checkout's listing. Avoid demanding that all test fixtures represent
complete projects.

The existing design permits a focused experiment without reopening the
whole model. Reconsider its interfaces if a useful check cannot observe
the necessary facts. Defer a general validator or new construction API
if it would require substantial additional work. Keep concrete findings
and outstanding opportunities with the model work.

#### Code clarity and maintainability (Q451–455)

Organize logic around meaningful operations. A caller can express one
operation through subordinate operations at comparable levels of
abstraction. Look for an independent meaning, a useful testing boundary
or details that distract from understanding the caller. A trivial layer
of indirection can make the reader's work harder.

When designing a component boundary, compare responsibilities, the
knowledge needed to understand each subject, independent reasons to
change, what callers must know and which properties can be verified
separately. Account for the cost of following a shared invariant across
the proposed boundary.

| Reader's question | Likely home |
| --- | --- |
| What does this operation do? | Names, types and structure |
| What must a caller know? | API documentation |
| Why does this mechanism work? | Nearby explanation |
| Why was this approach chosen? | Local explanation or shared design record |
| Which project-wide considerations matter? | Principles, assumptions and decisions |
| How did it evolve? | History |

Improve nearby code directly when it makes the intended change simpler,
safer or clearer. Separate preparatory work that deserves independent
examination. Preserve useful opportunities that would substantially
divert the undertaking.

#### Structural preparation before implementation (Q453, Q456–460)

The owner reports that leaving a split to an implementer often prevents
it from happening. Once the scope is settled, moving existing code can
look like a substantial unrelated change. The earlier skill suite's
decision on splits planned before work, in the development design record
before 25ec38900, gave the same reason. It also distinguished a needed
split from an opportunity worth revisiting. The previous scout identified
signals while the design session made the decision.

For example, `issue@model@resolver-rs-is-past-one-read` records occasions
when a documentation pass, a correctness change and a localized change
to path printing each left the split for later. The issue also identifies
a large enum whose variants, handling and explanations change together.
This illustrates repeated deferral without establishing that splitting
this particular file would help.

Examine structural suitability during architecture design, while the
scope can still change. Ask how well the existing organization would
accommodate the intended result. Compare concrete alternatives. A split
can separate independent responsibilities. Consolidating scattered logic,
removing an unnecessary abstraction or changing an interface can serve
the same purpose. Consider what a reader would have to follow across
each proposed boundary.

A separate investigator can help uncover an overlooked boundary. Choose
that technique when useful. Neither a fixed size threshold nor a report
on every affected file settles the decision. Revisit it when implementation
reveals circumstances the design missed.

Include necessary preparation in the scope before dependent work begins.
If an improvement is worthwhile but better undertaken separately, preserve
it as work to schedule, potentially through the roadmap. Carry forward
why it is worthwhile and what affects its timing. Revisit the judgement
when the grounds change. Avoid reopening it simply because a later
implementer encounters the same file.

Keep substantial preparation independently reviewable. Prefer doing it
before the behaviour change that depends on it. Let the plan choose a
suitable division. A pure move can make an unchanged body easy to compare.
A small behaviour-preserving refactor can instead extract shared logic
and adapt its callers together. Identify what should stay the same and
how a reviewer can check that. For example, commit 575adc116 consolidated
document construction and reports comparing the filesystem and memory
readers before and after the extraction.

#### Organizing changes for readers (Q461–465)

| Purpose | What a useful history enables |
| --- | --- |
| Preserving progress | Recovering work after interruption or loss. |
| Presenting changes | Understanding and judging the proposed changes. |
| Historical investigation | Establishing how the project reached its current state. |

Choose commit boundaries by asking what a reader can usefully judge
together. A checkpoint that saved an experiment may obscure the eventual
change. A failed approach that exposed a limitation can help a later
investigator understand why the implementation took a different direction.

Examples of questions that suggest useful divisions follow. Several can
be easier to answer together.

| Change | Reader's question |
| --- | --- |
| Structural preparation | What should remain equivalent, and how can I check it? |
| Behaviour | What should differ, and does it differ as intended? |
| Verification | Would this detect the relevant mistakes? |
| Knowledge record | Does this explain the consequential choices faithfully? |
| Removal | What established that this was unnecessary? |

For instance, keep a regression test with the fix when reading them
together explains the defect. Introduce tests before a refactor when
running them on the original code helps establish equivalence.

Strongly prefer independently usable intermediate commits. Keeping a
revision buildable often makes it useful for investigation and bisection.
Decide separately whether the full suite should pass there and which
checks to run. A test demonstrating a defect before its repair can be
worth presenting even though it fails. Consider the cost and value of
maintaining intermediate states for this undertaking. Respect stronger
project requirements and meet the integration requirements on the
resulting branch.

Choose whether to fold repairs or append corrections according to what
helps readers, within the project's rules for shared history. Preserve
useful discoveries when reorganizing changes. Explain the change, its
motivation and what helps assess it in the commit message. Include
verification details when informative. Avoid a routine account of the
development process. Preserve reasoning future work needs in the
knowledge record even when the commit message explains it too.

#### Interfaces and compatibility (Q466–470)

| Concept | Question |
| --- | --- |
| Visibility | Who can technically access this interface? |
| Intended audience | Who is expected to use it? |
| Compatibility commitment | What can those users expect to remain true across changes? |
| Migration responsibility | Who adapts existing uses and data? |

Make intended consumer interfaces discoverable. Let the project decide
how to communicate this distinction. For example, publishing a Rust crate
can be necessary for distributing a dependency. Its public items can
serve internal callers, while a different crate exposes selected types
to consumers through re-exports.

During design, identify the compatibility commitments wherever the two
sides can evolve independently. Include commands, configuration, generated
documents and data written by earlier versions. A project can update all
its source code together and still need to read years of existing files.
Investigate callers and representations during implementation. Look for
uses a repository search could miss. Verify the transition from the
consumer's side.

Prefer changing both sides together when practical. A temporary adapter
can simplify migration when several consumers need to move independently.
Identify what would let the project retire it.

Include a worked Rust example in the architecture
reference. Trace an internal type through re-exports, identify what a
downstream caller can rely on, document that contract and exercise it
through the supported path. Defer a broader Rust API guide.

### Recording knowledge (foundations Q55, Q73–83)

Capture useful knowledge as it arises. A discussion can establish a
principle or uncover a mistaken premise even when no implementation
follows. Preserve a reason while participants can still distinguish what
they observed, inferred, preferred and left uncertain. At completion,
reconcile what was proposed with what was learned and built.

| Situation | What can enter the shared record now? |
| --- | --- |
| A principle or operating assumption already guides work | Explain its grounds, scope and limits as soon as it is settled. |
| An existing claim conflicts with what we find | Expose the discrepancy in an issue while investigating whether to change the record, the implementation or both. |
| A proposed change awaits implementation | Keep the intended behaviour in the plan. A branch can prepare the record alongside the code. Check what is true before integrating it. |

#### Recognizing knowledge during work (Q471–472)

Encourage generous discovery and selective preservation. Notice what
changed your understanding while you can still remember how the subject
looked before the investigation. The working document and journal can
hold more than belongs in maintained records. A lead can help today's
investigation and have served its purpose by the time the work ends.

Choose a useful angle when looking for overlooked knowledge. These are
examples. There is no need to answer them all or log each discovery.

| Starting point | Question |
| --- | --- |
| Initial understanding | What surprised me or corrected my first reading? |
| An informed newcomer | What would general expertise lead someone to assume incorrectly here? |
| An appealing alternative | What local circumstance makes it unsuitable? |
| Dependencies | What has to remain true for this to work? |
| Architecture | What would someone need to understand before changing this safely? |
| Investigation | What took effort to establish and might be needed again? |
| Owner participation | What did the owner bring that we could not have found independently? |
| Future change | Under what circumstances would this choice cease to serve its purpose? |

#### Judging what to preserve (Q473–475)

Use three distinct judgements when preserving something.

1. **Classification.** What does this tell us? Distinguish the kind of
   knowledge from its subject. A compatibility concern might express an
   owner goal, an observation about a consumer or a decision about migration.
2. **Retention.** What might a future contributor miss, misunderstand or
   need to rediscover? What unwarranted constraint could this account
   suggest? Preserve consequential reasoning even when another argument
   for the same choice seems easy to reconstruct.
3. **Placement.** Where would someone facing that question find the
   answer? Keep explanations together when readers need them together.
   Separate material that people use or revise independently.

Architecture can be worth explaining even when nobody disputed a choice.
Distinguish descriptions from commitments where confusing them would
affect future work. Preserve the actual basis for a choice, including a
tie, preference or remaining doubt. Avoid inventing rivals to justify a
decision or demanding an account of every detail left out.

Weigh three considerations for retention. Their relative importance
depends on the situation. Use them again when pruning existing records.

| Consideration | Question |
| --- | --- |
| Consequence of omission | What mistake, lost understanding or repeated work could result? |
| Difficulty of recovery | Would the next reader suspect the fact matters, know where to look and be able to establish it reliably? |
| Cost of preservation | Could the account drift, obscure something more important or turn an incidental choice into an apparent obligation? |

A Git behaviour may take seconds to reproduce once suspected and hours
to identify as the cause of a failure. Once a decision merits keeping,
preserve its actual reasoning with it. Applying another retention test
to the reasoning can leave future contributors with a rule they can
explain plausibly in several incompatible ways.

Teach omission through contrasting examples. The detail's role in later
work changes the judgement even when the kind of detail stays the same.

| Detail | Why one might leave it out | Why one might keep it |
| --- | --- | --- |
| A sequence of re-exports | A reader can follow the path from a known public type. | A supported import path can be a compatibility commitment even if the defining crate changes. |
| An investigation command | A routine search served only to locate a definition. | Unusual flags may be essential to reproducing the conditions behind a measurement. |
| An implementation detail | A translation of a loop into prose adds little. | The order of operations may avoid a failure that a plausible simplification would reintroduce. |

These examples grant no general exemption for such details. Avoid
requiring an explanation for every omission.

#### Organizing design entries by subject (Q476–480)

A **subject** is a coherent question a reader brings to the design.
Make the entry the unit that answers it. Choose a heading that helps
readers find the answer and anticipate what they will learn. A question,
a topic or a statement of behaviour can all work. Keep an addressable
slug. Several choices with different grounds can contribute to one answer.

| Kind of explanation | Reader's question |
| --- | --- |
| Architecture | How do these parts fit together? |
| Behaviour | What happens in these circumstances? |
| Commitment | What should future changes preserve? |
| Reasoning | Why does this design serve the project's purposes? |
| Constraint | What limits the viable alternatives? |
| Deliberate absence | Why leave this apparently useful capability out? |

These explanations can coexist. Where a description might appear binding,
explain which properties matter to preserve and why. A reader can use
the description of today's mechanism to understand what replacing it
would affect. Describing it creates no commitment to retain it.

| Consideration | Keep together when… | Separate when… |
| --- | --- | --- |
| Understanding | The pieces explain each other. | Readers usually bring distinct questions. |
| Evolution | Changes call the whole explanation into question. | The parts change independently. |
| Reference | Readers rely on the combined explanation. | A part needs a precise, independent address. |

Give understanding priority when the signals disagree. Try reading the
proposed entries in isolation. What would each reader have to reconstruct?
What unrelated material would they have to work through?

For example, “How do redaction terms match text?” brings together
`design@transcript@term-matched-literally` and
`design@transcript@terms-matched-whatever-their-case`. Explain why
punctuation is literal and why capitalization can vary. The term
`a.b` matches `A.B` and leaves `axb` alone. The example exercises both
choices. The mutation command can stay in history. By contrast,
`design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`
answers a distinct recovery question for someone investigating a
checkout left behind after creation failed.

The old guidance assigned much of this organizing role to level-two
headings above individual decisions. Distinguish the new meaning of
subject from that historical grouping when revising the foundations
plan and migrating entries. For example, “The redaction” in the transcript
design covers matching, configuration, failure behaviour and more.
Combining that entire section would bury several independent answers.

#### Navigation and responsibility for knowledge (Q481–485)

| Structure | Reader's use |
| --- | --- |
| Component | Identify the domain of responsibility. |
| Design document | Navigate a large domain in manageable parts. |
| Level-two section | Browse related subjects and see their context. |
| Level-three entry | Find an addressable explanation of one coherent subject. |
| Structure within an entry | Follow the explanation in a form suited to it. |

Keep sections available for exploration and partitioning. Sharing a
section alone implies no particular dependency or obligation to read
every sibling. After migrating the record, revisit whether grouping helps
retrieval. Compare what readers would miss and how much they would read.
The historical comparison in `rejected@query@subject-expansion` measured
the old organization. Consolidation changes the meaning of an entry count.

Ask where a reader would look, who determines whether the account stays
true, which changes should prompt reconsideration and who else needs it.
Keep the authoritative explanation with the component responsible for
the subject. Use a common enclosing component when the responsibility
itself is shared. Multiple consumers alone do not establish that.

For instance, explain the compatibility commitment where the project
defines its consumer interface. Where an internal crate defines an
exposed type, help maintainers discover the commitment and understand
its local consequence. Avoid maintaining the same promise in both places.

Would someone need this knowledge before encountering the code? An
inline comment can explain a surprising expression. API documentation
can tell a caller how to use an operation. Someone selecting an algorithm
may need the reasons behind the existing choice before opening its only
implementation. Conversely, repetition across many sites alone gives
little reason to create a design entry.

#### Maintaining existing knowledge (Q486–490)

Choose a slug for the enduring subject where possible. A heading helps
readers recognize the current explanation. The content can change as
understanding and commitments evolve. Keep the slug while it identifies
the subject accurately, even through a reversal. Reconsider it when the
scope changes, entries split or merge, or its wording suggests a false
answer. For instance, a name such as `feature-creation-recovery` allows
the circumstances in which a failed command preserves a checkout to evolve.

Identify what changed in meaning. A few words can reverse a commitment
while a substantial rewrite can leave every commitment intact. These
situations can overlap.

| Change | Useful response |
| --- | --- |
| Clarification | Improve the explanation and check that its meaning survives. |
| Correction | Establish what should be true and repair the discrepancy. |
| Extension | Check that the existing reasons and limits cover the new case. |
| Reconsideration | Reassess the choice and the consequences of changing it. |
| Reorganization | Preserve useful knowledge and redirect references by what each reader needs. |
| Retirement | Remove obsolete material and examine surviving dependencies. |

Follow incoming citations directly. For instance, `klarch show` on the
literal matching entry identifies both the configuration explanation
and the comment at the matching implementation. A changed matching rule
could affect them differently. Keeping a slug lets readers follow the
same links throughout the investigation. A checker can resolve every
link even when a caller's inference is now false.

When a premise or commitment changes, examine the conclusions and
implementations that could depend on it. Look beyond citations for
uncited uses, including tests and callers. Repair affected knowledge
and expose unresolved discrepancies. Scale the investigation to the
consequences. An editorial change need only preserve the relevant meaning.

Apply the same retention considerations to existing material. Before
removing a surprising constraint, look for knowledge the earlier writer
had that we might lack. Try history, earlier discussions or asking the
owner when the stakes warrant it. Uncertainty can warrant investigation
without protecting an entry indefinitely. Apply ordinary decision
authority to removals. Attribution alone reserves no decision to the owner.

#### Writing useful citations (Q491–495)

Try completing “The cited knowledge matters here because …”. Check that
the source actually supports the inference. An owner's authority to
choose does not establish which option they preferred. The same goal
could explain why the methodology reserves a decision to the owner.

| Illustrative purpose | What does the link let someone do? |
| --- | --- |
| Justification | Identify a premise behind the reasoning. |
| Explanation | Understand the subject in greater depth. |
| Verification | Check a particular factual claim. |
| Navigation | Reach related knowledge likely to be needed next. |
| Impact discovery | Find something to reconsider if the target changes. |

These uses overlap. A citation in code can help a reader starting from
the design find the affected implementation even when the code is
self-explanatory. During migration look for missing useful connections
as well as misleading and redundant ones. Judge the resulting record
by what people can establish and discover. Set no citation count target.

Explain the local consequence. Refer to the maintained premise. For
example, tell reviewers to copy a reproducer they want to share out of
a disposable slot before release. Point to the release contract for why
that matters. Reproducing the cleanup algorithm there invites drift.

Keep the optional reliance declaration. Ask whether losing a premise
would require reconsidering the entry's reasoning or applicability.
A declaration identifies that dependence. An absent declaration leaves
the question open. A pointer or comparison alone implies no reliance.

#### Declaring direct reliance (Q496–499)

A relationship can communicate useful knowledge on its own. If A relies
on B and B relies on C, the path through B already exposes the indirect
dependency. Declare A's reliance on C when C also independently affects
the reasoning in A. Notice useful dependencies while reasoning is fresh,
especially ones a future reader could miss. Avoid an exhaustive inventory.

Allow the list to supply the only citation
to a premise. Explain the connection in prose when a reader could
reasonably misunderstand what depends on what or why. A repeated
identifier alone cannot establish that the dependency was argued.

Revise `design@model@relies-on-list`. The current model
reports an uncited premise and the checker surfaces it. Exercise a
list-only reference through typed reading, checking, incoming references
and graph traversal. Check that adding a useful inline citation preserves
both source locations and one graph edge. Keep the existing checks on
the list's form and targets. Revisit guidance, diagnostics and the query
assumption that every declared premise already appears in the prose.

#### Rejected alternatives (investigation and Q500–504)

Revisit `issue@knowledge-architect@a-rejected-entry-could-sit-under-the-head-it-lost-to`.
It proposed moving alternatives under the corresponding design entry
while keeping each separately addressable. Shared alternatives were the
main remaining objection. The issue predates subject-oriented entries.
Today `klarch show` on a design entry prints its section and incoming
reference locations. It does not expand all the alternatives it cites.

At the commit “Teach citation by its use to a reader in either direction”,
a text survey of the 22 component homes found 218
level-three entries in rejected.md, all labelled live. Exclude test
projects. Count distinct level-three entries (file and slug) in design,
principles and assumptions containing each exact backticked reference.

| Citing entries | Alternatives |
| --- | ---: |
| One | 206 |
| Two | 11 |
| Three | 1 |

One alternative is cited solely by a principle,
`rejected@knowledge-architect@exclusion-put-to-the-owner`. The remaining
217 have design callers. Three entries cite
`rejected@worktree-pool@worktree-made-and-removed-per-review`, which
itself refers back to the slot persistence reasoning. These counts
describe explicit links from those registers. They cannot establish
independent usefulness or account for all callers during migration.

`issue@query@the-rejected-entries-a-selected-head-cites-yield-few-act-verdicts`
reports 3 action verdicts among 985 neighbouring alternatives in design
searches and 4 among 525 in audits, at about 5% of the words graded in
each setting. This measures the old search's separate grading. It cannot
tell us how often reading an argument prevented a mistaken proposal.

Retire the separate rejected register in this undertaking. This reopens
the earlier foundations plan's deferral of that work. Preserve what
examining an alternative established. The fact that it lost a discussion
rarely tells us where that knowledge belongs. Give particular attention
to attractive alternatives that another contributor is likely to propose
and whose drawbacks would be difficult to rediscover.

| What remains useful? | Where might a reader need it? |
| --- | --- |
| A trade-off explaining the current choice | Alongside the choice and its reasons |
| A surprising constraint | Where the constraint is established, with its local consequences in the design |
| An investigation with independent value or an explanation of a deliberate absence | An ordinary design entry answering that question |
| A lesson guiding future choices across subjects | A principle, if it meets the usual criteria |
| An opportunity worth pursuing under changed conditions | An issue or the conditions for reconsidering the current choice |
| How participants arrived at the decision | Deliberation and history |

Use headings and prose that make the alternative's status clear even
when a reader arrives through search. Preserve qualifications, including
where an alternative would work better. For instance, explain the cost
of recreating worktrees with the reasons for slot persistence. Other
subjects can point there. A shared alternative needs a discoverable home
for its reasoning, which the same placement method can provide.
Defer new mechanical relationships to the semantic relations work.

During migration, inventory existing entries and callers before removing
support for the old kind. Work by subject, checking shared arguments
and references from principles, issues, code, plans and tripwires too.
Redirect each useful reference by its purpose. A past rejection may now
be the adopted choice. Reassess the grounds before carrying them forward.
Keep historical evidence intelligible without treating it as current advice.

Coordinate the final removal with the model's built-in register set,
scaffolding, reference checks including orphan detection, search grouping
and grading, audit selection, fixtures, instructions and project homes.
Check that a new project needs no rejected home and that an old citation
left behind during migration is discoverable. Verify a shared alternative,
one previously cited only by a principle and an explanation of a deliberate
absence. Replace the old search's automatic attachment and separate grading
with ordinary discovery of the relevant subjects. Reconcile both open
issues above and their closure criteria with the new design.

#### Premortems, failure indicators and monitoring (Q505–509)

The owner recalls early premortems revealing gaps in apparently settled
designs. They have not seen one reopen a design for a long time and
suspect that more thorough discussions explain the change. They still
find other outcomes valuable. The pressure to preserve every result led
to tripwires. Narrowing admission, especially to silent failures, appears
to have curbed accumulation. The owner has seen no tripwire fire since
that refinement. These observations establish no frequency or guarantee
that a particular design would withstand a premortem.

Keep the premortem as a design technique. Use what it reveals to improve
the design, investigate a premise, choose a test or guard, clarify intended
conditions or identify an observation that would warrant reconsideration.
It can inform work even when the design stands. Revisit
`issue@methodology@whether-a-premortem-cause-still-reopens-a-decided-thread`
during migration. Removing the fixed convergence step changes the reason
to investigate its timing. Distinguish retiring that question from having
measured the historical results it asks about.

Separate knowing how a decision could fail from undertaking to monitor
it. Ask what future observation would undermine an important premise.
When an event's significance could easily be missed, explain the connection
where readers learn about the assumption or design. For example, two
successful checks on different machines can still report different file
counts for the same commit. Preserve why this warrants comparing what Git
supplied to each walk. A count discrepancy alone cannot identify its cause.
If a reliable check is worthwhile, build or plan it. Open an issue when
there is actual follow-up worth pursuing. Preserve whatever evidence
would help someone resume it.

Retire the separate tripwire register, counting and expiration procedures,
and blanket inspection at merge. Avoid recreating them as deferred issues
for every imagined failure. Of 30 level-two entries in this project's
tripwire homes outside tests, 25 are in methodology, three in model and
two at root. Reconsider them with the subjects they guard. For example,
the watch on which design entry cites a rejected alternative loses its
original purpose when that register retires.

Coordinate removal with the model and scaffolding, query and CLI including
`tripwires --guarding`, worklist attachments, audit and review guidance,
tests and existing citations. Exercise migration of a continuing silent
risk, actionable follow-up and a watch made obsolete by this redesign.
Check that a new project needs neither retired home.

### Tracking issues (Q510–514)

Keep issues in the repository so unresolved questions, problems and
opportunities travel with the project. Maintained knowledge explains
what contributors need to understand. An issue preserves what remains
unresolved or worth pursuing. A plan describes how to undertake work,
the roadmap explains priorities and ordering, and the journal and
history help recover what happened.

Choose the kind by the reason to keep the issue. Projects can customize the kinds. The default set follows.

| Kind | Purpose | Useful leads |
| --- | --- | --- |
| Defect | Preserve a known problem requiring correction. | Expected and observed behaviour, reproduction conditions and what would demonstrate a repair |
| Observation | Preserve a potentially significant finding of uncertain interpretation. | Circumstances, evidence, uncertainty and what might distinguish explanations |
| Question | Identify something worth establishing through investigation or discussion. | What answer would change a decision and how to obtain it |
| Opportunity | Preserve a possible improvement without committing to it. | Intended benefit, applications, alternatives and limitations |
| Task | Preserve work the project intends to undertake. | Intended result, constraints and what remains to do |

Help a new reader understand what was found or proposed, why it matters
and how to pursue it. Preserve costly leads and uncertainty. Tailor the
depth to the evidence and consequences. An incidental observation should
be inexpensive to file without undertaking a new investigation to do so.

Any kind can require design. Reconsider old design issues as questions
or opportunities according to purpose. Check whether each old todo
expresses actual intent or only a possibility. Avoid inferring commitment
from having recorded an idea.

The owner reports that deferred issues have been difficult to schedule
and have added procedural work. Retire that separate kind. Describe
timing in ordinary prose where useful for any kind. Distinguish a
prerequisite, a convenient occasion, a deadline and a reason for priority.
Preserve genuine commitments where contributors planning the affected
work will find them. Revisit
`issue@methodology@an-issue-s-re-entry-point-is-read-by-no-review`
when reconciling review with this change.

For example, `issue@transcript@redact-on-list-and-search` depends on
whether those outputs enter project history. Check whether there is
independent work to pursue or whether the useful knowledge is the
condition under which the redaction design needs reconsideration.
Relabelling every deferred issue as a task would lose that distinction.

#### Issue documents and resolution (Q515–519)

Keep the file's location and identifier, the required kind in frontmatter
and a level-one title useful in listings. Require introductory prose
between the title and the first subsequent heading or end of the entry.
Help a reader judge relevance there. For a short issue this can be the
whole explanation. Organize further sections freely. Replace the mandatory
Summary, Details and kind-specific subsections with this shape. When
migrating, preserve the information that matters without repeating the
introduction or rewriting useful sections solely for uniformity.

Keep an optional final level-two Supplement for detailed reproductions,
measurements and other material that readers can skip when assessing
relevance. Keep essential qualifications in the main explanation.
Preserve full reading and selective omission. Exercise an introduction
alone, an empty introduction followed by details, freely named sections,
a fenced heading example and a supplement followed by another section.
Check custom issue kinds and unrelated file registers independently.
Leave the presentation of summaries in exploration tools for later.

Explain what would resolve the concern when that helps a future reader.
Check whether the problem remains, including whether new circumstances
have overtaken the original question. A proposed investigation can lose
its purpose without having answered the question. Say which happened.
A different repair can satisfy the same need.

#### Leads across activities (Q520–523)

A **lead** is a promising direction that still needs examination.
The owner reports that agents sometimes treat the former closure section
as authority for the exact fix. Teach this distinction when writing and
reading issues. Several of these can occur in a single paragraph.

| Concept | Question | How to use it |
| --- | --- | --- |
| Observation | What did someone encounter? | Check the evidence and its scope. |
| Interpretation | What might explain it? | Examine competing explanations. |
| Desired outcome | What would improve the situation? | Establish whether it remains desirable and sufficient. |
| Lead | What investigation or solution might help? | Evaluate it alongside other possibilities. |

Preserve promising ideas whenever they arise, including after filing.
Recommend an optional Leads section for substantial proposals. Mention
a short lead naturally in prose. Give the heading no mechanical role.
Explain what makes a direction promising and what remains uncertain
when that will help someone evaluate it.

For example, `issue@git@history-rs-is-past-one-read` reports a reviewer
hitting a tool's reading limit. Moving tests to another file might help
with that limit. Whether the module's responsibilities are difficult to
understand and whether moving tests would help with that question still
need investigation.

Keep a lead's status apparent through summaries and handoffs. An idea
in an issue, a plan's illustrative example or a reviewer's proposed fix
gains no authority by appearing there. Examine the reasons and evidence.
Distinguish a proposal from a choice actually settled in design. In
review, judge whether the finding holds separately from whether the
suggested repair serves the intended purpose.

### Independent review (Q524–528)

Choose the conditions for review by asking what independent examination
could reveal. Giving a reviewer the author's full interpretation and an
exhaustive itinerary can reproduce the author's blind spots.

| Source of value | How to make use of it |
| --- | --- |
| Different understanding | Let the reader interpret the task or interface from the material available to its intended audience. |
| Different exploration | Let reviewers choose which dependencies, examples and counterexamples to pursue. |
| Freedom from commitment | Invite someone who has no investment in the chosen approach to challenge it. |
| Concentrated attention | Give a difficult concern enough room for sustained investigation. |
| Different information | Let a cold reader try to use a plan before learning what the authors meant. |

Teach the inward and outward perspectives alongside the comparison of
verification and judgement earlier in this document. The same reviewer
can examine both. For example, check whether tests exercise promised
behaviour, then seek consequential mistakes those tests could miss.
A separate reader can help when an independent starting point matters.

Use understanding, assessment and challenge together. Establish the
purpose and applicable operating conditions. Judge how well the result
serves them. Seek evidence that could defeat the reasoning or expose a
failure. Question the author's interpretation too. An adversarial case
outside intended use matters when it exposes a mistaken exclusion or
another consequence that matters within the project's responsibilities.
A counterexample alone cannot settle what the project should support.

Help the recipient judge a finding.

- What is established? Distinguish a demonstrated defect, a plausible
  risk, an uncertainty, a disagreement about design and an opportunity.
- Why does it matter here? Identify the affected use, commitment, reader
  or future change and the consequence for them.
- What follows? Distinguish necessary correction, useful investigation,
  an improvement that can wait and information worth communicating.
  Evaluate a suggested repair separately from the finding.

Use these questions to guide reasoning and ordinary textual reports.
A valuable review may find nothing to change. Welcome worthwhile leads
without making every improvement a condition of integration or treating
the volume of findings as evidence of thoroughness.

#### Organizing review assignments (Q529–533)

Separate three decisions in both the method and orchestration. A
**responsibility** identifies what to judge. A **technique** helps
uncover problems. An **assignment** gives one independent reader a
particular investigation. For example, a reviewer can examine the
correctness of a parser by devising adversarial inputs.

| Responsibility | Central question |
| --- | --- |
| Fitness for purpose | Does the work meet the actual need under intended conditions and serve the project's direction? |
| Correctness | Does the result work as intended and what supports that confidence? |
| Design quality | Can people understand, maintain and evolve this design for its intended uses? |
| Knowledge integrity | Can future contributors find and rely on the understanding they need? |
| Faithfulness to the undertaking | Did the session address what was requested, respect decisions and accurately represent its work? |

Combine responsibilities where examining the same material helps answer
several questions. Split one responsibility across readers when useful.
A cold reader needs an opportunity to judge the material before learning
the author's interpretation. A specification-first reviewer can derive
cases before seeing the implementation. Other reasons to separate work
include giving a substantial investigation sustained attention and seeking
independent judgements about a consequential choice.

Give sessions concrete examples to adapt when deciding how many readers
to involve and what to ask them. Avoid turning these into dispatch rules.

| Undertaking | Possible arrangement |
| --- | --- |
| Open an issue | One reader checks the substance and whether another contributor can pursue it. |
| Small correction | One reviewer checks the change, its consequences and verification. |
| Significant design discussion producing a plan | A cold reader tries to use the plan. A transcript reader compares it with the discussion. |
| Substantial feature | Give correctness, architecture, project knowledge and the transcript independent attention. |
| Implementation against an external specification | Add a reader who derives expectations from the specification first. |
| Large cross-component refactor | Combine focused technical investigations with examination across boundaries, knowledge review and transcript review. |

Keep transcript review recognizable and independently available. A
coherent result alone cannot reveal an omitted request, a qualification
lost during recording, an invented attribution or a consequential action
the owner should have heard about.

#### Transcript review (Q534–538)

The owner forms an understanding of what happened through participation
in the conversation. Give first priority to checking that the work and
the account the owner received agree. Recovering other valuable knowledge
that has gone unrecorded matters too, with lower priority.

Expect independent transcript review when design was discussed with the
owner. This includes discussions that change only project knowledge or
end without a plan. Otherwise leave its use to the session's judgement.
Consider how much the resulting project alone would leave invisible.

Read the relevant owner and main agent exchanges in full where available,
including progress messages, later corrections and qualifications. Follow
the conversation into the result to find missing outcomes. Work back from
the result and claims made to the owner to check their basis. Use targeted
examination of the tree, history, reports and tool evidence. Look beyond
passages selected by the author. Judge which matters deserved an outcome
and whether they received one. Avoid requiring a disposition for every
remark. A superseded proposal can legitimately disappear.

| Failure mode | What to look for |
| --- | --- |
| Omission | A request, decision, important discovery or follow-up that went missing |
| Distortion | A change of meaning, attribution, scope or certainty, such as a lead becoming an apparent commitment |
| Unsupported assertion | A claim of agreement, verification or completed work that the available evidence cannot sustain |
| Unreported action | A consequential action or decision the owner should have heard about or been consulted on |

A cold reader and a transcript reader can examine a plan concurrently.
Keep the cold reader independent of the discussion and the other reader's
findings. For a closing examination, prefer a point after consequential
review outcomes and repairs so the reviewer can check what became of them.

The current review renderer in `path@transcript@src/command/review.rs`
separates tools from other events. The latter can include injected context
and dispatches. Distinguish the owner-facing exchange from those events.
A recorded agent message alone cannot prove what a particular interface
displayed or what the owner read. Preserve uncertainty when the source
is incomplete or attribution unclear.

#### Protecting owner understanding across exchanges (Q539–543)

An owner may rely on what they learned through participation when
directing later work. The maintained record and implementation could
agree with one another yet diverge from that understanding. Teach this
as the primary reason to examine the conversation. Look for discrepancies
against what the owner was told without claiming to know what they think.

| Material | How to make it available |
| --- | --- |
| Owner messages, agent explanations, progress and answers | Present the primary conversation in order with relevant interruptions and continuation markers. |
| Worker reports | Offer a compact inventory of assignments and outcomes with access to the reports. |
| Tool interactions and journal observations | Let the reviewer retrieve evidence for particular questions. |
| Harness context | Distinguish injected material where the source permits. |

The owner expects a single reader of a discussion as extensive as this
redesign to miss omissions. Offer partitioned and incremental review.
Keep proposals together with replies where possible. Give each reader
the result and a route to earlier and later exchanges. For example, a
reader of the first discussion about moving rejected entries might flag
their disappearance. Later discussion explicitly retired the register.
Look for superseding choices and distinguish a local discrepancy from
a confirmed omission. The main session reconciles across partitions.

An earlier review can cover the discussion it examined. For later work,
consider new conversations, material departures and consequences for
earlier conclusions. Resume a reviewer with the additional exchanges and
changed result where useful. Avoid routinely rereading the whole history.

Apply the same reasoning across review responsibilities. A prior review
addressed a particular state and body of evidence. Ask what subsequent
changes could invalidate. The main session can verify a straightforward
correction directly. Seek renewed independent judgement where a repair
introduces a substantive choice or affects other conclusions. Routine
reporting and acknowledgements alone need no further review.

#### Composing review operations (Q544–548)

Let the session choose assignments directly using the method and its
examples. Replace the classification of changes from which the current
selector infers mandatory reviewers. A general brief lets one reviewer
choose the useful perspectives for a small change. Offer reusable briefs
for fitness for purpose, correctness, architecture, knowledge, transcript
review, cold reading and specification-first examination. A session can
supply a particular question, combine perspectives or ask several readers
to pursue different questions using the same brief.

A project can define a reviewer independently or extend a shared role.
Use the handbook's source, assembly, discovery and validation mechanisms.
Keep the reusable guidance inspectable separately from the request and
materials a particular worker received. The owner identifies Thaum's
own reviewers as a use case. Support that capability without redesigning
Thaum's reviews here.

Keep review and investigation distinct operations. Share assignment
preparation, partitioning, evidence access, execution, reporting and
continuation where useful. A review can examine an existing subject at
a revision without a diff. For a change, identify the comparison range.
Prepare appropriate resources and preserve the independence the selected
techniques need. Keep routine invocations simple.

Teach the distinction between execution success and validity when giving
review guidance. For example, reproduce a reported defect against the
revision in question. A failed worker may have supplied a decisive
counterexample. A successful one may have examined the wrong revision.
Establish separately how much of the assignment was covered.

Report execution status separately from reviewer conclusions. Let the
caller read the reports together or individually, recognize incomplete
work and follow up with a particular reviewer. Prefer a short account
from the reader over inferring the number or severity of findings from
free text. The main session assesses findings and decides what further
work or owner involvement is needed. Completion of the operation alone
establishes no verdict on readiness.

#### Review scope and continuation (Q549–553)

Start with committed revisions. Resolve the subject and any comparison
to concrete commits for the assignment. Show the reviewer what is under
examination and give a concise change summary when relevant. Let them
explore the actual files, commits, patches and evidence in their own
checkout. Avoid preparing the entire patch for every reader. The invoking
checkout can be dirty and work can continue there. Make clear which
revision a report covers. Leave review of uncommitted changes for later.

Use the reviewed revision's project guidance by default. The owner recalls
reviewers running from main under the installed skills and being asked
to read their brief from the branch. Deliver the relevant brief directly.
Assume good faith. When assessing changes to the methodology itself,
consider comparing both editions and examining whether the change would
weaken useful scrutiny.

Keep individual conversations available for follow-up after the group
finishes, subject to native continuation availability.

| Purpose | Example request |
| --- | --- |
| Clarification | Explain which intended use the counterexample affects. |
| Further investigation | Check whether another caller can encounter the same failure. |
| Reassessment | Examine the repair at a new revision against the original concern. |

The owner expects that the original reviewer may be especially well
placed to reassess a repair because they remember why the concern
mattered. This is a judgement to try in practice. A fresh reader can
still help when the original interpretation itself is in doubt. Decide
whether to invite examination before supplying the author's argument
or to discuss competing interpretations directly.

Exercise a dispatch at A with unrelated edits present, a move of the
invoking checkout to B while the reviewer runs, then a targeted follow-up
at B in a replacement slot. Check the revision, comparison, role text
and checkout received on each exchange. Retain the original report
against A and leave other completed reviewers alone.

Further cases to try during planning include an ordinary review without
a scope file, previewing the assembled assignment before paid dispatch and
telling a returning reviewer which instructions changed between revisions.

#### Acting on findings (Q554–558)

| Question | Judgement |
| --- | --- |
| Observation | What does the evidence establish? |
| Interpretation | Is this a problem under the relevant conditions? |
| Consequences | Who or what is affected, how seriously and how urgently? |
| Response | What action, if any, would best serve the project? |

For example, a reviewer can demonstrate a panic. Investigate whether
the input can arise in intended use and what would follow. Even if
the defect is real, validation at the proposed site might be the wrong
repair. Check the applicability of convincing evidence supplied by the
reviewer. Reproduce the result independently when doing so adds useful
confidence. Ask for clarification or investigate further when the
evidence leaves a consequential question open.

Judge integration separately. A pre-existing defect elsewhere can
deserve an issue while the same defect on the new capability's critical
path could undermine the reason to land it. Apply project requirements.
Where an important check remains incomplete, explain which conclusions
are still available and decide whether the uncertainty is acceptable.

Independent scrutiny confers no decision authority. Seek the original
reviewer's judgement on a repair when helpful. Agreement is unnecessary
for resolution. The main session can explain a disagreement, investigate
a competing interpretation, seek another opinion or involve the owner
under the ordinary decision rules.

Tell the owner about consequential findings and repairs, significant
disagreements, unresolved concerns and limits on confidence. Keep the
reports accessible through the journal. Avoid a compulsory disposition
per remark or an exhaustive replay of the review.

### Auditing an existing project (Q559–563)

Keep an audit as a specialized method. Start from a question about the
accumulated state of the project. A change review starts from work
undertaken and follows its consequences. Both can use the same tools.

Retire the dedicated multi-stage audit orchestration in this redesign.
Use investigation and review over existing subjects. Retain the ability
to prepare an inventory, partition it and ask for an examination of the
whole declared scope when the question calls for that. Distinguish what
was examined from what remains uncertain. Do not infer project coverage
from a succession of branch reviews.

A small pass can start with one subject and a few complementary questions.
Try pruning material that obscures useful knowledge, then examine what
remains and what is missing. Apply useful repairs and iterate. Give
particular attention to root causes and interactions between repairs.

| Situation | Technique |
| --- | --- |
| Similar problems recur | Trace what produces them. For example, check whether the guidance would recreate a misleading citation after we remove it. |
| Several repairs appear sound separately | Cross-check their combined effect, following shared premises across components. |
| Reports overlap | Combine related findings while retaining distinct evidence and consequences. |
| An uncertain finding would drive a costly change | Seek independent verification before acting. |
| Investigators repeatedly interpret the same criterion differently and the difference matters | Compare a few common examples to locate the disagreement. Calibration can be particularly expensive. Check whether clarifying the criterion would suffice before commissioning another pass. |

Use the component-by-component record migration as a real trial. Preserve
examples of recurring causes, omissions discovered by later readings,
cross-component interactions and work that did or did not justify its
cost. Use that experience in the later audit redesign. Avoid routine
accounting for each reading.

At adoption and upgrade, examine the knowledge affected by the actual
change. Revisit migration entries that currently prescribe entire audit
axes, setup guidance and follow-up tasks together. A wider examination
can be worthwhile when consequences are pervasive or hard to bound.
Retire obsolete commands, assignments and references to their procedures
alongside the replacement capabilities.

### Adoption and upgrades (Q564–568)

Try a standard installation with handbook additions, project reviewers,
supported registers and backend configuration without writing project Rust
code. Keep the separately configurable Rust gates library available.

Help a new or existing project begin accumulating knowledge. Establish
a usable environment, discuss enough of the foundations to direct initial
work and create the places where contributors can preserve discoveries.
An empty register gives the first contribution a destination. Owners
choose whether and how to undertake additional recovery of older knowledge.
Adoption need not wait for a comprehensive migration or project-wide audit.

Teach contributors working with an incomplete record to locate existing
material outside the new organization, investigate behaviour and callers,
and seek owner knowledge where consequential uncertainties remain. Make
important sources discoverable. Preserve useful discoveries as work reaches
each subject. Absence of a recorded constraint offers little assurance that
none exists, even after years of use. Avoid a mechanical completeness status.

Keep choices about adoption and how to verify the result in the method.
Provide installation, Cargo and harness details as accessible references.
Distinguish prerequisites from optional engineering practices such as
comparing development optimization levels. Give gates, targeted mutation
and history independent installation and usage paths in public documentation.
Exercise each without adopting the methodology or documentation model.

Replace migration-triggered audit obligations with impact guidance.
Help an adopter judge how widely to investigate. For example, retiring
the rejected register involves several distinct questions.

| Question for the adopter | Example |
| --- | --- |
| What changed? | Rejected alternatives no longer have a dedicated register. |
| What can be converted mechanically? | Locate old homes and enumerate references to their entries. |
| What requires judgement? | Decide which reasoning remains useful and where readers will need it. |
| How can we assess the result? | Check references and examine whether shared arguments remain discoverable. |

#### Installation and command ownership (Q569–573)

Keep the standalone klarch executable. Recommend a Cargo workspace with
an unpublished maintenance binary, pinned dependencies, a committed
lockfile and Cargo aliases for full Rust adoption. The owner sees no
clearly better arrangement at present. The committed handbook remains
readable before the first successful build.

Let the embedding program supply its configuration, extensions and
command prefix. Move command dispatch and exceptional cases such as
initialization, manifest-free history, MCP startup, version and checkout
checks and internal execution modes behind a small library entry point.
Exercise both a standalone invocation with no prefix and an embedded
one with a project-selected prefix. Update the generated maintenance
binary and its compiled example together.

Expose mutation and restoration through the standard executable without
requiring the documentation manifest. Keep the independent library and
embedding option. Keep gates as a configurable Rust library. Show how
to compose gates without the documentation checker as well as how to
include it in a full adoption. Defer a declarative gate language.

Keep Rust extensions working for now. The owner identifies Thaum's
enforced verbatim citations as the current reason for this interface
and would prefer eventually covering such needs through built-in
capabilities and manifest declarations. Revisit this with
`issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
Preserve the ability to use the knowledge model from project tools
independently of how checks are extended.

#### Executable replacement probe

On Linux with Cargo and rustc 1.98.0, build a small release binary in
an isolated target directory. Run it with a klarch prefix and hold it
on standard input after saving the executable path. Change the embedded
version string, rebuild and ask the original process to spawn a runner
with that prefix. Repeat after cleaning that target directory.

| Direct launch by the original process | After rebuild | After cleaning |
| --- | --- | --- |
| Path saved before replacement | New version | Missing file |
| Path returned by current_exe after replacement | Missing file, name ended in (deleted) | Same failure |
| /proc/self/exe | Original version | Original version |

This tests direct child launches while the original process lives. It
does not establish recovery through another invocation, an intervening
launcher or compatibility of stored operation state across upgrades.

#### Executable choice and local compatibility (Q574–579)

Choose distribution for adopting projects first. Adapt the way we
develop klarch to that choice. Adopters ordinarily change pins rarely
and can arrange upgrades between undertakings. The owner sees eventual
removal of extension-only build needs as an opportunity to use a locally
installed, versioned executable independently of project rebuilds.
Retain the recommended Cargo route for now.

Use the command of the invoking worktree for dispatch. In this repository
the Cargo alias builds the local workspace's package. The CLI runs review
in that process. The principal checkout provides shared storage, giving
it no special authority to supply the executable. Distinguish the invoking
binary from the revision under review and its project guidance. Exercise
dispatch from a feature checkout whose binary differs from main.

Use /proc/self/exe for direct internal child launches on Linux, passing
the embedding prefix. Test the actual coordinator and runner across a
rebuild. Resolve this path in the process launching its own successor.
Passing it as the program to an intervening launcher would refer to
that launcher instead.

Version the persisted operation format separately from the executable
release. Permit compatible builds to cooperate across worktrees. Include
the meaning of stored actions, claims and continuation data when judging
compatibility. Identical SQL layouts alone cannot establish that two
executors agree on when a launch is safe. Local temporary state has
limited value across upgrades. Outstanding processes, leases and possible
paid launches still require reconciliation.

Coordinate incompatible changes across
worktrees sharing state. Finish or stop outstanding operations and
reconcile uncertain attempts before switching formats. Use an isolated
clone to develop an incompatible change while other work continues.
Avoid automatic migration of unfinished operations and per-operation
binary copies. Preserve available reports and recovery leads. Test that
an incompatible invocation cannot reset the shared worker count, reclaim
a live lease or retry an uncertain launch.

Give a useful diagnostic when the format is incompatible. Preserve
available evidence and identify which operations cannot continue. A
compatible build can resume work without reconstructing the exact binary.
The owner accepted the broader design principle P1a in
`path@knowledge-architect@docs/proposed-principles.md`. Track future
distribution choices in `issue@knowledge-architect@distribution-without-rust-extensions`.

### Learning from real work (Q580–584)

Make retrospectives discoverable in the handbook. An agent can suggest
one when the work offers particularly useful experience. Leave the choice
to the owner. Drop the automatic offer tied to particular session events.

Offer questions from which contributors can choose. Replace the standing
questionnaire and its required negative answers.

| Question | Examples |
| --- | --- |
| What helped? | A reviewer uncovered an important error. A representation made verification easier. |
| What hindered the work? | Preparing an operation took more effort than the investigation. |
| What went wrong or nearly went wrong? | An assumption failed or a dependency went unnoticed. |
| What could help elsewhere? | A transferable engineering technique, investigation method or opportunity for tooling. |

Preserve circumstances and consequences from actual work. A contributor
may be well placed to describe a difficulty while lacking the context
to design a remedy across projects. Accept a useful observation on its
own. Distinguish the observation from interpretations and leads. For
example, three requests for the same costly experiment could suggest
that readers could not find prior results. First check whether independent
reproduction served a purpose.

When assessing feedback, trace the cause before prescribing a change.
Did knowledge exist, reach the reader and influence their decision?
Examine what happens when someone follows the guidance faithfully.
Consider removing or relaxing a requirement, improving discovery,
offering an example or automating mechanical work. Accept residual
fallibility where intervention would cost more than it helps. A useful
practice can deserve a reference without becoming a shared requirement.
Keep the distinction between an observed result and a predicted benefit.

#### Preserving reports and learning over time (Q585–589)

The owner often sought feedback before releases to learn how newly
introduced methods worked. In their experience, offering a retrospective
at merge regardless of events, together with the compulsory questionnaire,
produced too many reports. Uniform processing made large batches expensive.
Keep collecting an observation independent of deciding when to act on it.

Separate audiences. A project may want local feedback on its own practices
and a contributor may want to share experience of the common methods or
tools. Produce either report, both or neither according to purpose. A
discussion and an immediate local improvement can suffice. Respect local
collection and archive preferences. For an owner developing both klarch
and adopting projects, feedback can reach the maintainer locally.

Use freely organized Markdown. Identify the circumstances and relevant
versions where known. Keep useful supporting evidence and qualifications.
Short identifiers can make it much easier for the owner to discuss several
observations. Offer them when helpful without requiring an identifier scheme.
Prepare a self-contained shareable account when appropriate. Keep private
project material local and obtain authorization before external transmission.

Preserve reports selected for the repository as frozen historical evidence
under the project's publication policy. Keep the report recognizable as
an account of the conditions at the time. Record later interpretations,
corrections and decisions separately. A local original can remain private
even when an approved extract enters Git.

Use ordinary investigation, design, issues and planning for intake.
Compare the reported conditions with the current version. Examine the
interaction of local and shared instructions. Look for independent
occurrences of a common cause across reports. Work by subject over time.
A large investigation can use a working document. Retire the compulsory
committed analysis per received file and per-finding outcome ledger.

Preserve the distinction between mistakes caught during work and problems
that escaped. Retire automatic escalation after a fixed recurrence count
and routine tallies of review rounds, repair commits and owner corrections.
Start a measurement with a decision it could inform. Identify observations
that could discriminate between explanations, collect them mechanically
where useful and preserve limits on interpretation. Reconsider collection
when its purpose disappears. Reconcile existing series and open issues
without invalidating observations made under the earlier procedure.

#### Keeping experience available for exploration (Q590–594)

Separate collecting reports, exploring them by subject, investigating
causes and improving the project. A question about review costs can draw
on many reports while leaving unrelated observations in each untouched.
Receipt creates no obligation to process or close a report.

In knowledge-architect, keep selected reports frozen in a tracked
collection so a fresh checkout can search them with ordinary tools.
This differs from occasional recovery of a transcript from Git history.
Keep an introduction explaining the provenance, purpose and limitations
of the collection. Treat the accounts as evidence of earlier circumstances.
Keep their original claims and citations out of current documentation
checks and the graph of maintained dependencies. Exercise a frozen report
quoting an obsolete identifier and a maintained entry with the same
broken citation. Keep the introduction itself under ordinary checks.

Recommend short identifiers within a report when they help someone
refer to observations in discussion. Invite targeted feedback on a
methodological experiment, particularly during real work before a release.
For example, ask which review preparation steps helped reviewers begin
investigating and which consumed effort without helping. Let the question
end with the experiment.

Leave the existing private collection in place. The owner is unsure
whether importing reports about substantially superseded methods is
worthwhile. Decide separately if a concrete investigation would benefit.
Do not infer authorization to publish from the choice of storage for
future reports. No automatic retirement schedule was agreed.

#### Retrospective collection in this repository (Q596)

Reuse `path@knowledge-architect@docs/retrospective-reports/`. Revise its
introduction and the local intake and project instructions together. Keep
the introduction checked. Put frozen reports in a separate reports
subdirectory. Try excluding that subdirectory from the walk when the
first report creates it. Check the effect on both search and validation.
