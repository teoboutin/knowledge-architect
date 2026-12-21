# Operating assumptions

These are conditions that several parts of knowledge-architect rely on.
They tell contributors when they can use a design with confidence and
what to reconsider when circumstances change.

Some capabilities need a particular condition to work. Other choices
favour a common situation while still allowing for exceptions. A project
working outside one of these conditions may still benefit from the parts
of knowledge-architect that apply to it.

## People and agents

### The main agent can exercise independent engineering judgement `##independent-engineering-judgement`

We rely on the main agent to sustain complex work, follow instructions,
investigate unfamiliar subjects and weigh competing designs. In particular,
it can recognize when an instruction leaves a choice open, seek the facts
that distinguish the alternatives and explain what remains uncertain.

It can delegate narrower tasks to less capable agents and judge whether
their findings warrant reliance. For example, it can check a reviewer's
claim against the code and decide whether the proposed repair fits the
project's actual operating conditions.

These capabilities let us leave room for judgement in the methods we
provide. If agents otherwise suited to the work repeatedly miss clear
instructions or accept unsupported findings, revisit what the methods
leave to them and how we divide work between agents and tools.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `orchestration`
- `agents`
- `cli`

### A contributor may start without any knowledge of earlier sessions `##no-prior-context`

A new agent can arrive with no prior conversation. Even an owner returning
to a project can have forgotten the circumstances of a decision.

This limits what project orientation, planning and knowledge preservation
can leave to memory. If someone needs a previous participant or a private
conversation to understand a standing commitment, examine what the project
record lacks or makes too difficult to find. Access to an earlier exchange
can still help investigate how that commitment came about.

**Applies to:**

- `*`

### Routine agent operations can proceed independently `##routine-agent-access`

We expect adopters to provide working conditions in which agents can
investigate, edit and verify software without waiting for a person to
authorize every routine operation. Owners choose the permissions and
isolation appropriate to their environment.

Delegated investigations and unattended mechanical steps rely on this
condition. If routine operations regularly stop for intervention, examine
the environment and the access the operation actually requires. Consider
whether the operation asks for more access than its purpose warrants.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `agents`
- `orchestration`
- `worktree-pool`
- `cli`

### The project can identify who decides a reserved question `##identifiable-authority`

We expect a project to have a person or group able to establish its
direction and settle the choices it reserves. Authority can vary with the
question. The person in a conversation may need to consult someone else.

Design, setup and decisions about irreversible actions rely on being able
to reach the appropriate owner when a decision is needed. An answer can
take time. A question may remain open indefinitely if the owner sets the
work aside. Work that depends on the answer can wait while independent
work continues.

If contributors repeatedly cannot identify who can decide, or owners give
incompatible directions, examine how the project assigns authority and
communicates decisions.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `create`
- `cli`
- `orchestration`

### Owners and agents cooperate in pursuing the project's purposes `##cooperative-participants`

We design for owners who engage in good faith. They can challenge an
agent's reasoning, reject its proposals, change priorities, forget a
constraint or end a discussion without warning. An owner can also decide
that a question is no longer worth pursuing.

We also expect agents to pursue the work in good faith. We can
give reviewers the instructions from the revision under review.
They can still misunderstand a brief or overlook a defect. We need
independent judgement and safeguards against accidental interference.

The owner recalls early methods accumulating instructions about
how to proceed if an owner refused or changed direction. Designing
for an adversarial owner drew attention away from understanding
what the owner wanted.

Good faith lets us rely on ordinary discussion to clarify intent and correct
misunderstandings. It leaves no basis for treating silence as agreement
or assuming that an owner catches every mistake.

The methods need a useful response when cooperation pauses. They need
not extract an answer or keep a process moving against the owner’s wishes.
If work repeatedly stalls even with willing participants, examine what
the method asks them to do and whether progress really depends on an
answer.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `orchestration`

### One main session usually coordinates a piece of work `##main-session-coordination`

In the owner's experience, most ordinary investigations, design discussions
and changes fit within one main conversation. It can span interruptions and
context compactions. Several sessions may work in parallel on separate
questions, and each can delegate to independent workers.

That gives a piece of work a natural point of coordination. The main agent
can bring questions to the owner, combine findings and decide what to
preserve. The journal can start with this session and its workers. Most
reviews can begin there too. We can avoid asking every agent to maintain a
separate account of progress or reconcile its observations with every other
session in the checkout.

A long branch can span many such conversations. A discussion can move to
another session. Preserve what a successor needs and check which earlier
exchanges are actually available when reviewing the work. Neither duration
nor session identity establishes that the evidence is complete.

Revisit coordination, handoff and journal discovery if several main sessions
regularly have to direct the same change together, or if recovering earlier
work becomes a routine obstacle.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `journal`
- `execution`
- `orchestration`
- `agents`
- `transcript`
- `cli`

## Development environment

### Projects using the development workflow keep their work in Git `##git-development`

Our development workflow relies on Git to identify revisions, compare
changes, provide independent checkouts and recover earlier material.
A project without Git would need other means of supplying those capabilities.

File discovery also depends on Git. The checker needs to know which
files the project tracks even when an ignore rule matches them.
If we take on a project without Git, revisit that selection alongside
planning, review, worker isolation and historical investigation.
An independently useful tool can have narrower requirements.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `git`
- `check`
- `create`
- `model`
- `worktree-pool`
- `history`
- `orchestration`
- `cli`

### The ordinary development history is linear `##linear-development-history`

We expect changes to reach the main branch in a linear sequence. This lets
us design the ordinary integration and review procedures around that sequence.

Some operations have stricter requirements on the particular range they
handle. For example, rewriting a sequence of commits can require each commit
to have exactly one parent even where an inspection tool can read a merge.
Each operation needs to establish the conditions it relies on before it
changes history.

If merge-based development becomes a use we want to support, reexamine
how we identify the changes under review, check their history and prepare
them for integration. A merge elsewhere in the repository need not affect
those operations.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `git`
- `history`
- `check`
- `gates`
- `xtask`
- `cli`
