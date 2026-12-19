# Make the handbook usable from the first session `##guidance-delivery`

Phases 4–5, with `item@agent-operations@handbook-generation`. Write the
common introduction, method catalog, reference leads and project additions.
Exercise them in the generated tree. The enabling slice owns the assembler,
installation and validation. Use the actual project introduction as a trial.

## Builds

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

## Claims

From the root file alone a contributor can identify the project's purpose,
the six activities, the current command and the locations of relevant roles,
project guidance and machine notes. No ordinary first read requires a build.
An occasional user can find the detailed setup reference. Someone returning
from implementation can tell when rereading a method would help.

## Fixtures

Compare an empty project introduction, this project's release constraints,
a local reviewer and a specialized method. Read both the raw edition and
the text a supported harness actually receives. Check missing or truncated
content without inferring agent comprehension from availability.

## Audit subjects

Revisit introduction boundaries, method selection, role discovery,
customization, local paths and the effect of replacing orientation.
Preserve crucial instructions when migration retires an old activity.

## Fails alone on

A technically current edition can still hide a capability or bury an
owner requirement. Have a new reader find the applicable advice unaided.

## Premises that expire

Recheck discovery and size after adding methods, moving constraints
or changing a harness entry limit. Revisit the catalog if references grow.
