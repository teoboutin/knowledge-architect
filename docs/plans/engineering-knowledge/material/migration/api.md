# The Model crate and Check's extension interface

This report accompanies two draft files under `target/migration/drafts/api/`,
stored at their repository paths.

| File | Subjects before | Subjects now | Words now |
| --- | --- | --- | --- |
| crates/knowledge/model/docs/design/the-crate.md | 14 | 11 | about 3700 |
| crates/knowledge/check/docs/design/extensions-and-api.md | 8 | 7 | about 2900 |

The baseline is `implementation-gaps` at c6fd598d4. Both files were identical
there and on `knowledge-migration` at 5c59e5c37. While I worked, 5ab00bb3e moved the
subject on phases from the root to Check. The drafts use the new address,
`design@check@phases-gate-the-report`, so they fit the migration branch
and would dangle on the gap branch.

## What needs attention at integration

1. **Four identifiers disappear.** Two of them have a live citation to change.
2. **One issue can close.** The draft supplies the argument it says is missing.
3. **Run `generate`.** Two subjects now declare that they rely on a principle, which
   adds them to docs/principles.md.
4. **One new implementation gap.** It records the direction the owner confirmed
   for a single Model function. Its wording is narrower than the shared
   account, for the reason under “A distinction the shared account blurs”.
5. **The owner's view on the future of extensions stays out of the drafts.** See
   “Open questions”.

## Redirects

| Removed id | Destination | Live callers to change |
| --- | --- | --- |
| `design@model@public-for-a-dependent-across-a-crate-boundary` | `design@model@model-facade` | crates/knowledge/model/src/tree/plans_tests.rs:69 |
| `design@model@the-manifest-walk-starts-from-the-absolute-form` | `design@model@the-manifest-walk-stops-at-what-it-cannot-read` | None |
| `design@model@the-manifest-walk-goes-past-what-holds-no-manifest` | same destination | None |
| `design@check@an-extension-reads-a-snapshot-through-the-batch-reader` | `design@check@an-extension-reads-a-snapshot` | Only the issue discussed below |

Preserved plan material also names two of these as historical evidence. It is
in docs/plans/engineering-knowledge/material/investigation/critique.md and
docs/plans/history-commands/material/previous. It can stay.

- **Facade and membership.** One subject said how the interface is laid out and
  the other when an item belongs in it. Someone adding a public item needs both. The
  root already holds the general policy.
- **The search for a manifest.** Three subjects each held one case of the same
  question. The cases came from one review of one function (5e96b297a).
- **Reading a snapshot.** The rule had been split off by a relocation that added
  no argument. Its reasons only make sense beside the explanation of snapshots.

I kept `resolver-outcome` apart from `cause-words-in-the-resolver`. A review
separated them on purpose (cef9a6376), and readers arrive with different
questions. The slug of the second is narrower than its subject, which also covers
changelogs. The new title corrects that impression without breaking its
callers.

I also kept `no-check-below-the-model`, which a test cites. It overlaps with
`design@knowledge-architect@model-crate` and is the best remaining candidate for a merger.

## Corrections to the baseline

| Baseline statement | What the evidence shows |
| --- | --- |
| `Report` has read-only methods and no public constructor | All its fields are public and it is not marked non-exhaustive, so any caller can build one. See crates/knowledge/check/src/check/mod.rs:77. The draft states the actual situation. |
| `commits` sets the commit of every finding of a commit's tree | It leaves a finding without a source unchanged. Observed in the trial below. |
| An extension is configured once per manifest | True as far as it goes, but one run configures it several times. The comment opening crates/knowledge/check/src/extension.rs already warns about this. The draft carries the warning. |
| No loading at run time because Rust has no stable interface for plugins | This rules out loading a Rust library. It does not rule out a separate process. The draft separates the two. |
| A rule to read snapshots through the provided methods, naming no alternative it defeats | The alternative is an extension calling Git itself. The trial below shows it can see different files. |
| A separate namespace for extension tables loses because unowned tables are reported anyway | The baseline omits a cost of sharing names. crates/cli/CHANGELOG.md records that `changelog` and `history` became built-in names and that an extension using them had to rename its table. |

## Historical evidence

### Why extensions exist

96879a80c recorded the split of the checker from the rules of its first
project. Its message holds an alternative that the design never carried. A
separate tool sharing no code would have duplicated the walk and the parse,
about 2,550 lines, and the two tools could have read different files. The draft
restores this. The argument is weaker now that a program can read the same
documents through the public library, and the draft says so.

The same message says that refusing a **missing** table was not discussed.
It was inferred from the rule against switching checks off. The refusal of an
unknown table was part of the discussion. The draft gives the reasoning
and attributes neither to the owner.

baa4ebf43 gives a second reason for the first refusal. The manifest parser
cannot both keep unknown tables for extensions and reject them, so the first
phase has to report a misspelling. This remains as a comment beside the
parser, where it matters.

### The library interface

8ec2fffe0 records the design session with the owner for the first release.
It covers the modules by use, the gathered inputs and the refinement on
default methods. The refinement came from imagining a staged check
added with a default that returns nothing. caed71ed7 found that the crate documentation and
the record overclaimed in several places, and opened the question about the `toml` crate.

1c0bd0b49 lists the items that Model published without any caller
and made private again. 5dca6b00c describes the writer that sent people to a
check they had not run. 7ef893a6d describes the duplicated explanation of
an omitted changelog entry.

### Snapshots of the index

c724bbf55 holds the specification. A third kind of tree was set aside because
every extension would repeat its handling of commits. The owner
approved after asking to have the cost to thaum examined, which came to two edits. The
specification expected the skipped checks to stay visible, since thaum lists them. It
did not claim that every extension would.

