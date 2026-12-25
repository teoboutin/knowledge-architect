---
kind: defect
---
# Moving checker crates makes earlier Rust fixtures look like project records

Checking an earlier tree should still recognise the checker's own test strings as data. The checker knows them by the directories built
into its binary, per `design@check@checker-directories-are-compiled-in`. An earlier commit can hold the same crates under other
paths, and its test strings are then read as definitions and references of the project. An ordinary move of a directory thus interferes with
`design@check@every-commit-judged-by-the-tip-checker`.

We met it on 21 December 2026, when check, model, query and methodology moved under knowledge. `commits` over the commit
before the move stopped with 174 findings, while a checker built at that commit passed it. To see it today, commit a tree where crates/knowledge/model has another
name, with the manifest following, and judge that commit with the checker built before. On 25 December it reported 112 findings in Rust files, such as
slugs in the tests of src/tree/tests.rs.

## Leads

- Match the linked libraries to earlier declarations through the identity of component and package. Check how that would
  tell an unrelated package apart, and that ordinary source stays covered.
- Handle moves while integrating the branch.

Consider how often projects move the checker or their extension crates before adding machinery for this case.
