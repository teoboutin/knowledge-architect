# Slice 3 — Read one configuration from each snapshot

Read `milestone@plans@supported-harnesses` first. Follow its “How the work is done”.

## Builds

1. Give the scanner the path, file kind and bytes of each input. Compare its old-layout
   projection with `Model::build` in `path@model@src/model.rs` and `commit_tree` in
   `path@check@src/commands/history/tree.rs`. Keep the existing entity vocabulary and check phases.
2. Separate harness selection in `path@model@src/manifest.rs` from version validation. Separate
   harness definitions in `path@model@src/entity.rs` from register lookup and required instruction
   paths in `path@model@src/tree.rs` from plan layout. Keep one interpretation of the manifest.
3. Add the new layout as an explicit input to the scanner's fixtures. Construct the logical
   entities from canonical installed Markdown alone. Resolve source findings using the origin
   map of slice two. Preserve checked references in the author's comments and distinguish
   copies of a fragment from two actual definitions within one entity.
4. Feed the working tree, index and history adapters through the same path classifier.
   Keep the model independent of disk traversal when the caller provides blobs. Activate
   new project requirements together with the writer in the last slice.

## Claims

- Extend `a_branch_that_renames_an_installed_section_passes_commits_on_every_commit` in
  `path@testing@tests/check_outcome/commits_trees.rs`. Rename a project extension's section,
  change the selected harnesses and repair the citation in the same commit. Both trees pass.
  Undo just the citation repair in a third tree. Only that tree fails. Replacing the earlier
  blobs with the tip's copies must fail the positive case.
- With a different unstaged file, the staged check still agrees with a commit of its index.
  Force a filesystem read in the adapter and require the test to catch it.
- Adding a link and TOML projection of the same agent leaves one entity. Introducing a
  duplicate authored name produces a finding. Feed every rendered path as a definition to
  demonstrate the first test fails. Suppress every duplicate to demonstrate the second fails.

## Fixtures

Keep the existing skipped-namespace test in `path@testing@tests/check_outcome/installed.rs`.
Use a tracked link with a relative target and a worktree where the same path is a regular
file. Supply each snapshot directly. Include a missing installed file with a valid source
so the currency check names the missing copy independently of resolution.

## Audit subjects

Read `Model::set_installed`, `harness_definitions`, `owned_path`, `read_tree` and
`commit_tree`. Trace the staged input and the checker's phase boundary. Review the
reference lints and each caller that currently equates ownership with a name prefix.

## Fails alone on

A reference in an unchanged commit depends on today's checkout, or adding a renderer
changes the number of logical definitions.

## Premises that expire

The fixtures can name the proposed layout before the command accepts it. The adoption
slice switches the live manifest, writers, readers and project tree together. This does
not commit the checker to supporting an obsolete manifest forever.

## What is already decided

Keep `design@model@installed-entities-from-the-tree` and
`design@check@only-check-compares-installed-files`. Rewrite the paths and activation rules
in `design@model@harness-kinds`, `design@model@harness-entity-names`,
`design@model@root-instructions-alone-modelled` and `design@model@unusable-harness-name-is-a-finding`
when activating. Revisit `design@check@installed-copies-read-at-the-level-entries` for
project-authored spans. Keep the root instructions entity unique. Scoped files remain
addressable by path. Update model fixtures and the checker reference help in that change.

### Before editing resolution

Move the inline reference fixtures out of `path@check@src/check/references.rs`. Exercise the
directory-to-link transition using the index mode and commit blobs while the working tree
holds the opposite layout. A stale citation in an ordinary document must fail. A commit
message can resolve against either tree and would mask this error. A repair for a removed
entry must never retarget a bare name to a different entity. Use words for the removed
entry and test a surviving namesake. For a point inside a section use its slug and describe
the point in words. This move creates no new need for finer anchors.

