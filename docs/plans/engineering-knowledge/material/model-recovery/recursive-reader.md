I found one defect worth repairing before design and grounding move to this reader, and two smaller gaps in consultation. Definitions, ancestry, opt-in registers, material handling and live versus commit scans otherwise held up. I tested scratch projects under `/tmp` with a release build of f3ea9e5.

## 1. Defect: a misplaced `subject:` marker goes unnoticed, and its text joins the previous subject

A subject is only recognised once its line has parsed as a heading (`leaf()` and `title()` in `crates/knowledge/model/src/subjects/read.rs`). A marker anywhere else is never reported.

I appended this to a valid leaf after `time-step`:

```
##Second subject `subject:second-one`

### Other landmark

Lost text
```

The only mistake is the missing space after `##`.
- `check` passes and `partition numerics` lists one subject.
- `show numerics@solver@time-step` prints the lost explanation as part of `time-step`.

| Case | Existing `##slug` in design | New `subject:` marker |
| --- | --- | --- |
| Missing space after the hashes | Reported: "in the middle of a line" | **Passes** |
| Heading directly after `<details>` | Reported, same message | **Passes** |
| Heading in a document outside any register home | Reported: "no heading register home" | **Passes** |

- **Not equally wrong:** indenting the heading four spaces, or leaving a fence open above it, also passes. Those are legitimately code, so I wouldn't count them.
- **Impact:** the author sees a clean check while a subject has no identity and its text sits under the wrong one. Only a citation to the lost identifier exposes it. The investigation notes that an uncited explanation can disappear without making the tree inconsistent.
- **Why it matters now:** switching design over would remove protection it has today. By reading, embedded `principle:` and `assumption:` declarations share the exposure; I didn't run those.
- **Missing tests:** the subject tests only use markers on lines that parse as headings.
- **Possible repair:** report a line that starts with hashes, ends in a declaration marker, lies outside code and opens no section. Bare mentions of `subject:x` in prose must stay legal.

## 2. Gap: shared context in a map can be dropped without notice

`opening()` in `read.rs` ends a map's introduction at the first navigation bullet or the next heading. Anything later in the map is accepted but never delivered.

With `## Conventions` / `Angles are radians.` between the introduction and the bullets, `check` passes. The sentence is missing from:
- `show` of the subject
- `show` of its area
- `show register@solver@numerics`
- `partition --bodies`

Text after the bullets is dropped too.

- **Impact:** a reader gets a subject without a premise it depends on, and no sign that more exists. The current design output prints "Reading map — docs/design/README.md"; the new context gives only the title's location.
- **Exposure:** the five map READMEs here that use headings have only "Where to start" over navigation, so I found no loss in this project.
- **Judgement:** cutting navigation out is agreed (Q970–974). Losing authored prose silently is not discussed. You could reject such prose, deliver it, or document the limit in the CLI README.

## 3. Gap: one malformed register stops the cross-component overview

`show 'register@*@numerics'` exits 2 at the first malformed register (`rows(...)?` in `crates/knowledge/query/src/show.rs`). With the root malformed and `sub` healthy, `sub` is never listed, although `show register@sub@numerics` works.

Q1003–1006 keeps basic orientation and independent registers available. Continuing and marking the broken entry would fit that better. An unrestricted `partition` also refuses, but a test makes that deliberate and I agree with it.

## Minor points
- **Nested selection:** `partition --heading deep` on an intermediate area says there is no such entry, though `deep/y` works. The help still describes "Exact level-two heading".
- **Duplicate subjects:** one duplicate in a file produces three findings, because the structure check and the entity table both report it.
- **Ignored files:** `flows/notes.txt` and `other/foo.markdown` inside a home are skipped silently, as is a misspelled area directory holding only `material/`.
- **Marker words in titles:** a title mentioning `subject:` in backticks is rejected. This looks deliberate, but it affects anyone documenting the syntax.

## What held up
- **Structure:** stale, non-child and unlisted map entries, moved leaves, and duplicate identifiers were all reported. CRLF files work.
- **Ancestry:** `show` gave the right introductions, in order, for a component, two locations (one using `dir = "."`) and a directory entry carrying a subject register.
- **Opt-in:** component opt-in works. The checker refuses overlapping homes, a second carried register, a location inside a home and an anchor named `numerics-area`.
- **Live versus commits:** results matched for non-UTF-8 material, a symlink in material, a material-only home with no map, and a removed home. Unstaged deletions are reported as such.
- **Citations:** wrong area paths fail in documents, and wrong area and subject citations fail in commit messages.

## Not checked
- I read the built-in design and grounding paths but didn't run them, since their integration is future work.
- I didn't test plan anchors, `skip-files` hiding a leaf, valid `planned@` citations to areas, MCP output, Windows, or a history where the register's shape changes between commits.
- I didn't repeat the 643-subject migration trial or run the test suite or gates.
- I read the two earlier correctness reports, but not the owner transcript. Of the handbook methods, I read only review.

The checkout is unmodified apart from build output. The scratch projects are deleted, nothing I started is still running, and I left no supplements.