### Findings as data

The specification of structured findings at 40432ad56, in
docs/plans/specs/structured-findings/README.md, describes the commit label
that `commits` wrote into the field for the path.

## Trials

I exported the project to scratch space, built the checker there and wrote one
test file against the public library, using the `dirhome` mock project. All
of it ran on Linux, on an export of the branch taken just before 5ab00bb3e,
which by commit times is da0f92b25. That commit did not change the
behaviour examined here.

| Case | Observation |
| --- | --- |
| `git add --intent-to-add`, then `check --staged` with a trial extension | The snapshot holds no such path and gives no object id. `git show` on the same index entry succeeds with zero bytes. |
| A staged file that is not UTF-8 | The snapshot holds it and names its object. `read` omits it. |
| An extension that does nothing over a snapshot and reports nothing as not run | Its check appears among those performed and the run passes. |
| A finding without a source, raised over the trees of two commits | Two findings, neither naming its commit |
| `commits` over a range whose first commit lacks the table an extension claims | That commit stops in the first phase. The commit that adds the table passes. |
| A principle declared in two components | Stops in the third phase |
| A reliance on a kind of target that is not allowed | Stops in the third phase |
| A reliance on a design subject that does not exist | Passes the first three phases. The checker reports it in the last one, while `id` and `partition` answer normally. |

The fourth row settles the point left open in
`issue@check@a-placeless-finding-of-a-commit-s-tree-names-no-commit`. The issue
says that the behaviour was read in the code and not run. It can now be
recorded as a defect with a reproduction.

## A distinction the shared account blurs

`design@knowledge@validity-for-exploration` and
`issue@knowledge@validate-record-for-exploration` list a duplicate principle and
a missing target together. They have different causes.

- The third phase already refuses the duplicate. Partitions and tag selections
  miss it because they do not run the common phases over the whole record.
- No phase in Model refuses the missing target. Calling the existing function
  everywhere would leave this case open.

Both sentences in the shared account remain true of the operations they
describe. Whoever implements the single function should know that part of the
work is calling what exists and part is new.

## Reasons I supplied

The history does not state these. They should not be attributed to earlier
contributors.

- Git's answer for an intent-to-add file, a hook's temporary index and
  projects below a repository root are reasons to use the snapshot's methods.
  The benefit of the object id was already recorded.
- Whether a check belongs in Model should depend on which readers would
  be misled without it. This follows from the owner's direction on
  validity.
- A test that changes a mock project cannot describe an impossible tree.
- The table separating built-in conventions from declarations asks
  whether two sound projects could reasonably differ.
- Extension authors should add the table in the first commit of a branch. This
  applies the existing advice in
  `design@check@every-commit-judged-by-the-tip-checker`.

## Relations and marks

- `what-the-model-represents` now relies on
  `principle@validate-before-exploration`. Without the principle, its last section
  loses its reason.
- `nothing-of-a-project-is-compiled-in` now relies on
  `principle@declared-project-inputs`, which it applies.
- All other declared relations are preserved.
- The warning marks the silent omission of an extension's checks. Its
  premise is that authors report what they skip, and nothing enforces it.
- No defect or open question is marked as a gap.

## Issues affected

| Issue | Suggestion |
| --- | --- |
| `issue@check@the-batch-reader-rule-for-an-extension-names-no-rival` | Close. The alternative is now argued and tested. |
| `issue@check@a-placeless-finding-of-a-commit-s-tree-names-no-commit` | Turn into a defect with the reproduction above. |
| `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` | Keep. It rules out a dependency on Model because that crate is internal. The draft cites it as a current limit. |
| `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest` | Add a case for the single verdict, described next. |

## Open questions

### What should the single verdict know about extensions?

An unclaimed table is a finding of the first phase, and an extension's
generated files change which documents are read. A verdict therefore depends on the
extension's contribution being recorded first. A caller that forgets would get
a verdict about another record. The shared account already asks for the
configuration to be collected before the verdict. It leaves open whether
the function should refuse a manifest that nobody configured. The existing
issue suggests a type that only configuration can produce.

### How long will Rust extensions remain?

In the original discussion the owner preferred widening the documentation
model over adding extension points. At Q570 the owner went further and
said that in the long term they would rather remove the capability, naming thaum's
verbatim quotations as its only current reason. At Q574 they connected this
with distributing an installed executable. These were preferences about the
future, and no decision followed. The drafts describe current
use and limits. `issue@knowledge-architect@distribution-without-rust-extensions`
holds the question.

If that direction is taken, the subjects on Model would mostly survive. The two on an
extension's contribution and tables would lose their occasion, although the
reason to refuse a table nobody reads would remain.

### Should `Report` be closed to construction?

The baseline intended it and the code does not do it. I found no caller that
builds one outside Check, but thaum's current code was not available. This
could be a small defect or a statement that was never checked. I did not
open an issue.

## Verification and limits

I applied the drafts to an export of d961b9ec2 and built the checker from the
same sources. The untouched export passed. With the drafts alone the checker reported
three findings, which are the two citations above and the stale
docs/principles.md. After redirecting the test comment, removing the issue
and running `generate`, it passed. `show` opened all 18 subjects, and the tag
listings found the new gap and warning.

- I did not run the test suite or the other gates. The drafts change no code.
- The branch has moved past d961b9ec2, so repeat the check when integrating.
- Statements about thaum come from this repository's history and record. Its
  present code may differ, including how it lists skipped checks and caches editions.
- The 0.07 second measurement and the counts of modules and lines
  were read from the record and not repeated.
- I searched the history and the original discussion selectively. Nobody
  independent has reviewed the drafts.
