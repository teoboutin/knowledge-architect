---
kind: design
---
# A `rejected` entry could sit, with its slug, under the design head it lost to

## Summary

The owner proposed keeping each `rejected` entry, with its slug, as a subsection of the design head
whose nearest rival it is, in place of a `rejected` home apart from the design home. The owner
judged that the arguments for the separate home have mostly lost their force, and that the change
is not needed now; it needs work in the checker's model.

## Details

### What

Today a design not kept is an entry of the Component's `rejected` home, a heading register of its
own, each entry cited by the heads whose argument covers it, per
`design@check@rejected-register` and `design@agent-skills@rejected-citation-direction`. The
proposed shape keeps each entry as a heading under the head it lost to, with its slug, so every
citation of `rejected@<anchor>@<id>` keeps resolving and the migration of the existing entries is a
move of text. The arguments the owner gave, in the design discussion of the branch that pruned this
repository's record by the entry tests:

- Reachability: a separate register helps a reader little, since a grep has to know what it looks
  for either way, and `klarch show` prints a head whole with the entries it cites.
- The context-free grep: a grep of the design homes for what a design says could return the
  description of a rejected design without its context; the planned search function of `query`
  would weaken that argument, and it is not designed yet.
- Reversal: a reversed head would become a subsection of its successor, which is simpler than a
  move between two homes.
- A head of absence changes little.
- Shared rivals, a `rejected` entry cited by several heads or by a head and a principle, is the one
  argument the owner judged still holds for the separate home.

The shape would change, beside those two heads: `design@check@orphan-rejected-entry`, since an entry
under its head is reached by containment, not by a citation; `design@model@a-slug-elsewhere-defines-nothing`,
since the entry's slug would sit at another level of another register's home; and
`design@agent-skills@new-slug-refused-by-design-or-rejected-entry`, since the design and the
`rejected` slugs would share one home. `issue@query@the-rejected-entries-a-selected-head-cites-yield-few-act-verdicts`
bears on the same reading.

The re-entry point: the design of the search function of `query`, or the next change to the model of
the `rejected` register, whichever comes first.

### Why it matters

The separate home is what let a pruning remove a head and leave the entries it cited with no citing
head, a defect the checker reports and the session then has to resolve entry by entry. Under the
proposed shape, the entries a head holds leave or stay with it. It strains
`design@check@rejected-register`.

### What would close it

A design discussion that keeps the separate home, with the arguments above answered and recorded
in `design@check@rejected-register`, or that moves the entries under their heads, planned with the
checker's model changes and the migration of every `rejected` home.
