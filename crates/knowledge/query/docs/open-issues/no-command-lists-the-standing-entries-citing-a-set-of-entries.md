---
kind: opportunity
---
# No command starts from a range of commits to list what cites the entries it changed

A changed premise can make a citing sentence false even when all references still resolve. `show` takes several
entries and names the entry that holds each reference, but the reader has to work out which entries a branch
changed and then give their citations. A text that cites several of them appears once under each.

## Experience with earlier tools

The owner-authority milestone had two routing reviews find a citing
sentence made false by a change that kept its slug. The retired worklist
command marked entries citing a seed during search. That helped one
consumer of this information. A maintainer asking what a change affects
can still use the same relationship independently of search.

In the 2026-11-02 component split retrospective, C1 reported running `show` on 19 decisions in a loop and
grouping the files by hand. `show` has since learned to answer for all of them in one call. The
grouping across answers is still by hand.

## Why it matters

A contributor can overlook an affected explanation if they forget one of the entries they changed. A
method source or Rust comment may have no enclosing entry. Its file and line still matter.

## Leads

Derive the targets from the subjects that differ between two revisions, or merge the citing sites of targets
that a reader gives. Preserve the target each site names when grouping the results by the entry that holds them.
See `issue@knowledge@which-relations-should-guide-knowledge-selection`.

## Which entries differ between two commits?

No command says it. The listings read the working tree, and `commits` judges a commit without listing its entries. Someone wants to see the entries that were
created, removed or retitled, and also those whose text changed under the same title, which a comparison of titles misses.

In November 2026 a session of another project listed every design subject at two commits with `grep`, then sorted and compared the
lists. Its first sort ran under the wrong locale and gave a wrong list without an error. Another session proposed an option `--at <commit>` on
each listing. That would still leave the comparison to a script.

`issue@query@warning-outline-for-review` needs the same comparison for marked headings.
