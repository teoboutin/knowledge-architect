# Records of an earlier version

## Why is there no mode that keeps old records passing? `subject:no-mode-lets-old-records-pass`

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
That is a real cost for a project that cannot keep a long branch open. We recommend such a branch for the migration
anyway, so that it can recover past knowledge and leave the record in good shape. If an adopter cannot work that way, look at this again.

### An old home is reported and hides nothing

`check` names each home that is still there, with everything else that is wrong, and
the other commands work. The finding asks someone to read the file before deleting
it, because its reasons were meant to move into the designs. It stays until the
file is gone. Judging the entries alone would let a file pass once someone had
stripped their identifiers.

Entries in such a home define nothing. A citation of one is reported where it is
written, which gives the list of explanations to revisit.

### A live file keeps its name

Suppose a journal keeps the papers it turned down in `rejected/`. Taking every path
of that name for an old home would advise its editors to delete live files. The
manifest cannot tell the two apart. A location had to name these registers in
version 0.12.0, and by the time its files are judged the name is gone from the list.

So the checker reads what is there. An old home holds a heading that ends in an
identifier, or is titled as version 0.12.0 titled it: “Rejected designs” or
“Tripwires”, alone or with the component's name. All 32 homes of our own records at
that version had such a title. A path where the project declares a register or
another component or location is never an old home.

Two mistakes remain possible. A home whose title changed and whose identifiers were
all removed passes in silence. A live file that happens to be titled “Tripwires” is
reported, so the finding also offers another name as the way out.

### Working documents and collections of plans have old names

The checker reports docs/plans/, where 0.12 kept its working documents, once
and before anything else about it. See `design@model@working-documents-live-in-docs-work`.

It also recognises directories called specs and milestones in docs/work/, where
moving docs/plans/ whole would put them. Both hold several plans, and neither name
could belong to a working document. In an upgrade trial it judged each as one misnamed plan and advised
renaming it. That would have silenced the finding and turned the whole
collection into a single plan. Both findings now give the steps of the changelog
for each plan inside.

### Retired words stay reserved

`rejected` and `tripwire` cannot name a project's own register. An old citation would
otherwise resolve to an unrelated entry, or stop being recognised and vanish
from the check.

### Old plans have to be moved

The material/ directory of a working document can take the old directory intact, so the cost to an
adopter is small compared with maintaining a second representation in the model.
So we give instructions for moving a plan by hand.

### Some old commits of ours need an old program

Many commits of our main branch from December 2026 have the key `legacy-records` in their
manifest. The current program refuses it, so `commits` cannot judge the files of one. Build the
program from such a commit to examine it.

## An old pointer must not find a new meaning `subject:retired-instruction-kinds-stay-reserved`

Up to version 0.12.0 we installed skills, agents and a primer for Claude, and a record
could cite a section of any of them, or of the CLAUDE.md at the root. The handbook
replaced those files and supplies nothing to cite.

Suppose an old passage cites a skill called “release steps” and the project
now has a design subject with the same name. Reading the citation as the design would
make it resolve and hide the fact that its reader arrives somewhere else.
Ignoring it would be just as quiet. The words `skill`, `agent`, `primer` and
`instructions` therefore remain reserved at the start of a citation, and no
register or component can take one as its name. A citation that begins with one is
reported in every tree, whatever harnesses the project serves.

### What a citation of an instruction could have been for

A handbook page tells a contributor how to work. It can change for every
project at the next upgrade, so it cannot justify a decision made in one of
them. When one of these pointers turns up, ask what it did for its reader.

| What the pointer did | What serves it now |
| --- | --- |
| Gave the reason for a local choice | A record of this project that makes the argument |
| Sent someone to a procedure | The name of the activity, or a link where the project writes navigation |
| Repeated advice the reader already has | Nothing |

The checker reports the pointer and leaves the choice to a contributor. An
entry with a matching name is no evidence that it makes the same argument.

### Why nothing reads the old files any more

Version 0.13.0 still resolved such a citation in a tree without the handbook, against the
files that 0.12 had installed there. That let `commits` judge each old commit with the instructions
it contained. It could help only a project that had converted the rest of its record and kept
the old installation. A tree of 0.12 itself stops earlier, on its plans or its design files. We knew
of no such project, and the upgrade we recommend adopts the handbook first. So we removed the reader in
December 2026.

The old files are now ordinary documents of the project. One with a slug on its headings is
reported until somebody deletes it, as the changelog of 0.13.0 asks. In a project that has adopted the handbook
that was already so.
