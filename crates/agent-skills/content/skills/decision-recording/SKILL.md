---
name: knowledge-architect-decision-recording
description: MUST use before writing into a design home, the principles home or a rejected home, whatever the activity — a decision about how the project or one of its Components is built, including anything its intended consumers may depend on — in order to decide whether it earns durable text at all (most implementation choices do not) and where that text lands. Covers when recording happens, the reversal check that comes before everything else, which Component owns it, the split between the design home, the rejected designs and history, what earns a head, what a head holds and how it is shaped, where a head is written and how a slug is renamed, and how a premortem's causes become tripwires.
---

# Recording a decision

Scope: turning a decision about **what we build** into durable text. Whether it earns durable text
at all, when it is written, which Component owns it, what goes in the design home, what stays in
history, and which of a premortem's causes become tripwires, and when.

Not covered here: **having** the discussion (`skill@knowledge-architect-design`);
**writing the spec or the milestone document** that carries a decision until its work lands
(`skill@knowledge-architect-planning`); **parking something undecided**, and writing a tripwire's
entry (`skill@knowledge-architect-issue-tracking`). A decision about the agent configuration itself
is both this and `skill@knowledge-architect-agent-configuration`: that skill owns how to write the
configuration, this one owns where the argument lands.

## When recording happens {{slug:when-recording-happens}}

**A decision is recorded when the work that implements it lands, not when it is decided.** A
design home holds built intent: the design as built and its reasons, against which the code is
checked. A head written before the code exists would report a defect in code nobody has written.
While the work is open, the decision is unbuilt intent, and the spec or the milestone document is
the only place it exists, on the main branch or on the work's, except on the bounded path of
`skill@knowledge-architect-design`, which builds it in the change that decided it and records it in
that change's commit message. Writing it into the design homes from there is
the **harvest**, and it happens in the change that lands the work.

A decision that no work implements, such as a policy, and that is not part of any spec, is
recorded when it is made: there is no implementing change to wait for. The second entry test of
`skill@knowledge-architect-decision-recording@what-earns-a-head` admits it, as a decision that no code and no text of the project states.

%% Its reason: `design@agent-skills@unruled-default-recorded-at-the-harvest`.
**A default awaiting the owner is built as written, per
`skill@knowledge-architect-plan-execution@working-a-slice`, and recorded at the harvest like any other
decision**: a head's text does not depend on the owner's ruling, since an approval is no ground. A
ruling that picks another shape is a repair, landed as
`skill@knowledge-architect-review@what-review-leaves` says.

## Does it reverse something already recorded? {{slug:reversal-check}}

{{fragment:reversal-check.md}}

## What earns a head {{slug:what-earns-a-head}}

{{fragment:function-and-contract.md}}

{{fragment:head-entry-tests.md}}

{{fragment:new-member-routing.md}}

## Where the consumer interface is recorded {{slug:consumer-interface-record}}

%% The record is `design@agent-skills@consumer-interface-recorded-in-heads`, the status line
%% `design@agent-skills@crate-status-line-cites-the-interface-head` and the re-exported item
%% `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`; a ruling by scope,
%% stated here alone, is admitted as the owner's choice over an item-by-item opt-in.
**A project records its consumer interface, as the section on what earns a head defines it, in
design heads, each argued from its goals.**

- The root's design home holds one head listing the Components in the consumer interface, and in a
  Rust project the crates, each argued from the goals that name its intended consumers and their use.
- A Component only part of which is in the consumer interface holds a head saying which part. A
  ruling by scope, such as "every item of this module", is admitted.
- An item a crate in the consumer interface re-exports is in the consumer interface at the
  re-exporting path, the one its consumer uses, with every method a consumer can call on it
  there, whatever crate holds the method's code, except, on a type that is no trait object and
  dereferences to none, the methods of a trait only an internal crate makes nameable.
- Each crate states its status in one line that cites the head, as
  `skill@knowledge-architect-development` says.

## Which Component owns it {{slug:owning-component}}

{{fragment:owning-component.md}}

## A principle, and the standard it meets {{slug:principle-standard}}

{{fragment:principle-standard.md}}

## A decision approved with no argument {{slug:unargued-approval}}

%% Without the search, a batch approval of an unargued default gives a head with neither an argument
%% nor a ground, per `design@agent-skills@heads-stand-on-argument`; the nearest rival, recording the
%% approval as it stands, is that head. The cost is one search per unargued default. It is this
%% skill's, since recording is the last point before a head exists.
**A decision approved with no argument is argued before it is recorded.** Before a head is written
from a decision that no argument for it, no rival and no cost stand behind, such as a default
approved in a batch, search for the arguments for and against it, its costs and its rivals,
and record what the search finds. When the search leaves the rivals equal, put the fork to the
owner as a tie. The owner's choice is then recorded as the owner's ranking, in the weak form of a
fork's choice, per `skill@knowledge-architect-decision-recording@head-shape`.

## Three homes, split by function {{slug:three-homes}}

{{fragment:three-homes.md}}

%% The record and its rival, the record's contents stated in the design skill, read when the path
%% is chosen and needed at the commit: `design@agent-skills@bounded-path-records-in-the-commit-message`.
**The record of the bounded path** goes in the message of the commit that writes the decision's
design entry, or, for a decision that earns none, of the commit that implements it, or, where
neither exists, where `skill@knowledge-architect-review@what-review-leaves` puts a record carried by
a message. It holds:

