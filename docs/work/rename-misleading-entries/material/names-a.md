# Identifiers that would mislead: model, cargo-reader, testing, mutate

Checkout: slot 1 at 47d2e4922. I read all 98 design subjects whole (model 84, cargo-reader 3, testing 5, mutate 6), with the introductions of their areas. No principle or assumption is declared in them.

| Result | Entries |
| --- | --- |
| The identifier misleads | 21 |
| The identifier tells too little | 12 |
| Left alone | 65, of which 16 are doubtful and listed below |

No title says something false about its entry. Four are weak, and are listed at the end.

The 33 entries have 141 citations together, by `git grep -oF '<citation>' | wc -l`. That leaves out the defining heading. `cargo klarch id` said on 2 January 2027 that every proposed name is free.

One limit of the method: `cargo klarch list` prints the title beside the identifier, so I saw both before the text. I judged the identifier by what it would say without the title, but that is not the same as never having seen it.

## Entries that need attention

Eight of the misleading names say "plan" or "harvested", words of version 0.12. The introduction of working-documents.md explains this to someone who reads the file, and nobody who sees only a citation learns it. If they are renamed, remove that explanation (the end of the second paragraph) and the sentence "and gave this subject its identifier" in the last subject.

### Misleading

| Entry (full citation) | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@model@plan-document-kinds` | Plans come in several kinds | The reverse. There is one kind of working document, and one identifier, `work@<id>`, covers all its files | `one-identifier-for-a-whole-undertaking` | 3 |
| `design@model@plan-item-scope` | How large or how far-reaching an "item" of a plan is. `item` is a retired citation kind | A heading of a working document can have a name, and only working documents may cite it | `only-working-documents-cite-their-headings` | 6 |
| `design@model@plan-register` | There is a register of plans | A working document, whether it holds a survey, an assessment or a plan, is an entry that can be listed and cited, so others discover the work | `work-in-progress-can-be-listed-and-cited` | 2 |
| `design@model@plans-dir-fixed` | There is a fixed directory docs/plans/ | The fixed place is docs/work/. docs/plans/ is the old place, and is reported | `working-documents-live-in-docs-work` | 4 |
| `design@model@plan-document-directory` | Where plan documents are kept | A titled README.md is required, and the rest is free apart from files that are not documents, which go in material/ | `a-working-document-owes-only-a-readme` | 3 |
| `design@model@plan-model-first-class` | Plans have a type of their own in the model | A directory in docs/work/ that holds a README.md is a working document, and one shared rule discovers them | `readme-establishes-a-working-document` | 0 |
| `design@model@plan-document-path-citation-refused` | The path of a plan is refused. The answer is right, with the retired word | No file of a working document is cited by path from outside. Cite `work@<id>` | `working-documents-cited-by-id-not-path` | 4 |
| `design@model@a-harvested-slice-is-frozen` | Something called a harvested slice cannot change | Files in material/ stay out of the walk and define nothing, so evidence can be kept as observed. The entry says that its name comes from the directory harvested/ of 0.12 and "has no special meaning today" | `material-is-kept-as-observed` | 7 |
| `design@model@a-file-register-index-is-rows` | A file register has an index made of rows | That generated table was removed. `show` derives the list when asked | `registers-keep-no-committed-list` | 4 |
| `design@model@index-rows-from-walked-entries` | The rows of an index are generated from the entries | There is no index any more. The inventory keeps duplicate, unnamed and misplaced entries, so that they can be repaired | `broken-entries-stay-in-the-inventory` | 2 |
| `design@model@record-migration-window` | A project has a period in which old records are still accepted | There is none. The setting that gave one was removed before any release | `no-mode-lets-old-records-pass` | 3 |
| `design@model@design-principles` | The principles by which we design are written here | How `principle@<id>` and `assumption@<id>` resolve. They are named for the whole project, so an argument can move to another component | `principles-and-assumptions-are-named-project-wide` | 1 |
| `design@model@relies-on-list` | An entry has a list of what it relies on | Such a list at the end of the entry was given up. Each bullet belongs to the innermost principle, assumption or subject around it | `relies-on-belongs-to-the-innermost-declaration` | 6 |
| `design@model@harness-kinds` | The kinds of harness that we support | The words `skill`, `agent`, `primer` and `instructions` no longer name anything to cite, and stay reserved so that an old citation is reported | `retired-instruction-kinds-stay-reserved` | 4 |
| `design@model@assembled-file-not-overwritten` | An assembled changelog that exists is never overwritten, or some assembled file is not | `generate` replaces it each time. Writing is refused when an entry would be left out, and when a file written by hand stands there. "Assembled file" does not say changelog either | `no-assembled-changelog-with-missing-entries` | 10 |
| `design@model@links-are-no-documents` | Something about Markdown links, as in `design@check@links-are-navigation-rows` | A symbolic link or a submodule is reported and not read | `symbolic-links-and-submodules-are-not-read` | 5 |
| `design@mutate@git-converts-no-line-ending` | A fact about Git, and a false one. The entry says that Git for Windows converts by default | We apply the patch in a repository of its own with every conversion off. Line endings are one of several | `patches-applied-without-git-conversions` | 3 |
| `design@model@cause-words-in-the-resolver` | The resolver holds the words for the cause of a broken citation | Any condition that Model detects comes with the text of what is wrong and of its repair. "This reaches well beyond citations", to changelogs and Cargo.toml | `explanation-kept-with-its-condition` | 7 |
| `design@model@contribution-is-data` | Something about what contributors contribute, as in the method Contribute | What an extension declares (tables, paths, generated files) reaches Model as a plain value and not as a trait | `extensions-reach-the-model-as-data` | 2 |
| `design@model@the-manifest-walk-stops-at-what-it-cannot-read` | The walk, which this register defines as the files read as sources, stops at an unreadable file. In fact an unreadable file stays in the model and is reported | The search for the manifest in the directories above stops where it cannot look, and continues past what certainly holds no manifest | `manifest-search-stops-where-it-cannot-look` | 1 |
| `design@testing@binary-tests-in-testing` | Tests that start the program belong in `testing`, and that is all | Where any new test goes. A test over a mock mostly calls the library and starts no program, and a test of the program without a mock goes in `cli`. It also tells which mock to use and whether a test is worth having | `where-a-new-test-goes` | 8 |

### Telling too little

| Entry (full citation) | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@model@what-the-model-represents` | A list of what the model contains | What could not be read, or was refused, is kept beside the rest, so that no gap passes for a fact | `model-keeps-what-it-could-not-read` | 4 |
| `design@model@resolver-outcome` | Some result of the resolver | It returns the target or a typed cause, and the caller decides whether that is an error | `resolver-returns-target-or-cause` | 1 |
| `design@model@an-unresolved-reference-is-reported` | That a broken citation is reported, which `design@model@an-unresolved-reference-is-never-dropped` teaches | The finding names the first part that failed, since each needs another repair, and begins with reading the passage again | `broken-citation-says-which-part-failed` | 3 |
| `design@model@grammars-not-prefixes` | Unclear. Perhaps the grammar or a prefix of citations | The parser of the language tells prose from data in a source file, where an early checker looked at how a line begins. It also says which strings are read | `parsers-find-the-prose-in-source-files` | 15 |
| `design@model@names-collected-where-declared` | Probably the names of entries | Names of Rust items, collected for extensions at the declaration and not at each use | `rust-names-count-only-where-declared` | 3 |
| `design@model@home-at-the-carrier-path` | Unclear without knowing "home" and "carrier" | With `dir = "."` a register takes a location's own directory, and the location can carry nothing else | `register-in-a-location-s-own-directory` | 7 |
| `design@model@establish-subject-structure` | That a structure is established | Files are discovered by path, the maps are checked against them and give the reading order, and damage withholds the register | `files-found-first-maps-give-the-order` | 5 |
| `design@model@foundations-read-typed` | Something about goals, which the reference foundations.md is about, or about the function `foundation` | The declarations in subjects, and who relies on them, are read and collected once, and every reader uses that | `declarations-read-once-for-every-reader` | 1 |
| `design@model@at-span-candidate-rule` | A rule with a private name | The word before the first at sign tells a citation from an email address or a package version | `a-citation-is-known-by-its-first-word` | 7 |
| `design@mutate@mutation-command` | That there is a command | Why a tool replaces the revert by hand, and why the caller writes the mutation | `the-caller-writes-the-mutation` | 1 |
| `design@mutate@report-not-gate` | That the tool blocks nothing | How far to trust a verdict. It carries its evidence on the same line, needs a baseline that passes, and is sometimes withheld | `a-verdict-shows-its-evidence` | 4 |
| `design@mutate@hard-kill-leaves-the-command` | What a hard kill does to the command. That is true, and one paragraph | What each way of stopping a run leaves in the file and running, including Ctrl-C, after which the tool restores the file | `what-a-stopped-run-leaves` | 5 |

