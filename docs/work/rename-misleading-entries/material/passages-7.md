# Share 7, 26 entries

Read at ca6ecd21a. I read all 26 entries whole and the 83 places that cite them (found with `git grep -nF`, compared with `cargo klarch show --references-only` for five entries). Result: 22 proposed names stand, 4 changed, 2 titles changed, 3 passages to edit. `keep` is empty for every entry. I found no quotation, released changelog section or test sample that holds an old identifier. Neither the old nor the new names occur as another entry's identifier (`git grep -F`, docs/work left out).

## Names I changed

| Entry | Proposed before | Now | Reason |
| --- | --- | --- | --- |
| `design@knowledge@explicit-knowledge` | tools-select-only-declared-meanings | declare-a-meaning-so-tools-can-select-it | "Only" is false by the entry. Its section "When readers need every item" asks tools to select a subject "even ... whose author forgot to identify it", by its heading level. What it teaches throughout is "To select a meaning reliably, give authors a way to declare it". |
| `design@knowledge@choosing-structure` | which-distinctions-the-model-carries | when-the-model-should-carry-a-distinction | The proposal announces a list of what the model carries. The entry has none. It gives the questions to ask before adding a field, class or relationship. |
| `issue@knowledge@the-documents-do-not-render-as-a-site` | no-viewer-to-explore-or-publish-the-record | explore-the-record-and-publish-documentation | What is to be published for outside readers is mainly documentation for users, which the issue says "is not shaped like a record for developers". The new name follows the title. |
| `design@check@tripwire-horizon-unchecked` | watch-for-a-sign-without-a-schedule | keep-the-sign-of-a-tripwire-not-its-schedule | Without the word "tripwire" nobody can tell what the entry is about. Its reader is converting a record of version 0.12. |

These four are my judgement and nobody has compared them further. The first is the only one where the proposal contradicts the entry.

## Titles I changed

- `design@check@rejected-register`: "Where does the comparison with a rejected alternative belong?" The present one asks why a retired register once existed. The entry answers where the reasoning goes.
- `issue@check@a-submodule-is-a-project-of-its-own`: "What is a submodule to the project that holds it?" The present title, "..., or nothing, and the tool has no model for either", is wrong for the second answer. The entry says that an `exclude` row already does what that answer needs. This one is less pressing.

## Edits

1. `crates/knowledge/model/src/scan/tests.rs`, above `a_quotation_silences_its_own_text_and_nothing_past_its_paragraph`. Wrong citation. The rule on an unclosed quotation mark is in `design@check@quotation-read-by-no-id-lint`, and the plain-word entry does not mention it. After this edit one citation fewer names `plain-word-lint`.
2. `crates/knowledge/model/docs/design/paths-and-links.md`, near line 392. It tells the idea of a site, which the owner had replaced. This is the case where the old name carried the old idea on. The passage dates from 22 December, the change of idea from the 17th.
3. `docs/design/reaching-main.md`, near line 139. The citation stood behind two claims and supports the first. I moved it. The second claim, on the event for "ready", then visibly has no source. I searched docs/ for one and found none. `grounding@knowledge-architect@workflow-triggers` lists only the default activity types.

## For the session that renames

- Files under `crates/testing/tests/` are outside the walk, so `check` will not list their citations. In this share they are `binary.rs` and `support/mod.rs` (`checked-sentinel-values`), and `check_outcome/generated.rs` and `extension_api.rs` (`fix-refusal-mixed-state`).
- Five entries of this share are issues, so their files are renamed too: `a-submodule-is-a-project-of-its-own`, `a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated`, `the-documents-do-not-render-as-a-site`, `custom-subject-registers` and `handbook-principle-fragments`. I found no link or path to these files by name.

## Open

- **Roadmap against the issue.** Item 2 of docs/roadmap.md says the owner suggested a Codex design discussion about the issue on a viewer. The issue quotes the owner, "Absolutely not something to design now". Whether the quotation covers the whole viewer or only documentation for users is unclear from the text, and I did not look for the exchange. Ask the owner before someone follows the roadmap. I proposed no edit.

## Noticed outside the task

- `design@check@the-regime-has-no-opt-out` says that a manifest can exclude a file or a directory, and lists what can still be excluded by mistake. It does not say that a `[walk]` row over a register home is refused, which `outside_the_walk` in `crates/knowledge/model/src/tree.rs` does and cites this entry for. The citation holds by its reasoning. I found no design that states the refusal.
- The tests `the_sentinels_hold_by_where_the_library_and_the_project_lie` and `the_sentinels_read_paths_as_they_resolve` in `crates/knowledge/check/src/commands/mod.rs` use "sentinel", which the entry itself does not use. After the rename nothing explains the word. Harmless.

## Not done

- I checked the code only where a passage or name depended on it: the four `#[non_exhaustive]` types, which history commands take a `TreeFixer`, and the walk row over a register home. I ran no test.
- I did not verify the GitHub and Cargo findings against their sources.
- I left out the generated files and docs/work, as the brief says.
- No process of mine is running, and nothing was changed in the checkout. `cargo klarch` may have built into its target directory.
- Helper scripts are in `w/` beside this file and can be deleted.
