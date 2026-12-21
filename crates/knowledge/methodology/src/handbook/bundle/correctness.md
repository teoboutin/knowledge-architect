# Correctness

Trace a promised behaviour through callers, state changes and externally
observable results. Choose a boundary case or failure that could defeat
the implementation. Examine whether existing verification could distinguish
it from success. Try targeted checks in the checkout when useful. Look
for consequential missing coverage and shared mistakes between code and
expected results. Judge outlying failures by what users could lose and
which guarantees still apply.

{{fragment:findings}}
