# Draft replacements for the register and plan areas of Model and Check

## What is ready

Four replacement files are in the registers draft directory, at their
repository paths.

| File | Subjects before | Subjects now | Words before | Words now |
| --- | --- | --- | --- | --- |
| crates/knowledge/model/docs/design/registers.md | 12 | 10 | 2796 | about 3670 |
| crates/knowledge/model/docs/design/plan-documents.md | 15 | 7 | 1099 | 1957 |
| crates/knowledge/check/docs/design/registers.md | 10 | 9 | 1846 | about 2280 |
| crates/knowledge/check/docs/design/plan-documents.md | 1 | 1 | 92 | 208 |

The baseline is implementation-gaps at c6fd598d4. The same four files are
identical at 7f091fc67 on knowledge-migration.

Three things need attention before these go in.

1. Two citations outside the four files must change with them. The
   redirect map below names both.
2. The drafts correct several statements that were wrong or no longer
   justified. Please read that table, since some corrections change what
   a reader would conclude.
3. Some reasons in the drafts are mine. They are listed separately so
   that nobody attributes them to earlier contributors.

## How I checked the drafts

**Observed.** I overlaid the drafts on an exported copy of implementation-gaps
and ran the release checker built from that copy. It reported exactly two
dangling citations, the two in the redirect map. With both redirected, it
passed without findings. Every retained Model subject opens with `show`.

**Observed.** I exercised these claims in a disposable project with the
same binary.

| Case | Result |
| --- | --- |
| A nested plan document that no README links | Passes |
| A Markdown survey in a plan's nested/material/ repeating an item name | Two duplicate findings, phase 3 |
| The same survey in material/ at the root of the plan, with a broken citation | Passes |
| A CSV file beside plan documents | Refused in phase 2 with a repair naming material/ |
| `register.toml`, or a CSV file, beside docs/design/README.md | Passes without a word |
| A goal citing a plan | Refused |
| An issue citing a plan, then an item | The plan resolves. The item is refused and the repair names the plan |
| A `relies-on` bullet in an issue | Only its reference is checked |
| A location with a `dir = "."` register and `issue` | Refused in phase 1 |
| A design relying on a custom subject, a custom subject making a claim, a warning tag there | Each refused in phase 3 |
| `kinds = ["bug"]` on `issue` | `observation` stops being accepted |
| `dir` on `design`, an empty table for `plan`, a register named `path` | Each refused in phase 1 |
| `legacy-records` with docs/design.md | Refused in phase 2 |
| `legacy-records` with an uncited rejected entry | Reported as uncited |
| `issues --kind nonsense` | An empty listing and exit 1, without the accepted kinds |

I did not run the test suite, clippy or the other gates. I read the tests
that protect these behaviours and did not change them. The commit that opens
a migration window was read in source and not exercised.

## Redirect map

Two retired identifiers have callers that need an edit. The others have none
outside the four files, apart from two mentioned in preserved plan material.

| Old identifier | New destination | Callers to edit |
| --- | --- | --- |
| `design@model@spec-directory-is-an-anchor` | `design@model@plan-document-kinds` | crates/knowledge/model/docs/design/anchors.md:78 |
| `design@model@assumption-register` | `design@model@design-principles` | crates/knowledge/model/docs/design/reference-lints.md:151, which already cites the destination, so drop the second citation |
| `design@model@plans-split-dirs`, `design@model@milestone-entries-are-directories` | `design@model@plan-register` | None |
| `design@model@plans-at-root` | `design@model@plans-dir-fixed` | None |
| `design@model@slice-directory-is-no-anchor` | `design@model@plan-document-kinds` | None left |
| `design@model@plan-items-by-section`, `design@model@item-registers-built-in` | `design@model@plan-item-scope` | None outside plan material |
| `design@model@a-harvested-slice-is-cited-from-inside-its-milestone` | `design@model@a-harvested-slice-is-frozen` | None outside plan material |
| `design@model@frontmatter-is-prose` | `design@model@frontmatter-subset` | None |
| `design@check@instance-options-beside-the-instance` | `design@check@groups-are-subdirectories` | None |
| `design@check@plan-document-sections-by-kind` | `design@check@plan-outline-left-to-authors` | None |

anchors.md is also being redrafted separately. Whoever combines the two drafts
should apply that redirect there.

### Why these mergers

- The plan subjects followed the retired layout. Someone changing how plans
  work asks how work is discovered, where it lives, what authors may arrange,
  what a name identifies and when part of a plan can be cited.
- `plan-items-by-section` had come to argue the opposite of its name.
- The two frontmatter subjects explain one block. Neither its small grammar
  nor its place outside the structure makes sense without the other.
- `groups` is the only option a `register.toml` accepts, so explaining the file
  apart from groups left both halves incomplete.
