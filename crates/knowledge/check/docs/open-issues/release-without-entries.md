---
kind: defect
---
# A release without entries makes a later valid bump look wrong

A project releases 0.2.0 with a minor entry, then 0.2.1 with no
user-visible changes. Under `design@model@absent-version-section`
it omits the empty section. A patch entry for 0.2.2 now draws a
finding that the patch should have produced 0.2.1. The checker
compares adjacent recorded headings, which need not be adjacent
releases. The same ambiguity affects several crates sharing one
version when none owes an entry.

Our own `design@knowledge-architect@changelog-entries` allows changes
that owe no entry. Before advising projects to alter an already
published version or reclassify the change, establish what evidence
could distinguish a skipped heading from a genuinely wrong bump.
See `design@check@changelog-bump-check`.

Listing the later version under `[changelog] unclassed` silences the finding today.

## Lead

For a patch, accept any higher patch number under the same first two numbers. The check would then miss a patch number skipped by mistake.
The owner has to choose between the two.