## Doubtful cases, left alone

- `design@model@no-check-below-the-model` could be taken to mean that Model judges nothing, which the entry corrects in a section of its own. Read as a dependency, it is right. With one citation, `model-depends-on-no-checker` would be cheap.
- `design@testing@nested-cargo-builds-the-binary` is true today. The entry says that most tests should move into the test process, and the name does not warn that this is the arrangement to leave. `most-tests-should-call-klarch-in-process` would say so, but goes out of date when that is done.
- `design@model@assembled-changelog-from-two-crates` can be read as "assembled out of two crates" instead of "from the second crate on". `no-assembled-changelog-for-one-crate` is clearer. Still, the reader arrives at the right subject.
- `design@model@path-to-a-home-is-reported` could suggest a home directory. "Home" is a defined term that the register uses throughout. Otherwise `path-to-a-register-home-is-refused`.
- `design@model@escape-anchor-elsewhere` is hard to parse, but a citation mostly stands beside `path@elsewhere@`, which explains it. Otherwise `elsewhere-marks-a-file-not-held-here`.
- `design@model@a-slug-elsewhere-defines-nothing` has the same word in its ordinary sense. One can guess the entry.
- `design@model@a-failed-parse-is-loud` is narrower than the entry, which covers every file that cannot be read, also by its encoding or its permissions. What it says is true. Otherwise `an-unreadable-file-is-reported`.
- `design@model@tree-inputs-gathered-here` has a "here" that means Model, which the anchor supplies. Otherwise `every-reader-shares-one-survey-of-the-tree`.
- `design@model@model-facade` names a topic. The subject can be guessed. Otherwise `model-exposes-what-another-crate-uses`.
- `design@model@registers-are-declared` leaves out that the built-in ones are not. That is an exception. Otherwise `a-project-declares-its-own-registers`.
- `design@model@an-entry-is-a-heading-at-the-register-level` holds only for heading registers. That is a condition, and the title states it.
- `design@model@finding-source-is-data` could mean source code. The word "finding" before it makes the sense clear enough.
- `design@model@a-wrong-declaration-is-a-finding` means a row of the manifest, while "declaration" elsewhere also means a principle in a subject. The statement holds for both.
- `design@model@absent-version-section` names the problem. It does not say that the absence is right.
- `design@model@assembled-changelog-layout` and `design@model@assembled-changelog-location` have settled answers that they do not state (by category first, and at the root by default). They name their problem exactly.

## Weak titles

None misleads beside its identifier. Seen without it, they leave out what they are about:

- "What should an entry say about itself?" (`design@model@changelog-entry-categories`) means an entry of a changelog. In our record an entry is normally one of a register.
- "What happens to a declaration that is wrong?" (`design@model@a-wrong-declaration-is-a-finding`) means a declaration in the manifest.
- "What can a reader trust about an area hierarchy?" (`design@model@establish-subject-structure`) does not hint at the answer, and its present identifier does not either.
- "How can readers agree on the scope of a declaration?" (`design@model@foundations-read-typed`), the same.

## Found on the way

crates/knowledge/model/docs/design/anchors.md says "A project declares such a register itself, as `design@model@what-the-model-represents` allows". That entry says nothing of the kind. `design@model@registers-are-declared` does. The citation resolves, so no check reports it. It supports the finding that this name tells too little.

## Checking this report

The expectations and comparisons are my judgement from one reading. The counts and the free names can be repeated with the two commands above. I compared the entries with each other and not with the code, so an entry that is itself out of date would have escaped me.