Add a positive case for `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`.
With a link at the tip, check an older document and commit message naming an existing child
of the former directory. The whole batch must resolve despite current ignore behaviour.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@check@backticked-bare-id` | Root sections now come from shared instructions. Update the scope description and keep one candidate per identity. | 2, 4, 8, 14, 16, 17, 20 |
| `design@check@citation-free-paths` | The entries restriction must follow project instruction sections across both renderings. | 2, 5, 8, 10, 14, 15, 16, 17, 21, 23 |
| `design@knowledge-architect@phases-gate-the-report` | Replace the phase 2 root document and phase 4 primer import assumptions. Preserve final-phase installation findings and commit-local entity projection. | 5, 7, 10, 14, 15, 18, 19, 22 |
| `design@model@harness-kinds` | Codex alone needs the four kinds currently restricted to Claude. Define once from canonical files even when both run. | 5, 8, 12, 14 |
| `design@model@root-instructions-alone-modelled` | AGENTS.md replaces the root Claude document as canonical. Keep scoped files outside the section namespace. | — |
| `design@model@harness-entity-names` | Shared identities extend the Claude filename and name agreement rule to Codex renderings. | 1, 11 |
| `design@model@unusable-harness-name-is-a-finding` | Apply common citation checks across selections and distinguish Claude loading restrictions from Codex restrictions. | — |
| `design@model@components-carry-the-same-documents` | D1 removes scoped files from required Component documents for every selection. | 3, 10, 12, 13, 21, 24 |
| `design@model@one-entity-table` | The single table remains but its Claude-only kind gate excludes Codex-only definitions. | 2, 6, 9 |
| `design@model@links-are-no-documents` | Allowing managed Claude links changes the phase-two refusal. Verify their mode and target separately without reading them as documents. | — |
| `design@model@section-homes-carry-slugs` | The canonical root and supported selections change section homes. Preserve level-two slug checks at editable sources. | 1, 5, 11, 14 |

1. `path@agent-skills@content/skills/agent-configuration/SKILL.md`
2. `path@agent-skills@docs/design/documents-point.md`
3. `path@agent-skills@docs/design/shipped-set.md`
4. `path@check@README.md`
5. `path@check@docs/design/agent-configuration.md`
6. `path@check@docs/design/commit-messages.md`
7. `path@check@docs/design/extensions-and-api.md`
8. `path@check@docs/design/reference-lints.md`
9. `path@check@docs/design/registers.md`
10. `path@check@docs/design/run-model.md`
11. `path@model@docs/design/agent-configuration.md`
12. `path@model@docs/design/anchors.md`
13. `path@model@docs/design/changelogs.md`
14. `path@model@docs/design/entities-and-headings.md`
15. `path@model@docs/design/git-and-the-walk.md`
16. `path@model@docs/design/paths-and-links.md`
17. `path@model@docs/design/reference-lints.md`
18. `path@model@docs/design/registers.md`
19. `register@query@design`
20. `register@transcript@design`
21. `path@knowledge-architect@docs/design/naming-and-packaging.md`
22. `path@knowledge-architect@docs/design/run-phases.md`
23. `path@knowledge-architect@docs/design/versions-and-releases.md`
24. `path@knowledge-architect@docs/principles/the-checker.md`

## Decided design

### Resolution and currency answer different questions

| Input | Definitions | Currency |
| --- | --- | --- |
| Working tree | Its installed Markdown | Compare with assembly from working sources |
| Staged tree | Staged installed blobs | Compare with assembly from staged sources |
| Commit | That commit's installed blobs | No regeneration against the current bundle |

Claude links and Codex renderings deliver definitions. They do not create additional names.
A link blob is a target path. Never follow it into the active checkout for a historical read.
Keep findings about source syntax separate from findings about generated byte differences.
A change to a required path follows the first-commit rule. No historical assembler is needed.

## Harvest

Update the model's agent configuration design and checker's comparison design with the
snapshot boundary, tests and ownership rules. Record the surviving reason for
`thread@supported-harnesses@historical-agent-configuration` and the identity rule of
`thread@supported-harnesses@source-and-installation`.
