---
kind: observation
---
# A check of this repository takes twice as long as in November

Without the lints on ids, `klarch check` took about 241 ms on 22 November 2026 and about 450 ms on 25 December, on the same machine. Our Rust sources had
grown from 3.0 to 4.7 MB in between, and half of a check is spent parsing them. See `design@check@id-lints-cost-bound`.

Nobody has complained. It could matter where a check runs many times, as `commits` does over a long branch, and in a project much larger
than this one. On 26 December `commits` took 2.8 s over 5 commits, 5.1 s over 10 and 10.0 s over 20, although it judges the files of the newest one alone. It still reads
the tree of each to resolve the citations of its message. We have not measured a larger project.

## Leads

- Parse the Rust files in parallel.
- Reuse the parse of a file that did not change between two commits.
