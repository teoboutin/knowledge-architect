---
kind: deferred
---
# `--redact` on `transcript list` and `transcript search`, if their output is ever committed

## Summary

`--redact` is an option of `klarch transcript show` alone, because only `show`'s output is
committed, as a plan document's transcript. The day the output of `list` or `search` is committed,
its private data needs the same redaction.

## Details

### What

`design@transcript@show-redacts-private-data` gives the option to `show` alone, on the premise that
`list` and `search` print for a reader in the session. The work, if its trigger comes: the option on
the verb whose output is committed, through the same rows, at each of its print sites, per
`design@transcript@redaction-at-the-print-sites`.

### Why it matters

A committed output of `list` or `search` would carry the home paths, the hostname and the
addresses that `--redact` removes from `show`'s, with no option to remove them, against the purpose
`design@transcript@show-redacts-private-data` serves.

### Trigger

A change to an installed text, or to this repository's own procedure, that commits the output of
`klarch transcript list` or `klarch transcript search`.