- Principles and assumptions share the same argument about identity. The
  separate reason for keeping their kinds distinct has its own heading.
- `plan-document-sections-by-kind` had no caller and named the rule we removed.

### An identifier worth renaming later

`a-harvested-slice-is-frozen` names two things that no longer exist. Its callers
all want the exclusion of preserved material. They are commit-messages.md:181,
reference-lints.md:78 and :103 and run-model.md:91 in Check's design,
entities-and-headings.md:280, git-and-the-walk.md:10 and reference-lints.md:102
in Model's design, and recording.md:89 in the parent plan. I kept it because
other drafts are touching some of those files. The draft explains the name in one
sentence. A name such as `plan-material-as-evidence` would serve once those files
settle.

## What the drafts correct

| Earlier statement | Evidence | Correction |
| --- | --- | --- |
| Disabling `legacy-records` “here” is the state of this repository | knowledge-architect.toml:17-18 sets it to true. a93779630 opened the window, 1c50685b4 closed it and b2f1b521d reopened it for missing internal headings | Say why it is on again and that closing it affects one project |
| A later split of the plans directory rewrites no citation | The anchor is the fixed word `plans`, so a moved plan changes its citation. Items keep theirs | State which citations would survive |
| Categories of plan items were a list “no reader used to drive the work” | Check's own account named the audit selector, which read one section | Drop the claim in Model and keep the exception in Check |
| Cross-plan items “reverse an earlier judgment about cost” | The refusal was the owner's and concerned timing, as reported in team/plans/report.md from the first milestone on structured plans. In 3cf8078f3^ the foundations plan cites items of the operations plan nine times, four of them in the sequence table at README.md:573-577 | Name the cost, the case that outweighed it and what to do on retirement |
| “Even two active plans are large enough” | Both plans have retired | Told as the case that motivated the change |
| Plans are where unbuilt decisions live | `design@knowledge@design-ahead-of-implementation` | A plan is the account of an undertaking |
| Group options “cannot” sit in the manifest | The manifest already holds tables for each location and attachments to components | Present it as a preference for editing one directory |
| The list of settings refused on a built-in register | crates/knowledge/model/src/manifest/registers.rs, `build_registers`, also refuses `discovery` | Covered in prose instead of a list that can drift |
| Kinds can be “extended” (source comment) | The assignment in `build_registers` replaces the list, and the trial confirms it | Say that a declared list replaces the default |
| Reference-style links are justified as map rows | The owner limited link checking to ordinary inline relative links and images in Q732. Another draft covers links | The register draft no longer argues for link forms and points to `design@check@links-are-navigation-rows` |

## Reasoning recovered from the discussion

The earlier recovery could not find the exchange on planning at Q414 to Q431.
It is in the discussion record, so these points now rest on the exchange itself.

- **One kind of plan, Q417.** The owner found the binary choice between
  a specification and a milestone unsuited to much of the work, because its
  division into branches and steps cannot always be known beforehand. They
  wanted some structure and room for any supplementary material.
- **Evidence before a finding, Q417 and Q419.** The owner's own example was a raw
  survey. Turning it into a maintained finding is costly, so storing it
  meanwhile is useful. The assistant added that a survey may quote obsolete text.
- **Progress, Q421.** The owner accepted retiring harvested/ in favour of a small
  maintained summary of progress.
- **Old plans, Q619.** The assistant proposed letting both layouts coexist and
  counted 538 references to threads and arguments inside Thaum's unfinished
  plans. The owner preferred migration instructions to keeping the old Rust
  representation, partly because material/ accepts anything.
- **Issues, Q515 to Q519.** The introduction can be the whole issue. The owner
  reported that agents read the closing section as the authority for the exact
  fix.
- **Rejected alternatives, Q500 to Q504.** The count of 206 entries with one
  citing design or principle, out of 218, comes from an inventory of 22 components
  made then. Eleven had two and one had three.
- **Tripwires, Q505 to Q508.** The owner had not seen one trigger since its
  conditions were tightened, and doubted the value of keeping them outside
  a design subject.
- **Empty registers, Q729, and an earlier exchange on initial structure.**
  A missing destination makes recording less likely. Creating an issue directory
  moves nothing, unlike splitting a design document, which is why the two differ.

Older sources gave the other grounds. The founding issue on plan documents
at 19312941d^:crates/core/docs/open-issues/structured-plan-documents.md
says that a decision taken but unbuilt existed only as prose. The three
separate readings of the plan layout are in
v0.12.0:crates/model/docs/open-issues/the-plans-layout-is-read-in-three-units.md.
The trial that found 598 of 643 subjects without a heading, 265 with one block
of prose, is in docs/plans/engineering-knowledge/investigation.md:620-650.

## Reasons that are mine

None of these was found in a source. Each seemed necessary for a reader
to question the choice today.

