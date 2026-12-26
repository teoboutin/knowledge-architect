---
kind: opportunity
---
# Which entries differ between two commits?

No command says it. The listings read the working tree, and `commits` judges a commit without listing its entries. Someone wants to see the entries that were
created, removed or retitled, and also those whose text changed under the same title, which a comparison of titles misses.
`search --change` finds the entries that a branch edited, and prints only those that something cites. It does not say which are new or gone.

In November 2026 a session of another project listed every design subject at two commits with `grep`, then sorted and compared the
lists. Its first sort ran under the wrong locale and gave a wrong list without an error. Another session proposed an option `--at <commit>` on
each listing. That would still leave the comparison to a script.

`issue@query@warning-outline-for-review` needs the same comparison for marked headings.
