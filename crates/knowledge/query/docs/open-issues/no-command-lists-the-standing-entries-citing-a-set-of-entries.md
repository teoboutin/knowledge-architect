---
kind: opportunity
---
# No command starts from a range of commits to list what cites the entries it changed

A changed premise can make a citing sentence false even when all references still resolve. `show` takes several
entries and names the entry that holds each reference, but the reader has to work out which entries a branch
changed and then give their citations. `show --references-only` then lists the uses without the texts. A text that cites several of them appears once under each.

Two reviews found such a sentence in one milestone here, after a change that kept the slug of the entry it cited. In November 2026
a session looked up 19 decisions and grouped the files that cite them by hand.

On 25 December 2026 a change left three issues with false statements, and two of them name a file it edited. See `habit@agents@leaves-an-issue-behind`. The reviewer of
the record is now told to search for the edited designs and files with `git grep`, and collects them by hand. A command that starts from the range could cover both.

A contributor can overlook an affected explanation if they forget one of the entries they changed. A
method source or Rust comment may have no enclosing entry. Its file and line still matter.

## What we agreed to try

The owner agreed in December 2026 to try such a command with the reviewer of the record first. It takes a change and gives two lists: what is linked with anything the change touched, and
what resembles it by its words, as `klarch search` ranks. `grounding@knowledge@what-a-change-makes-false` has what each list would have reached. Two things speak for a trial before a general recommendation. The first list has 66 entries for the median
change, which invites skimming, and false lines stayed although a tool had printed them to the author's session, where we do not know whether they were read. The shape of the command is still to be shown to the owner. No new
relationship comes with it, per `issue@knowledge@which-relations-should-guide-knowledge-selection`.

- Show the sentence that cites, grouped by the changed entry, and mark the entries that the change edits already.
- Start from the changed functions too, through the designs that comments near a changed line cite.
- An author may be served better by one entry or one function at a time.
- When an entry that only resembled the change turns out to matter, its reader knows why. See in the trial whether that is a good moment to write the citation or the reliance that was missing.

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
