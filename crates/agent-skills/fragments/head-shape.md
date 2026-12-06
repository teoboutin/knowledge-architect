%% The split of the rules on heads by act: `design@agent-skills@one-home-for-head-rules`.
**The deliberation is not copied into the head.** Where it is kept, and how a reader finds it,
is `skill@knowledge-architect-decision-recording@three-homes`.

A head is written **as if the design had always been so**. Present tense, no dates, no "formerly", no
account of the change. If you find yourself writing "we used to…", that sentence belongs in the
commit, and so does an opening that motivates a decision by describing the state before it.

Never list what cites a head: `{{command}} show design@<component>@<slug>` computes it.

%% Until a reference can name an entry of another project, `issue@check@cross-project-references`.
A decision that relies on the checker of this workflow states that it relies on the checker
working as intended. It cannot reference the checker's own decisions: a reference resolves only
against the project that holds it.

Give the decision a **slug anchor**: a short hyphenated name in backticks, prefixed with `##`. It
goes at the **end of a level-three heading**, the level the design register declares, so that the
outline reads as decisions under level-two subjects. **Every level-three heading in a design home
is an entry** and carries a slug: one without is a finding, so a heading that is section text sits
at level two or four. Nowhere else: a slug at another heading level, in a table cell, at the head
of a plain line, in the middle of a line or in a file that is not the design home defines nothing.
Outside a fenced block, `{{command}} check` reports it as a misplaced definition; a reference to it
resolves to nothing.
The slug is an id, unique in the design home.

**A list item is not a definition site either**, so a decision written as one bullet among several
carries no anchor and cannot be cited or found by `git log -G`. This is a constraint on the
document rather than a gap in the checker: **a decision worth a slug is worth its own level-three
heading**. When a section of bulleted arguments produces one, break it out of the list.

The statement comes first and the slug last, with no bold and no em dash between them, so that a
document outline reads as a list of decisions rather than a list of identifiers. The body follows as
ordinary prose.

%% Advice that binds no one: `design@agent-skills@nearest-rival-title-is-advice`.
**A title false of the nearest rival it beat tells the reader most.** A title that the losing
alternative would make true names a subject, not a decision: "The configuration is read once, at
start-up" is false of a configuration read again on every request, and "The configuration is read
with care" is true of nearly any rival. This binds no one: a title true of its rival is vague, and
vagueness alone does not mislead.

**A title states the rule that decided, not the list of what it admits today.** When a decision
admits members (fixes, kinds, verbs, sections, consumers), or picks a mechanism to meet a
requirement, the title states the property that admits a member, in the argument's own terms, and
the body names the members built as what the rule admits today. A count or a list in a title goes
stale at the next member, and every later member then reads as a change of the decision. A set
closed on purpose keeps its list in the title, with the sentence that argues the closure in the
body.

%% The test of a misleading title: `design@agent-skills@title-misleads-bar`.
**A title must not mislead.** A title misleads when a session acting on the title alone would do
what the body excludes: add a member the body does not admit, or take a scope its argument does not
argue. A title that leaves something out misleads only where what it leaves out narrows what the
title admits, as an exception or a limit does. A title states the core of the decision, and the
conditions that do not narrow it are in the body.

%% The property: `design@agent-skills@one-decision-per-head`.
**A head holds one decision**, by the test of one decision of the partition step. A title joined by
"and" over two decisions shows a bundle. Rewording the title to state both does not make them one. A
member of a set the title's rule admits is no decision, so a member missing from a title is no
finding.

%% The rule and its rival: `design@agent-skills@component-head-reasons-over-each-criterion`.
**The head that argues a Component's existence reasons over each default criterion and over the
signals against a split**, for a Component the default criteria of
`skill@knowledge-architect-component-creation@component-criteria` cover, whether it follows each
criterion or departs from it: for a criterion followed, why it pays here; for one departed from, the
argument against it here, or the cost accepted; for the signals of
`skill@knowledge-architect-component-creation@split-signals`, which were weighed against cutting it
out as a Component of its own, or against the split that made it, and why none prevails. A
criterion named with no reason, or a fact stated with no reason it pays, is not reasoned over. A
later session that weighs a split or a merge of the Component then meets the argument it has to
defeat.

%% The reading by direction: `design@agent-skills@ruling-read-by-its-direction`.
**A head is read against the position the owner was shown before it is written.** The title and
the body state the position as the owner saw it, in a plan document's thread or in the discussion of the bounded path. The position is read by its direction: a clause
that relaxes it, drops part of it or turns it can still meet every title test, and is still
not the position the owner was shown: it goes to the owner, as a change of the decision. A refinement within its
direction, stricter, more detailed or reworded, is the head's to state.

%% The rule: `design@agent-skills@title-misleads-bar`.
**The slug and the title do not mislead about the decision**: the slug is often the only part a
reader sees, in a citing document or in code, and the title is what a document outline shows. A
slug names the decision and need not carry its exceptions: it misleads only where it names the
rival, or a decision the head does not take. A slug or a title that misleads misinforms every
reader, or undermines the decision it names, so rename it even when that means rewriting every
reference in the project.

%% The list and its checks: `design@model@relies-on-list` and `design@check@labelled-lists-checked`;
%% its rules are here per `design@agent-skills@one-home-for-head-rules`.
**A head or a principle may end with a list of what it stands on**, labelled `**Relies on:**`: the
design heads and principles whose reversal would force it to be argued again. The list is the
entry's last block, a line holding `**Relies on:**` alone and then one bullet per entry, its
reference in backticks and nothing else. Each item is also cited in the body above the label, in the
sentence of the argument that says why the entry stands on it: the reason lives in the argument, and
the list only marks which of the body's citations are premises. Every other citation still claims a
revisit when its entry changes. The list is optional, and no other entry carries one.
`{{command}} check` reports an item that is not one reference to a design head or a principle, an
item the body does not cite, a list with no item, a list that is not the entry's last block, and a
list on any other entry.