- Built-in registers stay fixed because the shared handbook teaches their
  locations and meaning. v0.12.0 argued from what the word component means.
- Keeping groups beside the entries lets a contributor edit one directory.
- A project with many independent long efforts could challenge the single plans
  directory.
- `dir = "."` could be dropped if adopters are content with an ordinary directory.
  The support for this is that only test projects use it here.
- A new issue kind should change what someone looks for. An old tripwire,
  `issue-kind-list-grows` at 909bcd4ad:tools/knowledge/docs/tripwires.md, feared
  that the list would stop partitioning anything.
- The freedom to add an unlinked plan document has a cost for the next reader.

## Choices about gaps

The drafts contain no gap marker. One agreed difference touches Model.
Custom subjects are to take part in declared reliance, agreed at Q1316 for before
the next release. It is now marked in `design@knowledge@custom-registers`, in edits
that were uncommitted when I read them. Model describes present behaviour
and points there, so the agreement has one mark to retire.
If those edits do not land, `design@model@relies-on-list` needs a mark of its own.

## Defects and discrepancies outside the drafts

I changed none of these. The first is a regression worth an issue.

1. **A group file beside design or grounding is ignored.** `check_under` in
   crates/knowledge/check/src/check/registers.rs skips subject registers, while
   the finding beside a heading register exists because silence looks like
   configuration that took effect. Design and grounding were heading registers
   when that was written. Any other stray file there also passes. The Check
   draft states the present behaviour.
2. **material/ means different things.** `place` in
   crates/knowledge/model/src/plan.rs accepts it only at the root of a plan.
   `subject_material` in crates/knowledge/model/src/entity.rs accepts it at every depth.
   I found no reason for the difference.
3. **`issues --kind` does not name the accepted kinds** when none matches.
4. crates/knowledge/check/README.md:243-244 still describes `spec`, `milestone`
   and their items. Line 398 mentions the retired record search and lines
   470-472 a frozen harvested/ directory.
5. The module comment of crates/knowledge/check/src/check/registers.rs, lines 4 to 12,
   counts `rejected` among component registers and calls every missing home a finding.
6. The comment on `Constructed::Plans` in crates/knowledge/model/src/entity.rs says that
   the plans anchor owes a README beside two homes. The README is optional and
   there is one home.
7. The comment on `rel_from` in crates/knowledge/model/src/index.rs refers
   to two generated indexes that no longer exist.
8. `issue@model@plan-citations-in-goals` can close once the plan draft lands. Its
   subject now says that every document except the goals home can cite a whole plan,
   and the trial agrees.
9. `design@model@planned-path-form` still restricts planned paths because a plan is
   the one place that describes unbuilt work, and it declares reliance on
   `plan-register`. The rewritten subject no longer supplies that premise. The
   restriction may be right for another reason.

## Shared promises that may belong in Knowledge

I kept every subject in its component, since the map was out of scope. These
arguments would survive a change of implementation.

| Argument | Now in | Possible home |
| --- | --- | --- |
| Other contributors must be able to find work whose shape will change | `design@model@plan-register` | Beside `design@knowledge@kinds-of-account`, which lists plans without explaining their organisation |
| Evidence can be preserved without meeting today's rules | `design@model@a-harvested-slice-is-frozen` | Beside `design@knowledge@grounding-subjects` |
| Why a rejected alternative needs no register | `design@check@rejected-register` | `design@knowledge@design-subjects`. It would otherwise vanish when the migration window closes |
| A sign worth watching belongs beside the choice | `design@check@tripwire-horizon-unchecked` | Already in `design@knowledge@explicit-knowledge`, so the local copy can go with the window |

When support for old records is retired, `rejected-register`,
`orphan-rejected-entry`, `tripwire-horizon-unchecked` and most of
`record-migration-window` can leave together. Move the third row first.

## Questions for the owner

1. May a design passage marked as a gap name a file that does not exist yet?
   If not, what is the reason now?
2. Should `show` on a plan list its other documents? That would help a contributor
   resuming the work without making every note appear in a map.
3. Should material/ be recognised at every depth in a plan?
4. Should a subject register refuse a stray file, or only a `register.toml`?

I recommend answering the third and fourth together, since both concern what
a contributor expects of a directory they have already learnt to use.

## Limits

- The discussion was searched by terms and by question number. An owner remark
  in other words may have escaped, especially before Q400.
- The September discussion that chose one file per issue has no transcript
  I could find. The account of sessions damaging a shared tracker is a report
  without a preserved instance, and the draft presents it as one.
- The owner's two observations on open plans are carried from v0.12.0 as reports.
  Nothing here tests them against another project.
- I did not inspect Thaum. Statements about it come from the discussion
  and the existing record.
- The drafts reorder the subjects as well as changing them. A reviewer comparing
  with the baseline will find it easier to match identifiers than lines.
