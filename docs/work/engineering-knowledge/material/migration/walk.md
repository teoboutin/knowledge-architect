# Selection, source bytes, partial evidence and verdicts

This report accompanies six replacement drafts for Model and Check, covering
git-and-the-walk, run-model and prose. It gives the evidence behind them, what
was corrected, the redirects they need and what remains open.

Paths start at the repository root. The baseline is `implementation-gaps`. The
drafts were last checked against `fe1103c10`. Trials used the 0.12.0 checker in
disposable projects. **Fact** means observed in a run or read in the named
source. **Hypothesis** and **gap** are labelled where they occur.

## What needs a decision

1. **Accept the redirects below.** Six identifiers merge into three. Three source
   comments must change with them.
2. **Retitle one area.** Check's `prose` area is mostly about which source and
   which binary the checker trusts. The draft changes its title. The design map
   was outside this work. Suggested map line for `design-area@check@prose`,
   “What the checker does with its own source, and how a project gets the version
   it expects”. Splitting build identity into its own area would also be reasonable.
3. **Decide whether to open an issue for the silent parser failure** described
   under “Leads”. It is the only new suspected defect.

## Verification

The drafts were laid over an export of `fe1103c10` and checked with a binary
built from that copy.

| Tree | Result |
| --- | --- |
| Drafts alone | Three dangling citations in source comments, listed below, and an outdated `docs/assumptions.md`, which repeats a changed subject title |
| Drafts, the three comments redirected, `generate` run | `check` and `check --staged` pass with no findings |

The final text of all six drafts was checked again and passes. Selections by
`tag:warning` and `tag:implementation-gap` list the new headings.

No test suite, lint or project gate was run. No independent reader has reviewed
the drafts.

## Redirects

| Retired identifier | Destination | Why they belong together | Callers to edit |
| --- | --- | --- | --- |
| `citation-free-glob-spelling` (model) | `design@model@citation-free-globs` | One author, writing one manifest table, needs all four answers | `crates/knowledge/model/src/citation_free.rs:81` |
| `citation-free-glob-matches-nothing` (model) | same | same | `crates/knowledge/model/src/tree.rs:450` |
| `citation-free-levels-overlap` (model) | same | same | `crates/knowledge/model/src/tree.rs:466` |
| `citation-free-glob-dialect` (model) | same | same | None |
| `staged-check-semantics` (check) | `design@check@staged-tree-source` | Which tree is judged and by which rules is one question | None |
| `an-extension-prepares-once-the-first-three-phases-pass` (check) | `design@check@model-then-checks` | It is one consequence of gathering inputs before checking | None |

All other identifiers are kept. `rust-parser-keeps-every-comment` has no caller
and stays separate, because someone upgrading the parser would look for it.

After applying the redirects, run `cargo klarch generate` for
`docs/assumptions.md`.

## Corrections to inherited claims

| Subject | What the baseline said | What holds now | Evidence |
| --- | --- | --- | --- |
| `safe-fix-definition` | A fix requesting a deletion is refused | Retired handbook pages are removed. `d961b9ec2` corrected this on the branch while the draft was being written, and the draft follows it | `Listed.retired` and `admitted` in `crates/knowledge/check/src/commands/apply.rs`. In a trial, `check --fix` deleted an untracked file under the handbook directory |
| `generated-files-are-pure` | Content is a function of the walked tree | It also depends on the edition carried by the tool. Two builds of 0.12.0 with different methods disagreed about the same pages | Observed when a rebuilt binary replaced the one that had generated a trial project |
| `staged-check-semantics` | Compares the introduction | Compares the introduction and the handbook. The staged pin is not compared, and ignore rules come from disk | Trials with a staged pin of another version |
| `a-failed-parse-is-loud` | A failed read is always reported | True of the checker and of commands that write generated files. Some lookups still answer | Trials below |
| `checker-source-literals-are-data` | Gives a search command that prints nothing | The command names directories that have moved. With current paths it finds one line, a generic form built by interpolation at `crates/knowledge/model/src/manifest.rs:888`. No fixed citation was found. The draft drops the command | Scan of 215 non-test files |
| `checker-directories-are-compiled-in` | Lists the linked components | The list was out of date. It named a removed component and omitted four. The draft points to the summary line | `checker source:` line of a run |
| `installed-binary-version-check` | Each binary makes the call in its `main` | One dispatcher does it for every embedding program. `mutate` compares the build and not the version | `crates/cli/src/cli/dispatch.rs:37` and `:71` |
| `links-are-no-documents` | The readers agree by construction | Except for the manifest, opened before the listing exists | `issue@check@a-linked-manifest-splits-the-readers` |
| `the-regime-has-no-opt-out` | Exemptions expire with their file | True of a file row. A directory row also covers future files, and a row on the manifest or a component README passes | Trials below |

Two passages elsewhere deserve a look.

- `crates/knowledge/model/src/source/mod.rs` and `crates/knowledge/model/src/survey.rs`
  mention `check::uncovered`, which no longer exists. The assertion it made now
  belongs to extensions.
- The comment above `parse` in `crates/knowledge/model/src/source/rs.rs` promises
  a trouble that one path does not set. See “Leads”.

## Evidence from trials

