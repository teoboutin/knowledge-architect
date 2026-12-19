# Release changelog review

Apply this standard to the changelog axis. Establish the facts independently at the
assigned commit. Cover the version being released in every crate's CHANGELOG.md, every
change in `v<previous>..<commit under review>` and the arguments recorded over that range.
If assigned specific predicates or a shorter range, judge only those and state the
coverage. Only a reader given the whole range can judge net effect.

Leave the merits of the changes to the other axes. Rely on `cargo klarch check` for
preambles, section order, entry grammar, category admission, bump arithmetic, package
inclusion, generated files and forbidden reference spans. Check the meaning yourself.

Read these five decisions in full before judging entries.

- `design@knowledge-architect@this-repository-s-consumer-interface`
- `design@knowledge-architect@changelog-entries`
- `design@knowledge-architect@entry-owning-component`
- `design@knowledge-architect@changelog-section-fixed-at-release`
- `design@knowledge-architect@versioning-policy`

## Is an entry missing?

Walk the range commit by commit. Check the log and each commit's diff. A combined patch
can hide intermediate changes. Trace every change of the consumer interface wherever it
lands, including manifests and delivered instructions. Apply the entry tests. A consumer
change classified as minor or major always passes the migration or new-feature test.
Tests, gates and xtask commands local to this repository, internal API changes consumers
never encounter and files shipped only for reading such as changelogs are at most a patch
and owe no entry.

## Is an entry wrong?

- Match the category to the test passed and the class to the bump table.
- Require an entry in each crate through whose interface the consumer meets the change.
  Check changes to entry placement itself. Exclude purely internal crates.
- Require migration entries to say what the consumer changes.
- Judge the release's net effect. Omit changes reversed inside the range. Fold changes
  to a new addition into the entry introducing it.
- Trace each claim about what the checker reports, refuses or accepts through the code
  at the assigned commit. If the code leaves doubt, specify a probe using the checker
  built from that commit on a copy of a mock project outside the tree.

## Did a released statement change?

Compare the content of each touched released section. Structure may change. Report every
altered statement even when the mechanical checks pass.

## Does a decision rely on future breaking cost?

Read every added or rewritten design head, rejected entry and commit message. Flag a
choice defended by a future cost to consumers without naming a present cost, under
`design@knowledge-architect@capability-cost-before-migration`. A migration is a present cost, ranked after
loss of capability by `design@knowledge-architect@capability-cost-before-migration`.
A version bump supplies no argument either way.

## Report

Use the assigned report format. Work read-only. For each finding identify the predicate,
commit, file and line, quote the sentence or hunk and give the reproduction. For a missing
entry supply proposed wording. Report outside concerns separately without reviewing them.
Omit style preferences. State a clean result explicitly only for completed checks.

Report unavailable evidence as a gap. Specify the exact comparison or probe needed,
including any per-commit patches missing from the supplied range. The main session obtains
that evidence for independent assessment. Leave the check open until verified.
