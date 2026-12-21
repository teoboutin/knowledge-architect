# Working with knowledge-architect

%% See `design@knowledge@contributor-familiarity` and `design@methodology@recognise-valuable-knowledge`.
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
| `grounding@<component>@<id>` | The finding with this identifier in the named component, including the conditions under which it was established. |

A component groups work with its own design, grounding and issues. The component
name in a citation is an **anchor**. Other named locations can also
serve as anchors for the registers they carry.

`{{command}} check` checks the structure of the record and whether
recognised citations resolve. A citation can resolve even when the
conclusion drawn from it is wrong. If a comment cites the design of
the importer to explain an empty field, check which instruments the
explanation covers. A second instrument might use a different convention.

## Where knowledge goes

Start with the question you need to answer. Open the usual path below
or pass the register citation to `{{command}} show`. For design, grounding and
issues, start from the component or location in the project map.
Use `{{command}} anchors` for exact register paths and custom locations.
Grounding, issue and plan directories can be absent while empty.

| Reader's question | Knowledge | Where to start | When to revisit it |
| --- | --- | --- | --- |
| What must the project achieve, and for whom? | Goal | docs/goals.md · `register@goal` | A proposal puts a commitment at risk. Use [foundations](handbook:references/foundations.md) to bring the conflict to the owner. |
| How should we reason about a recurring choice? | Principle | docs/principles.md · `register@principle` | An exception exposes a limit or suggests a better way of deciding. |
| Under what conditions can we rely on this approach? | Operating assumption | docs/assumptions.md · `register@assumption` | Experience calls a premise into question. Check which designs depend on it. |
| What did someone observe, measure or report? | Grounding | Component's docs/grounding/README.md · `register@<component>@grounding` | The source changes or conditions differ. [Investigate](handbook:methods/investigate.md) whether the result still applies. |
| Why do we handle this problem this way? | Design subject | Component's docs/design/README.md · `register@<component>@design` | A premise, use or solution changes. Reopen the [design](handbook:methods/design.md) to see what the old solution protected. |
| What still needs attention? | Issue | `{{command}} issues` across the project · usually docs/open-issues/ or `register@<anchor>@issue` for one location | New evidence changes the diagnosis or the concern is resolved. [Update the record](handbook:methods/record.md). |
| What are we trying to do and how far have we got? | Working document | docs/plans/ · `register@plans@plan` | A choice settles or the approach changes. Update the [plan](handbook:methods/plan.md). |
{{discovery-rows}}

In the importer example, a survey might establish what the instrument writes.
The design can explain why a scientist needs to distinguish gaps from
corruption. A nearby comment can lead the next editor to that explanation.

## Before changing the project

%% See `design@methodology@recognise-design-work` for the trigger.
%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy.
Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

An **activity** is a kind of work that a handbook method addresses.
Several activities can be in progress together. For example, while
designing a change you may continue investigating and start recording
what you have learned.

%% See `design@methodology@configured-workflow`. An agent can choose how to fulfil a responsibility.
| What the handbook gives you | How to use it |
| --- | --- |
| Essential responsibility | Fulfil it whenever its conditions apply. Look for an essential responsibilities section and explicit requirements in the instructions you receive. |
| Guidance | Choose techniques that suit the work. A reviewer might try to reproduce a suspected defect. |
| Capability | Choose a tool when it helps. If you use it, follow its operating conditions. |

## Before editing

Keep the principal checkout available for other sessions. Each task
needs its own working files, index and branch.

%% See `design@methodology@procedure-replacement`.
{{fragment:concurrent-work}}

**If this project integrates changes locally**, concurrent development
is safe only when everyone shares one principal checkout and its linked
worktrees. Independent clones have independent branches, even on the
same machine. Agree on a shared integration point with the owner before
starting concurrent development across clones.

## Essential responsibilities across activities

- Work with the full text of the applicable methods in context,
  including project additions. At the start of an activity, read any
  applicable method you do not already have in full.
%% See `design@methodology@record-searched-before-the-work`.
- Investigate before judging the scope of a change or deciding how to act.
  As the work evolves, investigate consequential new choices before
  relying on them. Knowledge already in context can be sufficient.
- Involve the owner in consequential design choices while they can
  still shape and understand the result. Sometimes investigation shows
  that nothing needs discussion.
- Preserve what future contributors will need to understand, use or
  reconsider the work.
- Verify the result against its intended use. Choose checks that can
  expose the failures that matter here.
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

%% See `design@methodology@guidance-selection`.
### When to read a method again

Reuse complete, current methods already in context as you switch
activities. If you have only part of a method or its instructions
have changed, read it again before continuing that work.

Prefer a direct file reader when available. Check the returned range
and any truncation notices. Some tools show both ends and omit the
middle. If you get a preview or a partial result, read the missing
ranges before relying on the chapter.

After context compaction, identify the activities you are continuing.
Restore the applicable methods unless their full text is still present.
A summary may preserve a decision while omitting the conditions under
which you should reconsider it.

Use references for deeper help as needed. For example, if a test
repeats the calculation it checks, [test oracles](handbook:references/oracles.md)
can help you find an independent comparison.

## Using project tools

Use `{{command}}` for project tools. Check the setup reference if the
build is unavailable.

Paid worker launches and irreversible actions need appropriate authority.
Permission to run tools alone grants no authority over project direction.
