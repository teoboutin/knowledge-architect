# Typed readings of foundational entries

Read the milestone `milestone@plans@project-foundations` first. Begin from its reviewed design and the current
checker. All four Stage I slices share a branch and land together. The order below is the
order of development. Prepare the final commit series under the migration rule in
structural migration (`spec@project-foundations@structural-migration`) before merge review.

## Builds

Start with `path@model@src/manifest/registers.rs`, `path@model@src/records.rs` and `path@model@src/model.rs`.
Include the affected test, audit and documentation files in the planned paths.

1. In the model, distinguish goal, principle and assumption by typed identity at the
   boundary with the existing kind vocabulary. Keep generic records for common operations
   and project-defined kinds. Derive each foundation's directory, heading level, root
   ownership and applicability policy from its identity, including recognition before
   reading the manifest. Introduce and test this representation before registering the new
   home in the next slice.
2. Build typed views over a project's identified entries. Retain the identity, text and
   source site of each entry. A goal applies universally. A principle or assumption must
   expose a reading of its declared applicability. Represent all components or a nonempty
   selection of known components. A failed reading exposes the problems and their source
   locations. Never substitute an empty selection for uncertainty.
3. Give the optional reliance list and its items their own types. Read it on designs as
   well as principles and assumptions. Distinguish absence, a valid nonempty declaration
   and a malformed declaration. Preserve the target identity and the declaring site.
   A malformed declaration must remain diagnosable even when the target cannot resolve.
   Keep the source observations needed to report lists in prohibited places.
4. Expose one interpretation to checking and exploration through the model facade.
   Keep syntax extraction in the existing labelled-list parser. Put knowledge of valid
   combinations and source problems in a focused model module. Leave diagnostic wording,
   exit policy and selection consequences to callers. Compare observed lists and sites
   against the old interpretation on this checkout before changing the vocabulary.

## Claims

- Table-driven tests over the three kinds distinguish the root reference shape, level
  two for goals, level three for the other two, and the two applicability policies.
  A custom register with the same heading level retains its declared scope and semantics.
- Construct valid values directly in unit tests. Try empty, unknown and mixed wildcard
  sets at the construction boundary. Invalid input must identify its offending sites.
  Feed parsed Markdown with fenced and commented examples, misspelled labels, a second
  list and a missing list. Assert the observed problems independently of rendered text.
- Test missing, malformed and well-formed reliance independently of applicability.
  Give two entries the same slug in different registers. Give two design
  targets the same slug in different components. Dropping kind or component
  from target identity must break the test. A well-formed declaration with an
  unpersuasive argument remains readable. No declaration implies no recorded claim.
- Measure entry counts by kind and problem counts on the unchanged corpus. Explain
  differences, including which ones result from the planned change of label. A second
  parser in either downstream crate would allow the two consumers to disagree.

## Fixtures

Use these shared cases in model, checker and selection tests. Preserve observed
source sites even when the valid view represents a set. A warning here means
a visible selection notice and a checker finding.

| Observed source | Expected result |
| --- | --- |
| Same valid component twice in one list | Select by that component once. No new duplicate-name rule. |
| Wildcard repeated or mixed with a name | Invalid. Include with warning because the wildcard must stand alone. |
| Out-of-scope name plus a separate retired or recognizably malformed applicability label | Include with warning. A second possible declaration makes intent uncertain. |
| Required label misspelled beyond recognition and no valid declaration | Missing. Include with warning. |
| Optional reliance label with familiar words but wrong supported formatting | Diagnose the malformed form under the existing near-label rules. Keep applicability independent. |
| Arbitrary spelling error beyond recognition in optional reliance | Treat as prose. No inferred relation or promise to detect it. |


Use small typed values for pure tests and the model's document constructors for parser
tests. Add only the builders needed by these cases. Keep a real project for the later
integration tests of root discovery, file ownership and the walk.

## Audit subjects

Inspect `issue@model@resolver-rs-is-past-one-read` and
`issue@model@tree-rs-holds-the-plans-layout-beside-the-declared-paths`.
Route the new kind through existing root-kind handling. Prefer changes to the
registry and typed interpretation over separate new refusal or layout branches.
If a local refusal or tree edit proves necessary, weigh separating refusal
rendering or plan layout first. Keep unrelated moves out of the implementation.
Update the built-in inventory in `design@model@registers-are-declared`.

Read `path@model@src/manifest/registers.rs`, `path@model@src/records.rs`,
`path@model@src/entity.rs`, `path@model@src/model.rs` and `path@model@src/lib.rs`.
Check whether generic record projection loses a problem or source range required by
`path@check@src/check/lists.rs` or `path@query@src/graph.rs`. Keep parser changes
separate from domain interpretation. Split existing parsing code only if the two
responsibilities cannot be reviewed independently after introducing the new module.

## Fails alone on

A successful model build that silently omits a malformed list defeats the representation
even if all clean projects pass. An invalid applicability reading must survive a valid
reliance reading on the same entry and vice versa.

## Premises that expire

The old list spelling and two-register inventory serve as comparison inputs only.
The next slice (`spec@project-foundations@register-validation`) changes the live vocabulary. Carry
the typed representation and its validity boundary into the model design.

## What is already decided

Extend `design@model@design-principles` and `design@model@relies-on-list`.
Preserve `design@model@root-register-reference-has-no-anchor` and
`design@model@anchored-root-register-reference-is-malformed` for the enlarged set.
