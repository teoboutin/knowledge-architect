# Working with knowledge-architect

%% See `design@knowledge@contributor-familiarity` and `design@methodology@recognise-valuable-knowledge`.
The developers of knowledge-architect have observed a recurring problem
in projects developed over many agent sessions. Each change can make
sense in isolation, yet over time the project stops meeting needs that
earlier contributors took care to satisfy.

Imagine finding a conversion that looks redundant. Every current writer
already produces the new format. Removing the conversion simplifies
the reader and all the tests pass. Then a user tries to open a file
saved ten years ago.

The team may have promised that those files would remain readable.
The agent starting today's session wasn't there for that discussion.
Even the owner may have forgotten which part of the code keeps the
promise.

This project uses knowledge-architect to carry that understanding from
one contribution to the next. The **project record** is where contributors
explain commitments like this one and how the software meets them.
The **handbook** teaches ways to find those commitments, question
whether they still apply and preserve what you learn for the next
contributor.

## Reading the project record

A **register** collects one kind of knowledge. A **citation** gives you
a way to find an entry or a whole register.

To see what the owners want the project to achieve, run
`{{command}} show register@goal`. This lists the recorded goals with
their titles, citations and source locations. A new project may have
no goals recorded yet.

To read an entry, pass its citation to `{{command}} show`. You can
also open the source file directly.

| Citation form | How to read it |
| --- | --- |
| `goal@<id>` | The goal with this identifier. Goals belong to the whole project. |
| `design@<component>@<id>` | The design subject with this identifier in the named component. Look up the component in the project map below. |

A component groups work with its own design and issues. The component
name in a citation is an **anchor**. Other named locations can also
serve as anchors for the registers they carry.

`{{command}} check` checks the structure of the record and whether
recognised citations resolve. A citation can resolve even when the
conclusion drawn from it is wrong. If a comment cites a compatibility
policy to justify dropping an old format, read the policy and check
whether its conditions for ending support are met.

## Before changing the project

%% See `design@methodology@recognise-design-work` for the trigger.
%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy.
Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

Investigate before judging the scope. Decide what needs discussion
with the owner while they can still shape and understand the result.
Sometimes nothing needs discussion.

Read each applicable method when its occasion arises. Reuse guidance
still in context across activities. Return to it when circumstances
change or after an interruption leaves it unclear.

%% See `design@methodology@configured-workflow`. An agent can choose how to fulfil a responsibility.
| What the handbook gives you | How to use it |
| --- | --- |
| Essential responsibility | Fulfil it whenever its conditions apply. Look for an essential responsibilities section and explicit requirements in the instructions you receive. |
| Guidance | Choose techniques that suit the work. A reviewer might try to reproduce a suspected defect. |
| Capability | Choose a tool when it helps. If you use it, follow its operating conditions. |

## Essential responsibilities across activities

- Obtain independent review of every contribution before integration.
- Report consequential choices, limitations and unresolved concerns
  to the owner.

Essential responsibilities take precedence over guidance and local
principles. Personal instructions and outside skills can fill gaps.
If a standing instruction or request conflicts with a responsibility,
surface the conflict and explain what would be lost. Workers raise
it with the main session. Follow the responsibility unless the owner
has deliberately decided to depart from it in this case. Make that
departure explicit. Resolve any uncertainty about the owner's intent
with them before acting on the disputed point.

## Using project tools

Use `{{command}}` for project tools. Check the setup reference if the
build is unavailable.

Paid worker launches and irreversible actions need appropriate authority.
Permission to run tools alone grants no authority over project direction.
