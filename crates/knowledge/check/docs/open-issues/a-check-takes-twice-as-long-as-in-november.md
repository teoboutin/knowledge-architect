---
kind: observation
---
# A check of this repository takes twice as long as in November

Without the lints on ids, `klarch check` took about 241 ms on 22 November 2026 and about 450 ms on 25 December, on the same machine. Our Rust sources had
grown from 3.0 to 4.7 MB in between, and half of a check is spent parsing them. See `design@check@id-lints-cost-bound`.

Nobody has complained. It could matter where a check runs many times, as `commits` does over a long branch, and in a project much larger
than this one. We have not measured either.

## Leads

- Parse the Rust files in parallel.
- Reuse the parse of a file that did not change between two commits.
