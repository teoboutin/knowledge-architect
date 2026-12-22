# Interpreting an audit inventory

## What must a complete audit list account for? `subject:audit-inventory`

An audit of the design record divides every subject among its readers.
Suppose one heading has lost its identifier. A list built from the
recognised entries is one subject short and looks complete, so nobody
reads the subject that most needs attention.

### Keep the doubtful items in sight

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `design@query@tripwire-guards-no-rejected-entry`
  The guarded entries shown beside a tripwire follow this rule.

`audit_inventory` in `path@query@src/audit.rs` refuses to answer until the
first three phases succeed. It then gives every item with its location,
before the caller leaves anything out. Design subjects follow the order of
the components and their maps. Principles and assumptions stay with their
subject, because their reasoning is there.

Two kinds of older entry need more care while a project is converting its
record. Rejected alternatives follow the links of their README, and files
that no link mentions come last. A missing link may be the defect an
auditor should find. A tripwire comes with the entries it guards and their
locations. One whose guarded entry has disappeared is marked and kept,
since it is a likely candidate for removal.

### No command uses this list today

The audit workflow that called this function has been retired, and only
its tests call it now. Someone auditing the design can use
`klarch partition design`, which follows the same order and refuses
a register with a missing identifier. See
`design@query@register-partitions`. The considerations above apply to any
list that claims to be complete. Whether to keep the function is open.

### The inventory accepts a relation to a missing subject `tag:implementation-gap`

The first three phases do not examine what an argument relies on. The list
is returned even when a declared premise has no target.
`principle@validate-before-exploration` asks for that to be repaired before
anyone is given an assignment. See
`issue@knowledge@validate-record-for-exploration`.

## What does an older tripwire protect? `subject:tripwire-guards-no-rejected-entry`

Projects converting an older record may still have **tripwires**. Each
describes an event that should make someone reconsider a decision. Before
changing a decision, a maintainer can ask `klarch tripwires --guarding`
which of them watch it.

### A citation can point to the response

A tripwire often cites more than the decision it watches. It may name the
alternative to try again if the event occurs, the issue to reopen or another
tripwire. Counting all of these as guarded would tell an auditor that the
project depends on a design it turned down.

The listing leaves out issues, other tripwires and `rejected` entries. It
counts everything else a tripwire cites in the record, such as goals,
designs and the entries of a project's own registers. The kind of the cited entry stands in for the author's
intention here. It cannot tell a decision being watched from one mentioned
in passing.

### This lasts as long as the conversion

A current record explains what might reveal a failing premise beside the
argument, under a heading marked as a warning. The separate registers are
readable only during the window described in
`design@model@record-migration-window`, and this rule can go with them.
