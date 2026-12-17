---
kind: design
---
# No audit pass reads only the entries a change of the rules affects

## Summary

Selective audits on a pin move need justified subset selection and evidence of coverage beyond full-axis runs.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A version that changes the rules recorded content must meet, other than a change no record that met
the old rules can fail, names an audit axis's section in its Migration entry, per
decision “audit-triggers”, and that axis reads its whole corpus. A change that affects a
few entries of one kind then costs every adopting project a pass over all of them. Should a
Migration entry be able to name a pass narrowed to the entries the change affects?

## Details

### What

The instance: the change that named the grounds for a Component, recorded in
decision “component-cut-grounds”, changed a default criterion that each head arguing a
Component's existence reasons over. Its first draft had the Migration entry name "The design-record
axis", whose pass reads every design head, principle and rejected design of a project, for a
few paragraphs of the Component heads. The change took an exception of
decision “audit-triggers” instead, argued on the occasion that reads those heads. The
next change of the rules may have no such occasion.

The second instance: the test of one decision of decision “one-decision-per-head”,
stricter than the test it replaced in one case, two choices that share a nearest rival where one
needs a premise of its own. Its Migration entry names "The design-record axis", the whole pass. No
narrowed pass applied: the heads that case splits are found only by running the partition step on
every head, the pass's own work, so a pass narrowed to the affected entries would select every head.

The third instance: entry test 1 read on whether a reversal keeps a Component's function and the
contract, per decision “entry-test-1-reads-function-and-contract”, and the recording tests
of a `rejected` entry without their test on an interface, per
decision “losing-alternatives-filter”. Its Migration entry names "The design-record axis",
the whole pass: no head records which entry test admitted it, so the heads that rested on the old
test 1 alone are found only by judging every head again, and a narrowed pass would select every head.

The fourth instance: entry test 2 counting a head as a site only where its argument stands on
the decision, which its `**Relies on:**` list marks, and a prohibition as a site, the new entry test 4, and the definition of evidence that cost
work to obtain, per decision “entry-test-2-counts-the-sites-of-one-reason” and
decision “evidence-that-cost-work-cannot-be-derived-again”. Its Migration entry names "The
design-record axis", the whole pass: as in the third, no head records which test admitted it, so a
narrowed pass would select every head.

The fifth instance: the record gate of decision “record-gate”, which every head and every
`rejected` entry passes before the placement tests and the doubt test. Its Migration entry names
"The design-record axis" and "The agentic-workflow axis", each whole: the gate applies to every
entry and to every statement of agent-facing text, so a pass narrowed to the entries it affects
would select every one.

The sixth instance: a text of the project's own that restates no installed instruction, not even in
one sentence, per decision “project-text-restates-no-installed-instruction”. Its
Migration entry names "The agentic-workflow axis", the whole pass: a sentence of a project's text
that restates an installed instruction is found only by reading each project text against the
installed text, the axis's own work, so a narrowed pass would select its whole corpus; the scoped
`CLAUDE.md` files the same head binds are outside that corpus, per
decision “workflow-axis-corpus”, and no pass reads them.

The suspected mechanism, in one sentence: an audit axis's method selects its corpus by the kind of
entry, never by the rule a change touched, so a Migration entry can trigger only a whole axis.

The re-entry point: the design discussion of the next change whose Migration entry would name an
audit axis's section.

### Why it matters

A pass whose cost is out of proportion to what it changes is the cost
`rejected@methodology@head-repaired-only-when-touched` keeps open as a doubt on the owner's reading
time, and an owner who finds it too long may skip it, leaving the record under the old rules. It
strains decision “audit-triggers”.

### What would close it

A decision recorded in decision “audit-triggers” or the audit method: either a Migration
entry may name a pass narrowed to the entries a change affects, with how that selection is stated
and checked, or the whole-axis pass stays, with the reason.
