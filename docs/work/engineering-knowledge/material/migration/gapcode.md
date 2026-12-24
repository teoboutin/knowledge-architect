# Correctness and architecture review of implementation gaps

This review covers 5c7f31082..c6fd598d4 against
`docs/plans/engineering-knowledge/implementation-gaps.md`. Line numbers
refer to c6fd598d4.

## Verdict

I found no defect that should block integration. On sound records the
heading model, the selection by tag and the delivery of direct premises
do what the plan asks. Three points deserve attention first. The first
concerns the accuracy of the very gaps this branch records. The second
weakens the information delivered to a reader. The third is a rationale
that does not match observed checker behaviour.

The planned mutation checks did not finish. The test gaps below come from
reading the tests and have not been confirmed by a surviving mutation.

## Findings

### 1. Duplicate declarations pass through selections and no gap says so

Severity is moderate. The behaviour is confirmed. It matches the wider
work already deferred, so the repair wanted here is to the record.

In a two-component fixture I defined `principle@keep-original` in both
components. The checker reported both sites and exited 1. These operations
still answered.

| Command | Result |
| --- | --- |
| `show 'register@*@design' --tag implementation-gap` | Exit 0 with a normal outline and no notice, although both definitions are inside the requested scope |
| `partition design` | Exit 0 with all five entries and no notice |
| `show design@io@read-files` | Exit 0. It names the premise as unavailable and says that competing definitions prevent listing applications |
| `show principle@read-rule`, an unrelated principle | Exit 2 naming the competing definitions |
| `id keep-original` | Exit 2 |

`principle@validate-before-exploration` opens by asking the reader to try
three kinds of damage. One is duplicating an identity in another component
(`crates/knowledge/docs/design/project-knowledge/reading-explanations.md:68`).
The gap marked inside it at line 87 mentions unreadable sources and missing
subjects only. The gaps for partitions and tag selection, at lines 34 and
121 of `crates/knowledge/query/docs/design/general/selecting-material-for-investigation.md`,
speak of damage outside the selection. Here the damage is inside it.
The table of damage under “The real case” in the plan also omits this case.

The cause is that each design register is valid by itself. `select` in
`crates/knowledge/query/src/tagged.rs` refuses only when an individual
register is invalid. Uniqueness across the project is established elsewhere.

I suggest adding duplicate identities to the principle's gap and to the
two query gaps. The issue `issue@knowledge@validate-record-for-exploration`
should list the case too. Refusing in the code belongs to that wider work.

The same passages could be clearer about missing premises. The principle's
gap says that “others” accept a reliance on a missing subject. Lookups,
partitions and tag selections accept it as well. In a fixture with a missing
premise, a tag selection without a match exited 1 with its ordinary empty
answer and gave no notice. The plan's table records that the selection answers.
The maintained account of tag selection does not mention it.

### 2. Premise summaries lose the position of each gap

Severity is low to moderate. The behaviour is confirmed.

A fixture subject had an outer gap, another nested in it and a third inside
a principle. All three were titled “What remains”. Relying on the subject gave
this summary.

```text
- Keep results — `design@solver@keep-results`
  Used by `design@solver@uses-itself`
  - Implementation gap — What remains
  - Implementation gap — What remains
  - Implementation gap — What remains
```

The tag outline of the same subject showed the enclosing headings and a
source location for every match. The plan justifies that outline by saying
that a gap inside a principle limits the principle while the same title
beside it may not. That argument applies equally to a premise summary,
whose reader has to decide which part affects their use.

`gaps` in `crates/knowledge/query/src/premises.rs:130` copies only the title
of each heading, so the renderer cannot recover the context. The typed
intermediate form has already lost it.

The plan asks only for the citation and the gap headings, so this meets its
letter. The handbook also advises titles that name the missing behaviour,
which reduces the risk. Keeping the enclosing titles or the source location
in `Limits::Gaps` would be a small improvement. The author may reasonably
accept the present form, in which case the design could say why the two
presentations differ.

### 3. The reason for keeping competing declarations is doubtful

Severity is low. The observations are confirmed. The conclusion about
the alternative is an inference, because I did not run a build without
the behaviour.

`crates/knowledge/model/docs/design/registers.md:71` says that dropping
a sound declaration from a refused heading would make every citation of it
look dangling. The comment at `crates/knowledge/model/src/subjects/read.rs:574`
and the plan's table give the same reason.

I gave a cited principle a second marker. The checker reported one finding
in phase 3 and stated that phase 4 was not judged. In a separate fixture
whose registers were sound, a missing citation target appeared in the full
run. The refused heading therefore seems to stop the reference check before
any dangling citation could be reported. `id` and `show` on that principle
both refused for the broken register too.

Keeping the definition is harmless and may serve a library caller that
reads definitions from a broken register. I suggest naming the caller that
benefits or softening the claim. The unit test in
`crates/knowledge/model/src/subjects/tests.rs` establishes that definitions
are retained. It does not establish the consequence given as the reason.

