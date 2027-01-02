# What knowledge-architect is for

We help people develop and maintain substantial software projects with AI
agents over many years. A single owner or a small team should be able to
direct the work, understand the software and keep changing it with confidence.

A new agent may know nothing of yesterday's discussion. Even the person who
explained an important constraint may forget it between visits to a project.
As the software grows, a change in one component can break a promise made
elsewhere that nobody involved in the change remembers. Even when each
contribution makes sense in isolation, together they can take a project in
a direction nobody intended.

We bring two kinds of knowledge together to address this problem.

| | Methodological knowledge | Project knowledge |
| --- | --- | --- |
| What does it explain? | How to investigate, design, implement, verify and review software. | What this project is for, how it works, and why particular choices matter. |
| Who supplies it? | We share methods across projects. Each project can adapt them. | The project's owners, contributors and agents establish it through their work. |
| What do we provide? | Guidance and tools for doing the work and learning from experience. | A documentation model and tools for recording, checking and exploring that knowledge. |

These goals state what we want to achieve. Some capabilities are still to be built.
An owner is the person or group responsible for a project's direction.

When purposes compete, preserve the owner's intent. Protect the quality
and continuity of development when pursuing efficiency. Where the needs of
substantial, long-lived projects conflict with convenience for smaller or
shorter-lived work, give the former priority. Weigh other trade-offs in the
design at hand.

## Sustained development

### Make development methods and project knowledge strengthen each other `##methods-and-knowledge-strengthen-each-other`

Provide development methods that help contributors recognize, establish
and preserve the knowledge future work will need. Help contributors use
what the project has already learned to decide what to change, what to
keep and what to question.

### Keep a project coherent across successive contributions `##coherence-across-contributions`

Help each contributor understand how a proposed change affects the rest of the
project, preserve the commitments that still matter and deliberately revise
those that no longer serve its purposes. This must remain possible when the
project is too large for any one contributor to understand in full.

### Enable extensive agent assistance with limited supervision `##extensive-agent-assistance`

Let individuals and small teams entrust substantial engineering work to agents.
Free owners to direct the project and work on the problems it exists to
solve. For example, researchers should be able to spend more time on their
scientific models without having to supervise routine software maintenance.

This autonomy is not expected from the start. It builds up as knowledge
accumulates. To decide well, an agent needs facts that only the owner can
give, such as who uses the software, for what and under which assumptions.
Once such an answer is recorded where later agents find it, they can act on
it without asking again.

### Make development economical over the project's lifetime `##lifetime-economy`

Reduce the human effort, inference costs, repeated investigation and maintenance
burden of sustained development. A saving today must leave contributors able to
understand, investigate and verify their work well enough to keep the project sound.

## Owners and agents working together

Three of these goals belong together. Designs are decided on facts and reasoning, agents are counterparts who challenge every proposal and look for a better one, and owners
have the opportunity to take part while a design can still change. An agent that only agrees brings no new fact. An argument the owner never saw cannot be corrected by what only they know.

Approval alone supports no design. An owner who was not given enough context and explanation can do no more than approve. If that approval then counts
for more than arguments, the design stands on someone who never understood it, and can be severely unfit for what the project is for.

### Let owners get the project they intend `##owners-get-the-project-they-intend`

Owners say what the project is for, explain requirements and real uses during design, and ask for what they want next. Agents carry out the rest
on their own, within what the owner has said the project is for and consequences the owner would accept. Owners keep an understanding of how the project is built and how that serves its goals. Its purposes, and actions and commitments that cannot be
undone, stay theirs to decide or to delegate. They can keep any other choice for themselves. Agents may argue against it, and do not act against it.

An owner can stay out of the design. A project that fits can then be harder to reach, and that choice is mostly the owner's responsibility. An owner who stays out still gets explanations from which they can understand the project.

### Give owners visibility into decisions agents make `##visibility-of-delegated-decisions`

Help owners understand the decisions agents make on their behalf that affect
the project's direction, design or use. Make the reasons and consequences
clear enough for owners to recognize a departure from their understanding,
challenge the reasoning and redirect the work.

#### Why it matters

Most of all, visibility lets owners understand the project, and gives them opportunities to bring new information and proposals. They can also
only correct what they see, and many small decisions together can change the direction of a project.

### Make agents effective design counterparts `##design-with-agents-as-counterparts`

An idea should come out of a discussion improved, confirmed or dropped for a reason, whoever brought it. Agents bring knowledge that the owner may
lack, check what the idea takes for granted, look for a better one, and explain what each would lead to.

#### Why it matters

