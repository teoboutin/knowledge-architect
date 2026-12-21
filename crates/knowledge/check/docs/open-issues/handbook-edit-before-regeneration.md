---
kind: observation
---
# A direct edit to a handbook page can disappear when following the repair advice

In a disposable project created with `klarch init --docs-only`, append
a sentence to the published Author chapter. The checker reports an
outdated generated file. Running `klarch generate` replaces the page and
loses the edit. Repeating the edit and running `klarch check --fix`
also removes it and reports success.

The generator owns the directory. Its output can be reproduced from
sources, but an uncommitted addition to that output may have no other
copy. Revisit the premise of `design@check@index-takes-no-dry-run`
and what contributors learn before editing or following the diagnostic.

## Leads

Explain where to edit at the point where a contributor chooses a chapter.
When recommending regeneration, help readers recognise a direct edit
and transfer it to a maintained source first. A committed copy is
recoverable. Consider the cost to ordinary regeneration before adding
any refusal. No evidence yet establishes how often this occurs.