| Question | Trial | Observation |
| --- | --- | --- |
| Can an ignore rule hide a tracked document? | Tracked file matched by a pattern | Still read, and reported in phase 2 |
| Can a clone hide a new one? | `.git/info/exclude` naming an untracked file with a broken citation | The run passed and the count did not change. Another new file raised it |
| Do unread files stop a check? | Invalid UTF-8, no read permission, unclosed comment, unparsable Rust, 600 nested parentheses | One phase 2 finding each |
| Do they stop a lookup? | The only citing file made unreadable | `show` answered “referenced by nothing” with exit 0. `id` and `generate` refused with exit 2 |
| Is refusal consistent? | An unreadable design area | `show` of its register refused. `anchors` answered |
| Which suffixes are read? | `.MD`, `.markdown`, `.yml` with broken citations | Passed. Not read |
| Can a row remove a required input? | `skip-files` on README.md and on the manifest | Passed. On `docs/goals.md` and on a design area it was reported |
| Does `--staged` see a repair on disk? | Broken file staged, repaired on disk only | `check` clean, `check --staged` reports it |
| What does `git add -N` contribute? | One such file | In `ls-files -s` with empty content. Absent from the staged tree |
| Are case collisions found? | `notes-x.md` beside `Notes-X.md` | Passed |
| Can the environment redirect a run? | `GIT_DIR` and `GIT_INDEX_FILE` | The first is ignored. The second is honoured, which a pre-commit hook needs |
| Which Rust strings are read? | One string of each form | Assertion messages, arguments, raw and byte strings are read. Values of `let`, `const` and `static` are not, nor is `format!` within one |

The trials show what these inputs did on one Linux machine. They do not cover
Windows or other Git versions.

## Where the reasons come from

| Commit | What it establishes |
| --- | --- |
| `de820a4f8` | Four defects from reading by line prefix. Reading fences as data lost 34 citations, and reading all strings as data lost 32 |
| `7441314e6` | Dropping the binding rule rested on a mistaken measurement. The changed checker found six strings in three crates |
| `ca10a38eb` | Git replaced an ignore matcher that read only the root file. One pattern had hidden a dangling citation |
| `633075414` | Links and submodules are classified by the mode Git records |
| `6cc9af8dc` | Windows names, raised by preparing for publication |
| `37d884b0c` | A page size in a PDF had been read as a rule number |
| `18abdce02` | Removal of `--only`. A full run took 0.85 s against 0.45 s |
| `d3197be07` | A foreign build was reproduced, with 61 false findings. The owner chose refusal |
| `c963ef812` | The owner's rule that a finding names a cause only when the repair depends on it |
| `9be9bdb00` | The owner's ruling that `check --staged` be usable from a pre-commit hook |

The alternatives to `tree-sitter-rust` and to the checker's string exemption come
from the two components' former `docs/rejected.md`, at the parent of `418abc00c`.

The owner's later discussion settled that exploration needs one verdict on the
whole record. The reasoning is in `design@knowledge@validity-for-exploration`.
The draft of `a-failed-parse-is-loud` marks the remaining difference once and
points there.

### Reasons that did not survive

- The rule against switching off checks once borrowed its authority from a goal.
  An earlier review found that the goal does not say this. The draft argues from
  what a switch does to later files.
- Answering lookups over a damaged record was once defended because every printed
  site exists. The owner's later direction supersedes that.
- Refusing a `.` segment in a glob has no stronger ground than uniformity. The
  draft says so.

### New reasoning, not attributed to anyone earlier

- Equal file counts can hide different files.
- A directory exclusion shares part of the weakness of a disabled rule.
- A reader who measures the cost of a full run should separate building the model
  from checking.

## Leads

**A parser that cannot start produces no trouble.** `parse` in
`crates/knowledge/model/src/source/rs.rs:45` returns an empty result if the
grammar cannot be loaded, for instance after an incompatible upgrade. Every Rust
citation would then vanish from a passing run. This was read in the code and not
reproduced. The test `every_tracked_rust_file_yields_prose` protects this
workspace alone. An adopting project whose lock file selects other versions is
the case to try.

**An exact suffix match is silent.** Whether `NOTES.MD` deserves a finding is
undecided. The draft states the behaviour.

**The staged run and the ignore rules.** A commit that changes `.gitignore` can
pass `check --staged` and be judged differently on a fresh checkout. This follows
from the inputs and was not reproduced end to end.

## Questions already open

| Question | Where |
| --- | --- |
| Should strings be read at all? The supporting citations are to an external specification | `issue@model@string-literals-in-code-may-not-need-reading-at-all` |
| Should every symbolic link be refused? The owner is inclined to | `issue@check@a-linked-manifest-splits-the-readers` |
| Which commands need the foreign-build refusal? The owner has doubted its usefulness | `issue@check@where-to-refuse-foreign-builds` |
| Which files may an exclusion never remove? | `issue@model@the-walk-may-exclude-a-file-the-model-requires` |
| Should the walk report what a clone's exclude file hides? | `issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes` |
| Does `"self"` cover a committed copy of the checker? | `issue@check@the-self-pin-is-accepted-over-a-tracked-copy-of-the-checker` |
| Why must the checker run from a hook? The ruling is recorded and its grounds are not | `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` |

None of these is marked as an implementation gap, since none is an agreed design.