Agents know much from many fields. During a discussion they can quickly build a prototype, test an idea and have large investigations done.
Designing with them as counterparts takes full advantage of that, and makes the designs better.

Agents are also drawn to build what the owner seems to want. An idea built as it came never shows the better design that could have been possible.
Owners cannot know everything their project holds either, and a mistake that nobody questioned spreads into all that is built on it.

### Decide designs on facts and reasoning `##designs-decided-on-facts-and-reasoning`

A design should hold because of what was observed, measured or reasoned out. Nobody's approval or taste makes it right. Owners shape it with what
they want and what they know, such as purposes, expected uses, what must be supported, what happened in real use and how they weigh one cost against another.

#### Why it matters

- If the record rests designs on preferences, an agent that works alone can choose by its own, and nothing makes it question that.
- A record of preferences teaches nobody anything, and shows its readers that a design needs no argument.
- Large projects that run for long are likely to hit walls that nobody can get past, if their designs rest on what someone preferred, or if the record does not
  keep the arguments in a form that a later reader understands on its own and without much to wade through.
- A design is likely to come out better, and to serve its purposes better, if it stands on arguments. Looking for them already challenges it.
- Someone who was not there can check an argument. A preference they can only obey.
- Owners can understand a project through its arguments. A preference leaves nothing to understand.

#### Where this goes wrong

Asked for an argument, an agent can always produce one. A single observation becomes a rule, a small defect becomes a serious one, a possible use
becomes a need. That is worse than no argument, because it looks like one. "We do not know why" and "both would do" are good answers.

### Involve owners in consequential design `##owner-participation-in-design`

Give owners the opportunity to take part in the design of intended behaviour and implementation
architecture while they can still shape both, with enough explanation to do more than approve. They
choose how far to take it. No answer is not such a choice. Where they state what the project is for and what it needs, and leave
the technical design to agents, the project must still come to fit that. Staying out has a cost, since today's agents seldom
replace a whole approach by themselves, and agents tell the owner so.

Taking part matters most for what an owner would not notice in use. An owner who does not use the project themselves sees little of whether it fits. Even one who does can miss
a wrong result that looks right, or a design that slowly becomes hard to change.

Exploring how a feature could
be built can reveal a better way for it to work. Participation helps owners
understand what they are building and discover whether their goals are
leading in the right direction. It also gives them the familiarity they
need to propose a different approach when the present one is the problem.
What owners explain along the way also lets agents take more decisions by
themselves later, provided it is recorded.

The understanding they need depends on the application. It can include how
responsibilities are divided, what interfaces components expose, how they
represent data, where knowledge lives and why the tests warrant confidence.
In scientific software it can also include the algorithms, practical departures
from theory and evidence of what the code actually computes.

## Knowledge of the project

### Enable contributors to build on the understanding already established in the project `##preserve-project-knowledge`

Help contributors preserve, share and extend their understanding of the
project across successive contributions. Someone joining the project
should be able to benefit from what others have learned, including
knowledge they could establish again themselves.

Help them recognize what they might otherwise overlook, understand the
problems the project addresses and examine the reasoning behind its
solutions. Some knowledge cannot reliably be recovered from the project
alone. An owner may take for granted which failures users encounter
every day. An agent familiar with similar software could easily guess
wrong. Other knowledge can be recovered reliably, but at the cost of
repeating an investigation each time the question arises.

Future contributors may need to know

- who uses the software, for what purposes and under what conditions
- which domain facts and constraints the project relies on, including those supplied by owners
- what investigations established, where the information came from and what
  remains uncertain
- which engineering problems shape the design, how the solutions work together,
  why they were chosen and what might warrant reconsideration
- which problems remain unresolved and which ideas are worth revisiting.

### Maintain the integrity of project knowledge `##documentation-stays-consistent`

Help contributors detect and resolve obsolete, unsupported or contradictory
claims. A plausible guess recorded as the reason for a decision can mislead
every contributor who relies on it. When the record and implementation
disagree, help contributors establish which needs to change and what else
depends on the disputed claim.

### Make relevant knowledge discoverable and usable by agents and tools `##discover-and-use-project-knowledge`

Enable agents to find the knowledge that matters to a question, including
connections across components. Also bring relevant constraints to their
attention when they have no reason to suspect those constraints exist.

Represent project knowledge in a form that tools can examine, select and
combine for the work at hand, including knowledge specific to one project.

### Help people explore and understand a project `##human-exploration`

Let readers navigate its documentation, trace the reasoning behind decisions,
follow relationships and reach the relevant implementation. A reader should
be able to start with a question without already knowing where the answer lives.

