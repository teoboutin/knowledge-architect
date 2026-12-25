---
kind: opportunity
---
# No command ranks record entries by keyword matches

The owner proposed ranking entries by how closely they match a list of keywords, as a more efficient search than a grep of the project. They
reported expecting it to reduce further the risk of relying on searches and reviewers.

`klarch list` finds the entries of a register whose title or headings have every word, in no order of closeness.
For words in the text a session greps the project, which misses an entry whose words differ from the search's.

Which keywords to use, how to measure closeness and whether to offer such a search at all remain open. Discuss the design before
building a command. The owner wants to propose a generic search, see
`issue@query@no-command-searches-a-phrase-across-line-breaks`. They did not mention ranking there, so ask whether it belongs to it. `path@knowledge-architect@docs/roadmap.md` asks to compare lighter exploration with the review of a whole register before
investing in ranking.
