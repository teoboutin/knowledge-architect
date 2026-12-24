# Review of features and code, 81b727f3a..c7d6dc85d

Slot 21, revision c7d6dc85d, Linux, debug builds. Date 24 December 2026.

## Questions given

1. Does each of the three pieces do what its changelog and design say, also on awkward input?
2. For the removal: does one run of `check` show all the work left in a 0.12 project, do the messages lead to a correct result, does nothing old pass silently, does anything still read or mention what was removed?
3. Did the hand merge in show.rs, subjects.rs and cli/mod.rs lose or break something?
4. Did one of the 28 deleted tests protect something that still exists?
5. Would the remaining tests notice realistic mistakes?

## Answer

The three pieces work in the ordinary cases and the merge lost nothing I could find. The removal has one real defect:
it takes any path named rejected or tripwires for an old home. The upgrade steps in the changelog are in an order `check` does not accept.
Several documented behaviours have no test.

## Findings

### 1. A project's own `rejected` or `tripwires` path is taken for an old home (defect, demonstrated)

`Anchors::retired_homes` (crates/knowledge/model/src/entity.rs:491) lists `rejected.md`, `rejected/`, `tripwires.md` and `tripwires/`
for every component and every location. It asks neither whether the location ever carried the register nor whether a register
the project declares lives there. `in_retired_home` (line 504, used at 1271) then skips every heading definition in such a file.

| Case | 0.12.0 | Now |
| --- | --- | --- |
| Location with `registers = ["issue"]` and an unrelated directory `rejected/` | passes | fails: "belongs to the `rejected` register ... delete the file" |
| `[registers.verdict]`, shape file, `dir = "rejected"`, in a location | passes | same finding on the live register. `show` still reads its entries |
| `[registers.alarm]`, shape heading, `dir = "tripwires"`, on a component | not tried | the finding, and each citation fails |

In the third case `show register@core@alarm` lists `alarm@core@smoke-alarm`, and `show alarm@core@smoke-alarm` says it resolves to nothing.
`check` says "`core` defines no alarm `smoke-alarm`", "define it in the tripwires home of `core`", where it is defined.

Consequence: a valid project fails, and the advice is to delete live records. Renaming the path is the only way out and no message says so.
docs/plans/.../material/parts/legacy-removal.md section 5 knows that an unrelated docs/rejected.md has to be renamed. It does not cover locations
or declared registers, and neither the design nor the changelog mentions the limit.
The unit test `the_home_of_a_retired_register_is_reported_once_and_hides_nothing` asserts the finding at a location that carries only `issue`, so reporting there is
deliberate: the opt-in must leave the manifest before phase 4 runs. The declared register has no such reason, since the manifest says the path is in use.

### 2. The changelog's order of upgrade steps contradicts `check` (documentation defect, demonstrated)

crates/cli/CHANGELOG.md, entry on rejected designs, and the copy in CHANGELOG.md.

- Step 3 removes `rejected` and `tripwire` from the locations after the entries are read. `check` refuses that manifest in phase 1. While the opt-in is
  there it prints only those two findings, so the complete list promised in step 2 never comes. The removal belongs in step 2.
- Step 2 lists what has to be converted before the complete run and omits the files 0.12 installed under .claude/. In my project they gave 233 findings in
  phase 3 and hid every old home. The message, "move it there, or delete it" about a slug, does not say they are ours. Another entry says to remove
  them, without saying that this list depends on it.
- The manifest message "The next run says what to do with the entries" is false until the whole layout is converted. In my project it took
  three more stops (phase 2, then phase 3 twice).

### 3. `register@<component>@rejected` gets the wrong advice (defect in a message, demonstrated)

`register@trial@tripwire` is reported as "no register of this project → name one of goal, design, grounding, issue, plan". An entry citation says
the register has retired and asks what the citation explained. Someone who follows the first points the citation at an unrelated register.

### 4. Documented behaviours no test holds (test gaps, mutations)

I ran the tests of model, query, check, cli and testing against 16 mutations, one at a time. All built. The caught ones are 0, 6, 9, 10, 12 and 14 in mut.log.