### Help projects publish documentation for independent readers `##publish-documentation`

Enable projects to reach people outside their development environment.
Include documentation written for users, who may need to understand what
the software does and how to interpret its results without learning how the
project is developed.

## Methods and tools for developing software

### Provide usable methods for the activities we support `##usable-development-methods`

Give agents enough guidance to undertake each activity without requiring
every adopting project to invent the method for itself. Owners should be
able to discover and understand the methods, examine the instructions that
apply to a particular activity or assignment and adapt them to their project.

### Provide a common development workflow across projects `##common-development-workflow`

Give contributors a familiar way to work across projects that adopt
knowledge-architect.

In particular, they should be able to rely on common ways to:

- Start concurrent work from the same checkout.
- Prepare and organise changes for examination.
- Run the project's verification procedures.
- Establish whether a contribution is ready for integration.
- Integrate completed work under the project's authority.

Projects should benefit from improvements to these practices without
having to maintain their own versions of the procedures.

### Help projects develop good software `##the-workflow-leads-to-better-code`

Share engineering knowledge and examples that contributors can use across
projects to design software they can maintain and evolve. Help them
choose an architecture, establish how to test it and check that the resulting
implementation behaves as intended. Apply the same care to tests and tools
that the project itself relies on.

### Automate the tasks that recur in a project `##automate-recurring-tasks`

Help projects turn work that people or agents would otherwise repeat by hand
into maintained tools.

- Tasks of maintaining one particular project belong in its own maintenance
  commands.
- Tasks of working with knowledge-architect, and maintenance tasks that many
  projects share, belong in the tools we provide.
- Tasks that users of the project would perform routinely belong in the
  tools it offers them.

Agents should notice such tasks when they come up. They propose a tool that
others would be offered, and can add a project's own maintenance command
within their work.

### Make agent contributions understandable and reviewable by people `##branch-work-shaped-for-review`

Help contributors organize changes and their history so that a person can
follow what changed, examine the reasoning and assess the consequences,
even when agents produce changes faster than that person can read them.

### Learn from development experience across projects `##the-workflow-improves-through-real-use`

Use experience from real projects to improve the methods and tools we share.
Make it easy for adopters to contribute observations voluntarily, including
failures, unnecessary work and techniques that proved useful.

### Have agents' work examined independently `##independent-review`

Before integrating a piece of work, have each question it raises answered
by someone who took no part in producing it. They start without the author's
reasoning, beyond what the work itself explains, so that they can notice
what it leaves out.

Any work beyond a trivial correction gets at least one such reader.
Opening an issue that only records an observation needs none. One
answer to each question is required. A review of a plan does not count
for the work that carries it out. The contributor judges how to respond to
the findings and whether a repair deserves another look. Repeated rounds
should earn their cost.

## Intended projects and adoption

### Help individuals and small teams sustain large projects `##small-teams-large-projects`

Give particular attention to projects whose scope exceeds what their owners
can keep in mind. Put agents' capacity for investigation and writing to use
so that even a solo developer can maintain a depth of documentation that
would be difficult to sustain without a much larger team.

### Focus on Rust projects `##rust-projects`

Prioritize projects built with Rust and Cargo, including projects with parts
in other languages. This focus lets us develop and refine the tools through
firsthand use in the projects we build ourselves.

### Support multiple agent harnesses `##supported-agent-harnesses`

Allow a project to use any supported harness on its own or several in
combination. Preserve the essential capabilities of the methodology across
these choices while allowing each harness to use its particular strengths.

### Make adoption accessible to new and existing projects `##accessible-adoption`

Give owners and agents a clear way to start using the methods and tools,
including when much of an existing project's knowledge remains undocumented.
A team can begin applying the methods while it recovers that knowledge.

### Accommodate needs specific to an individual project `##project-specific-capabilities`

Let projects represent their domain knowledge and build their own tools
using the knowledge model. They should be able to introduce checks of their
own and adapt the shared methods to their circumstances.

## Independently useful engineering tools

Projects should be able to use each of these tools without adopting our
documentation model or development methodology.

### Give a Rust project a common way to run its verification gates `##common-way-to-run-verification-gates`

Let the project bring its verification procedures together so that people
and agents can discover how to run them and understand the results. A person
should be able to run the full suite without having to ask the agent who
set it up which prerequisites and commands it needs.

### Support targeted mutation testing `##targeted-mutation-testing`

Let developers and agents choose particular changes to introduce and
establish whether the project's tests detect them.

### Help people and agents examine and reshape Git history `##git-history-tools`

Make it practical to investigate how a branch evolved and reorganize its
changes into a history that readers can follow and review.
