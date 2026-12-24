# Records of an earlier version

## Why is there no mode that keeps old records passing? `subject:record-migration-window`

Version 0.12.0 kept rejected designs and tripwires in registers of their own.
A project that upgrades can have hundreds of old arguments to reconsider. While
we prepared 0.13 a setting, `legacy-records`, let the old forms pass until
someone had done that. We removed it before any release had it.

### What the setting could not do

We cut a project out of our own at version 0.12.0, with 95 decisions and 40 old entries. A script upgraded
it with the setting and without it, and judged no argument. The
layout of design, plans, principles and grounding had to change first in both,
and `check` showed only part of the work until then. After the squash the tree
no longer had the setting, so `commits` read the old parent in the same way.

What it did help with was reading. Without it, each old entry stopped `check`
before it judged a citation, and `generate` refused. The remedy was to stop
treating an old entry as damage.

### What we gave up

With the setting the same project passed `check` once its layout was converted, with the 40 old
entries and 95 subjects without internal headings still to do. It could have been merged in that state. Now it cannot pass
until someone has judged them all. The main branch stays on 0.12 until then, or its checks fail.
That is a real cost for a project that cannot keep a long branch open. The owner recommends such a branch for the migration
anyway. If an adopter cannot work that way, look at this again.

### An old home is reported and hides nothing

`check` names each home that is still there, with everything else that is wrong, and
the other commands work. The finding asks someone to read the file before deleting
it, because its reasons were meant to move into the designs. It stays until the
file is gone. Judging the entries alone would let a file pass once someone had
stripped their identifiers.

Entries in such a home define nothing. A citation of one is reported where it is
written, which gives the list of explanations to revisit.

The checker recognises docs/plans/specs and docs/plans/milestones by
name. Both hold several plans, and neither name could belong to a plan now.
In an upgrade trial it judged each as one misnamed plan and advised
renaming it. That would have silenced the finding and turned the whole
collection into a single plan. It now gives the steps of the changelog
for each plan inside.

### Retired words stay reserved

`rejected` and `tripwire` cannot name a project's own register. An old citation would
otherwise resolve to an unrelated entry, or stop being recognised and vanish
from the check.

### Old plans have to be moved

A plan's material/ directory can take the old directory intact, so the cost to an
adopter is small compared with maintaining a second representation in the model.
The owner preferred instructions for moving a plan by hand.
