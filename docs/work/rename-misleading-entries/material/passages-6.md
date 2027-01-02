# Share 6: the passages that cite 29 entries

Read at ca6ecd21a. All 29 entries were read whole, and each citing passage with the lines around it (at least seven before and three after, and the whole subject where that did not settle it).
I read 83 places outside the generated files and docs/work/. `cargo klarch show` and `git grep -F` agree, except that `git grep` also finds five places in crates/testing/tests/, which `show` does not read. I did not look at the generated copies.

28 of the proposed names are kept, one is changed, two titles change and three passages need an edit. No place has to keep an old name: none is a quotation, a released changelog section or sample text.

## Name changed

`design@check@inputs-are-gathered`, from `run-inputs-are-never-built-by-hand` to `a-new-run-input-breaks-no-caller`.
"Never" is false. The unit tests inside the check crate build `Inputs { .. }` by hand, for example crates/knowledge/check/src/check/agents.rs:108, src/check/generated.rs:309 and src/check/registers/tests.rs:141.
Only code outside the crate cannot, since the type is `#[non_exhaustive]` (src/check/mod.rs:142). The new name says what the entry is for. It agrees with its title, "Adding an input should not break every caller", and with the comment on the type, "A new input then breaks no caller".
`cargo klarch id` reports it free.

## Titles changed

- `design@query@query-depends-on-no-check`: "Reading the record needs none of the checks" becomes "Query builds without the checker". Lookups refuse while the first three phases have a finding, per `design@query@inventory-before-validation`.
- `grounding@cargo-reader@pin-change`: "Which binary runs after a pin changes" becomes "`cargo run` updates the lock file after an edited pin, before the program starts". The entry measures the lock file and the inner run, and does not say which binary runs.

No text in the repository outside docs/work/ and the headings themselves repeats either old title (`git grep -F` on their first words).

## Edits

1. crates/knowledge/model/docs/design/prose.md cites `design@model@at-span-candidate-rule` for the use of a placeholder in an illustration. `design@model@a-reference-is-live-in-every-prose` explains that.
2. crates/knowledge/docs/open-issues/which-relations-should-guide-knowledge-selection.md cites `issue@check@citation-regime-over-any-pinned-text` for a quotation of our own record. `issue@check@a-quotation-beside-a-reference-is-not-checked-against-its-entry` is about that.
   The new name would make the mismatch visible, since it says "external text".
3. crates/testing/tests/dependency_rules.rs repeats the misleading title in a comment. This one is the least necessary.

Edits 1 and 2 replace the citation itself, so the rename has nothing left to change there.

## Left alone, for you to judge

- `files-found-first-maps-give-the-order` is true, but can be read as "the files found first". `maps-order-the-files-that-discovery-finds` is free if you want it. I kept the agreed name.
- `broken-citation-says-which-part-failed`: strictly the finding says it, and not the citation. It misleads nobody.
- `what-cargo-allows-across-crate-boundaries` does not mention the two example projects, which the title still does.
- `cargo-metadata-when-locked-or-offline` does not hint at the last point of the entry, where a package's files are. crates/testing/tests/changelog_command.rs:8 cites it for that point, and the entry supports it.
- The title of `issue@check@citation-regime-over-any-pinned-text` is as obscure as its old name ("citation regime", "any pinned text"). It is not false, so I propose none.
- `design@model@frontmatter-subset` and `design@check@checker-source-literals-are-data` declare reliance on entries of this share (`grammars-not-prefixes`, and for the second also `at-span-candidate-rule`). The support is thin, and not wrong.

## Noticed outside the task

- The text of `design@check@inputs-are-gathered` overstates in the same way. "Checks, writers and an extension's tests all start from it" and "A new field then changes the code that reads it and nothing else" leave out the unit tests of the crate, which have to be changed for each new field of `Inputs`. Not repaired here.
- names-a.md reports that anchors.md cites `design@model@what-the-model-represents` wrongly. That citation is no longer there.

## Not checked

- Whether the measurements in the grounding entries still hold, or whether the issues are still open in the code. For `tree-rs-mixes-work-layout-and-declared-paths` I confirmed that the named functions are in tree.rs.
- Nobody tried the names on a reader who had not seen the entries.