### 4. Unavailable premises appear under a heading that asserts a gap

Severity is minor and the behaviour is confirmed. A mistyped or duplicated
design premise is listed under “Implementation gaps in direct premises”
with “Unavailable. Check the citation and the target register.” The line
itself is accurate and better than silence. The section title at
`crates/knowledge/query/src/premises.rs:158` still classifies an unknown
state as a gap. A neutral title such as “Direct design premises to check”
would cover both cases.

## Test gaps found by reading

These are places where a plausible mistake might pass. I looked at the
new tests in `premises/tests.rs`, `tagged/tests.rs`, the model tests and
`crates/testing/tests/foundations.rs`. An older test elsewhere could cover
one of them.

| Behaviour | What the new tests leave open |
| --- | --- |
| A premise with competing definitions is unavailable, from `Entities::declaration` at `crates/knowledge/model/src/entity.rs:1217` | The unavailable test uses a broken register and a missing subject. Accepting the first of two definitions could pass. |
| A declaration opened alone brings only its own premises, at `crates/knowledge/query/src/premises.rs:60` | No case gives a principle and an assumption the same identifier, which the project permits. Ignoring the kind could pass. |
| `--bodies` includes the direct premises of each match | The end-to-end test counts bodies and introductions. Its matching subject declares no premise, so losing the summary could pass. |
| Every broken register in scope is reported | The refusal test has one broken register. Stopping at the first could pass. |
| Unknown components and areas exit 1 through the command | The selection test covers an unknown area. The end-to-end test covers exits 0 and 2 and an empty selection. |

The first and third seem most worth adding. They protect promises made
in the query design.

## What I checked and found sound

I used a two-component fixture with nested areas and the built command.

- Valid tags and declarations were read. Competing markers in either order,
  repetitions, unknown and empty tags, wrong levels, invalid identifiers,
  leading markers, markers inside titles and design tags on area, subject
  and grounding headings were all reported at their line. The messages
  suggest a repair for the common mistakes.
- `design-area@solver@store` included its nested area and excluded the
  sibling `stores`. A partial area name, an unknown area and an unknown
  component exited 1.
- Matches kept authored order and their enclosing headings. A subject with
  three matches appeared once with `--bodies`.
- A principle opened alone brought its own premises. Its host brought those
  of the whole subject. A leaf area and a partition combined several uses
  of one premise and named each source.
- A premise that is a principle or an assumption used only its own extent.
  Mentions, warnings and indirect premises produced no gap indication.
  Applicability conditions of findings still appeared.
- A dependent subject never entered the inventory because of its premise.
- Tag selection on a grounding area, on the assumptions collection or on
  text that is not a reference exited 2. So did combining it with
  `--without-supplement`.
- An invalid design register or an invalid UTF-8 design file inside the
  requested scope stopped the selection with exit 2. The same damage outside
  the scope went unmentioned, as the marked gap says.

On the project's own record, `check` passed. The inventory listed six gaps
in six of 681 subjects, matching the principle and five query subjects
described in the plan. Partitioning the whole design register showed the
gap of `principle@validate-before-exploration` for the two subjects that
declare reliance on it.

## Architecture

Selection returns typed data and rendering is separate, as the plan asks.
Lookups, partitions and `--bodies` share the same item and premise
code, which makes disagreement between them less likely. One exclusive
`HeadingMeaning` removes the ambiguous states of the previous fields.
Identities and extents come from the model and are not parsed again.

`limits` in `premises.rs` searches the target register for every use.
A debug build partitioned the whole project with bodies in about 1.2 seconds,
so I see no reason to add an index now.

Removing `tag:alternative` needs no migration entry. The latest release
tag, v0.12.0, contains neither design tag. The changed signature of the
query crate's `show` needs none either, since that crate is documented as
internal.

One lead remains open. `cli::ShowArgs` is public and its new `tag` field has
type `DesignTag`. A search of the facade's root file and its public path
tests found no mention of that type. A consumer building the arguments
in code with a tag may have no supported path to name it. I did not
compile such a consumer. Passing `None` or parsing a command line is
unaffected.

## Verification and limits

- The tests of the model, query, check, methodology, command-line and
  testing packages passed, 1299 in all with no failure. An earlier run
  failed because temporary projects were created inside another Git
  worktree. Moving the temporary directory outside any worktree resolved
  every failure without a source change.
- Clippy with warnings denied passed for the model, query and command-line
  packages. The formatting check passed for the workspace.
- I did not run the complete project gates, the documentation build or the
  tests of the other packages.
- Mutation checks were prepared but interrupted before giving any result.
- I did not test the audit inventory on damaged records, the tag command
  inside a managed worker, Windows or a consumer built on the library facade.
- I read the changed handbook guidance alongside the design. Nobody has
  observed a fresh reader using it, as the plan also states.
