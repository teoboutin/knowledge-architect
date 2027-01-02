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

`issue@query@a-review-can-miss-a-removed-warning` needs the same comparison for marked headings.

## Wait for experience with the summary of the record

Before a merge, agents tell the owner which entries changed, per `design@methodology@owner-told-which-entries-changed-before-a-merge`. A command could make sure that none is forgotten. On 30 December 2026 we
compared the first two such summaries with a script. They missed 1 of 27 changed entries. Both came from the session that had just made the changes, on small branches. A long branch or a compaction is the harder case.

The owner wants some experience first, for these reasons.

- A tool that compares the record across commits has to handle a past commit that it cannot read, and other cases of that kind.
- They do not need the summary to be exhaustive, and a command could make it look more essential than they want it to be.
- The records of a branch end up in one commit. A session that forgot what it touched can read that commit.

## A design to start from

```text
cargo klarch list --changed [--base <rev>]

new           design@<component>@malformed-rows   What should the import do with a malformed row?
removed       issue@<component>@silent-loss       Rows disappear without a sign
retitled      design@<component>@result           old title -> new title
text changed  design@<component>@averages         How are averages computed?
```

- It compares with the point where the branch left main and includes uncommitted edits, as `search --change` does. So entries that others merged since do not appear.
- "Text changed" can be a comma or a reversal, and the output should say so.
- Over 20 commits of December 2026, 67 of 80 changed entries kept their title. Two lists of titles, such as `list --at <commit>` would give, miss all of these.
- `list` has to read the record at an older commit. The code that does it is in `path@check@src/commands/history/tree.rs`, which Query cannot use. How much would have to move is not established.
- If the older commit cannot be read, it should refuse, since a partial list would look complete.
- `search --change` knows the edited entries already and could print them all. It is cheaper. It does not recognise removed entries, and is experimental.