- every thread with its proposer, its final state and the ground of its closure: its argument, or
  the owner's word recorded by what it brings, per
  `skill@knowledge-architect-decision-recording@head-shape`;
- the arguments on each side, and the owner's rulings, attributed;
- each decision the threads gave, partitioned and recorded in its line, with the mapping of each
  thread to its entries, per `skill@knowledge-architect-decision-recording@head-writing`;
- the rivals that lost, with their reasons;
- every premortem cause with its outcome, and the acceptance criteria;
- the class of `skill@knowledge-architect-design@bounded-work`: for each change a user or a
  dependent can observe, the sentence that admits it, each migration instruction, and each reading
  of a contract or a function stated as the session's own;
- the lines of `generated-lines.md` that the grounding's record search wrote, which the review
  before the merge reads.

## What a head holds and how it is shaped {{slug:head-shape}}

### What a head stands on

{{fragment:head-ground.md}}

{{fragment:reading-a-ground.md}}

{{fragment:attribution.md}}

### What else a head holds, and how it is shaped

{{fragment:head-shape.md}}

## How a head is written {{slug:head-writing}}

{{fragment:decision-partition.md}}

{{fragment:head-writing.md}}

## The current design {{slug:current-design}}

In the Component's design home, `register@*@design`: one file, or a directory once the file is too
long for a session to read whole in one pass. The directory shape changes no cluster of the record
search, which a split of subjects below changes. In the directory shape the decision goes in the
subdocument owning its subject, never in the directory's `README.md`, which is the head and the
index. A new subdocument is linked from that index, `[title](file.md)`, the target relative to the
README, conventionally one bullet per subdocument.

{{fragment:subject-split.md}}

**What a head holds and how it is shaped is `skill@knowledge-architect-decision-recording@head-shape`.** The template:

```markdown
### <The decision, stated as a sentence> `##<slug>`

<The shape, present tense. Then the standing argument, per `skill@knowledge-architect-decision-recording@head-shape`.>

<Optionally, where the head stands on other heads or principles, its `**Relies on:**` list, per `skill@knowledge-architect-decision-recording@head-shape`.>
```

The slug is an identifier. Code comments, tripwires, other documents and `git log -G` all cite it,
so **renaming one means rewriting every reference in the same change.** Grep before you rename.

## Rejected designs {{slug:losing-alternatives}}

{{fragment:losing-alternatives.md}}

## Recording a premortem's tripwires {{slug:ruled-tripwires}}

%% Who records and when: `design@agent-skills@tripwire-recording-authority`.

A premortem names causes. **At the end of the work that implements the
decision**, the session judges each surviving cause by the standard below, on the wording the cause
has then: on the full path of `skill@knowledge-architect-design`, at the harvest; on its bounded
path, in the commit that records the decision. A parked thread's tripwire is judged the same way, and so is a tripwire anything else names, such
as a recurring acceptance criterion, written in the change that records its decision or in a later
one.
**It writes each cause that passes with the decision it guards**, in the tripwires home of the
Component that owns that decision, so the decision's head exists before the tripwire that names it,
and **lists every cause with its outcome**, a dropped one with the condition it fails, in its turn's
"Decided" section and in the record of the work: the harvest's commit message, or the bounded
path's commit message. No cause is put to the owner, who reads the work and contests any outcome with a
goal, a fact or an argument.

**A recorded tripwire's wording, scope and removal are the session's**, judged by the standard
below and listed under "Decided": it is reworded while it watches the same cause, and removed when a
condition excludes it, the commit naming the condition. A removal on the doubt's weight alone is the
owner's, since it rests on the owner's own weighing of what the owner would see. A parked thread
whose question the owner deferred records no decision: its cause is the trigger of a `deferred`
issue instead. The entry's lifecycle is `skill@knowledge-architect-issue-tracking`.

{{fragment:tripwire-admission.md}}

{{fragment:tripwire-standard.md}}

## Before you finish {{slug:before-you-finish}}

```sh
{{command}} check
```

Every reference you wrote must resolve.

Then run the final check of `skill@knowledge-architect-decision-recording@head-writing` on each head you wrote.

Then, for each attribution of the owner the change writes, in a head or in any other record, read the owner's words beside it, from
the plan document's committed transcript or the session's, and check that it keeps their scope and every hedge, as
`skill@knowledge-architect-decision-recording@head-shape` asks.

Then apply the tests of `skill@knowledge-architect-decision-recording@what-earns-a-head` again to each decision of the change, and to each
head it writes or extends, now that every text of it is written: a site the change itself wrote counts, a skill of the project's own or a head whose
`**Relies on:**` list names the decision included. A decision judged while its texts were still being written misses the second site the
same change adds.

Then, for each head the change edits, whatever the edit, run `{{command}} show` on it and read
every text that cites it, and re-read the head's whole body, its argument included, against the
change; repair in the change each text it leaves false. A reference is a claim that its text is
revisited when the entry changes, and an edit that keeps the slug dangles no reference, so no check
reports a citing text it made false.

Then re-read what you wrote against the head you replaced: **rewriting argued text is where
fidelity gets lost.** If you cannot restate a rejected design as strongly as it was written, you
have not understood it well enough to move it.
