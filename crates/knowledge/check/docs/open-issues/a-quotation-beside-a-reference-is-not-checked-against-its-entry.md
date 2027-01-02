---
kind: opportunity
---
# A quotation beside a reference is not checked against the entry it cites

A text quotes an entry and cites it. The entry is reworded and keeps its slug, so the citation still resolves and `check` passes. The
quotation now attributes to the entry words it does not hold, and a reader who trusts it acts on a rule that has changed. This works
against `goal@documentation-stays-consistent`. In November 2026 a session found three design subjects that quoted a goal in words it no longer
had. Without a check, one finds such a quotation only by reading every text that cites the entry.

A lint could take a paragraph with one citation and a quotation, and check that the quoted words are a run of the entry's text. The lints on
ids would go on leaving quotations alone, under `design@check@quotation-read-by-no-id-lint`.

Count first how many quotations stand beside a citation here, and how many of them quote something else or paraphrase. A lint
would refuse those wrongly. Nobody has counted, and the count may show that a lint does not pay.

If you try a matcher, test a repeated word, and compare the edges at the likely position of the whole passage. An earlier checker compared whole
words, and nearly every agent that used it failed at first, mostly on a last word without its punctuation, per
`grounding@methodology@what-record-searches-by-many-agents-missed-and-cost`. When a quotation lacked the punctuation at its edge and the same word appeared elsewhere, it could report the word as out of order.