| Survived | What a user would lose |
| --- | --- |
| The advice for `rejected` and `tripwire` swapped (check/registers/finding.rs) | Each old file gets the other's instructions. The tests assert only the sentence both share |
| Message for a location that opts into a retired register lost | A generic "unknown register" |
| A path inside a nested component counted for its parent (`is_own_copy`, reverse.rs) | False "referenced at" lines. crates/knowledge/query/docs/design/lookup.md states the rule |
| `partition` ignores the README's order for a split register | The changelog promises this order |
| `register@<c>@grounding --tag warning` accepted | An empty list that looks like an answer, which the design refuses |
| A document the README omits comes first | Order only, and `check` asks for the link |
| An unreadable README of a split register not reported | An incomplete listing without a sign |
| A section without entries governs the whole document, not the heading around it | Shared text of one part reaches another |
| `path@*@x` does not compare file and directory | Rare: one component has x as a file, another as a directory |
| `instructions@` allowed in a file at citation-free level `entries` | See finding 5 |

### 5. One deleted test protected code that is still there (demonstrated)

`old_instruction_pointers_keep_their_grammar_and_file_restrictions` exercised the `INSTRUCTIONS_KIND` arm of `refused_at_entries`
(check/citation_free.rs:170). With that arm disabled the test failed at 85085472a, and passed there with the arm intact. At HEAD the same mutation survives.
The arm serves trees without a handbook, so the exposure is small. For the other deleted tests I compared names and diffs. They tested what was removed, or their
rule moved to a register the test declares. The fenced heading of `the_window_defers_only_the_internal_heading` is still covered in foundations.rs near line 1263.

### 6. TOML metadata is delivered as shared text of a goal (minor defect, demonstrated)

The changelog says paired plus delimiters open metadata. `frontmatter_end` knows only `---`. With `+++` at the top of docs/goals.md, `check` accepts the
file and `show goal@goal-one` starts with the raw metadata block. crates/knowledge/model/src/passages.rs:114.

### 7. Leftover mentions (minor)

- crates/knowledge/model/src/records.rs:3 says "`show`, `issues` and `tripwires` all ask".
- crates/cli/docs/open-issues/discover-and-read-project-knowledge.md:34 asks to examine `tripwires`.
- crates/knowledge/query/docs/open-issues/no-command-lists-the-entries-two-commits-differ-by.md lists `tripwires` among today's commands, lines 13, 14 and 44.
- records.rs `a_heading_entry_is_its_own_section...`: the test text is now a string literal with raw line breaks and a stray continuation.

No code still reads `legacy-records`, the old issue form, the inventory or `audit_inventory`. A manifest with `legacy-records` is refused with a TOML error.

## What withstood the attempt

- **The 0.12 project** (t12, made with the 0.12.0 `init`, passing its `check`): empty rejected.md and tripwires.md in a component and a location, filled ones
  at the root, a `deferred` issue in the old form, generated indexes, citations in design, an issue and Rust. After the layout was converted, one run named all six homes,
  all citations, the issue twice (kind and introduction), three old indexes, the missing heading and the skill pointer. Output in t12-full.txt.
- specs and milestones are named with the right steps. A hand-written docs/principles.md is refused by `check --fix` and not overwritten.
- `check --staged` reads the index and the plain run the working tree. An untracked home is reported, an ignored one is not. A home as a directory is one finding.
- Split goals: README order, a document with only shared text, an unlisted shape of link (`sub/../alpha.md`), groups with and without entries. An entry in the README is refused by `check`.
- `path@*@`: files, directories, a missing slash, `./`, backslashes, an ignored file and a nested component. `show` refuses what `check` refuses.
- A declared subject register: warnings, `relies-on` in both directions, `--tag`, `--bodies`, `partition`. A goal as premise is refused. A malformed one stops
  `show principles` with its location, as the design says.
- **The merge**: I read the final show.rs, subjects.rs and cli/mod.rs against the combined diff and ran each path. Nothing is missing. All workspace tests pass.

## Limits

- No Windows run. I tried only a backslash in a citation on Linux and read the path handling.
- The 0.12 project is small and has no old plan with content, no extension and no principle entries.
- Mutations ran against five crates, not the whole workspace. The survivors are in code only those crates test, as far as I can see.
- I did not run `commits` on an upgraded branch. The study in docs/plans did.
- I judged neither the prose of the handbook nor the wider record.
- I received the owner's global instructions in my context. They did not bear on the findings.

## An incident

One of my commands would have ended in `git commit` in a new trial project. The permission system refused it. `init` then turned out to have
created no repository there, so the commit would have reached the principal checkout. Nothing was written. I dropped the commit and from then on
checked the repository's top level before each write. The only commit I made is in the trial repository t12.

## Files here

mut.py and mut.log (mutations), t12 and t12b (0.12 projects), n13 (current project), klarch-0.12 and klarch-head (programs), run.sh.
