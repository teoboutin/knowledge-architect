# Correctness

Trace a promised behaviour through callers, state changes and externally
observable results. Choose a boundary case or failure that could defeat
the implementation. Examine whether existing verification could distinguish
it from success. Try targeted checks in the checkout when useful. Look
for consequential missing coverage and shared mistakes between code and
expected results. Judge outlying failures by what users could lose and
which guarantees still apply.

Follow evidence wherever the question leads. Seek a case that would
overturn the apparent conclusion. Give locations and explain what the
evidence establishes, who is affected and why it matters under the
project's conditions. Distinguish demonstrated defects, risks, design
disagreements, unanswered questions and optional improvements. A proposed
repair is a separate judgement. Say what you examined and what remains
uncertain. A review can find nothing to change.
