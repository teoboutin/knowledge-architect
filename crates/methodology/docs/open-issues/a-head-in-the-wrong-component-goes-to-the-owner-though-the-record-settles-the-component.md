---
kind: question
---
# When does moving a decision between Components require the owner?

## Summary

Audit allows settled repairs. Check Component moves settled by placement rules against reserved removals and authority.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A design-record audit puts on the owner list every head it finds in the wrong Component. The
Component a head belongs to is settled by a recorded rule, so the owner is asked a question the
record answers. Should the move of such a head be applied in the audit's branch instead?

## Details

### What

decision “audit-outcomes” sends to the owner "a head in the wrong Component", in the
same sentence as "which side of a contradiction wins". Its first rule says
"An edit that changes no ruling of the owner is applied in the audit's branch", and a move of a
misfiled head changes no ruling of the owner. The same sentence cites
decision “questions-go-to-their-authority”, which gives the session what the record
settles. Which Component owns a head is settled by
skill “knowledge-architect-decision-recording / owning-component”.

The outcome stays with the owner, and decision “design-record-axis-judges-the-component”
argues why the axis judges a head's Component,
not why the outcome goes to the owner: no head argues that.

A move can still bear on the owner: a head whose Component is uncertain under
skill “knowledge-architect-decision-recording / owning-component”. That case may justify the owner
list for some moves and not others.

### Why it matters

`principle@scope-of-a-decision` has agents decide, by argument, what the record
settles, and the owner decide the rest. Each misfiled head an audit finds is one more question the owner
answers that the record already answers. The head also contradicts itself: its first rule applies
the move, and its list of owner outcomes holds it.

### What would close it

A design discussion, under skill “knowledge-architect-design”, that either keeps the outcome with
the owner, on an argument the head then states, or applies the move in the branch where
skill “knowledge-architect-decision-recording / owning-component” settles it. The outcome table of
skill “knowledge-architect-project-audit / finding-outcomes” and the head are then rewritten to match.
