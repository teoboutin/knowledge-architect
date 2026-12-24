# Reading a partially converted record

## How can a project adopt the tools before it has reworked its record? `subject:record-migration-window`

A project may want the new handbook now and have hundreds of old
arguments to reconsider. Requiring both together would delay adoption
or encourage a mechanical conversion that nobody examined. Setting
`[project] legacy-records = true` opens a window in which selected old
forms still pass.

### The tree under inspection decides

Read the setting from the manifest of the tree being checked, including
the Git index or an earlier commit. A binary version, an installed
handbook or the current checkout would let one revision change how
another is judged.

One lookup reaches further. The commit that opens the window can cite
in its message a record it removes, and that record exists only in its
parent, whose manifest predates the setting. When the parent says
nothing, read its old registers for that message. The parent gains no
compatibility of its own.

### What the window lets pass

| Old form | What still applies |
| --- | --- |
| Design subjects without an internal heading | Areas, maps and identities follow the current layout from the first commit. See `design@check@design-layout-migration`. |
| Issues with Summary and Details sections | They keep the subsections and the kinds they used to have, including the retired `todo`, `deferred` and `design`. An issue in the new form uses the current kinds. |
| Separate registers of rejected alternatives and tripwires | Each stays addressable while its home exists. A component can empty one without leaving a placeholder. |
| A generated index left at the root of a file or plan register | It is ignored. Its path stays reserved after the window too, so an old listing can never be read as an entry. |
| Pointers to instructions that are no longer installed | They identify work for the inventory and count as no dependency. |

The checker cannot tell a new entry from an old one, so the same
allowances cover both. A pass during the window says less than it
will afterwards.

### Old plans have to be moved

The window never enables the earlier plan layout. We considered
letting both coexist, because active plans in Thaum held hundreds
of references to individual threads and arguments. The owner preferred
instructions for moving a plan by hand. A plan's material/ directory
can take the old directory intact, so the cost to an adopter is small
compared with maintaining a second representation in the model.

The checker recognises docs/plans/specs and docs/plans/milestones by
name. Both hold several plans, and neither name could belong to a plan now.
In an upgrade trial it judged each as one misnamed plan and advised
renaming it. That would have silenced the finding and turned the whole
collection into a single plan. It now gives the steps of the changelog
for each plan inside.

### Retired words stay reserved

After the window closes, `rejected` and `tripwire` still cannot name
a project's own register. An old citation would otherwise resolve to
an unrelated entry, or stop being recognised and vanish from the check.

### When can the support disappear?

Turning the setting off ends the window for that project alone. We
did so once and opened it again when internal headings became
a requirement, which is why it is on here today. The owner plans to
remove the support from the checker after the release of 0.13. How to
examine old commits that opted in is still open. See
`issue@model@retiring-legacy-records`.
