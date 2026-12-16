# Slice 8 — Activate the complete installation

Read `milestone@plans@supported-harnesses` first. Follow its “How the work is done”.

## Builds

1. Compare a dry in-memory installation plan against the existing Claude fixture. Separate
   assembly from `install_into` in `path@check@src/agents.rs`. Keep path validation and writes
   together in `path@check@src/commands/apply.rs`. Preserve staged checks and mixed-state refusal.
2. Implement the ownership table and preflight the complete set of creates, replacements,
   links and deletions. Compare raw bytes for explicit installation. For text currency in
   `check` and `check --fix` normalise CRLF to LF. For opaque assets always compare
   raw bytes. Test the same CRLF-only difference through all three commands. Detect aliases and case collisions on the destination platform.
3. Share scaffold construction across `init` and `new_component` in `path@create@src/command.rs`.
   Keep the CLI argument declarations in the existing command enum. Use the existing
   manifest list to select the outputs. A new project can edit that list and reinstall.
   Keep edits to unrelated manifest content and settings out of the installation.
4. Activate the new layout on one passing tree with the manifest, checker, whole shipped
   set, required documents, ignore rules, test projects, references, setup instructions and
   this repository's own configuration. Include both harnesses here. Follow the first-commit
   rule if a preparatory step would fail the new checker. Treat this as a major change
   under the repository's versioning policy. Give the CLI and workflow their migration text.
5. Exercise the adoption matrix and read every change to the installed text against its
   source. Run the gates and record the results. Only then add Codex to the supported list.

## Claims

- For each row of the milestone matrix, initialise a project, add a nested Component,
  install twice, check the tree and its index and judge a commit. The second run has an
  empty diff. Reverse the order of the two harnesses. Duplicating common output must fail.
- Switch both ways between the single-harness rows through the combined row. Obsolete
  managed files disappear, an unrelated setting and project workflow survive and every
  listed link resolves within the project. Make the installer follow an unexpected link
  in an isolated fixture and assert the sentinel remains unchanged.
- Create a collision at the last destination. Compare all prior bytes, index and existing
  links after refusal. Disable the last preflight check and require a failure. Include
  an occupied root instruction file and a project-owned skill with no source.
- Change a shared fragment, observe a source finding, regenerate, stage only one of
  several outputs and require the index check to detect the incomplete set. Restore a
  consistent index in the fixture. Manually corrupt one generated copy and require its
  finding to name regeneration. Compare working, staged and historical verdicts separately.
- A local file at the principal root stays ignored and is never bundled. Force it into a
  fixture commit and require a finding. Omit the rule in a second project and require a
  finding even when user-level ignores conceal it.
- Run the workflow capability checks on Claude alone, Codex alone and a mixed branch.
  Inspect discovery, independent dispatch, a search and an audit procedure without native
  workflows, and evidence extraction. Remove a mandatory capability in a fixture and check
  which observation fails. Keep the synthetic tests confined to tool and harness mechanics.

## Fixtures

Use projects under `testing/tests/projects/` and temporary Git histories. Cover nested
Components, an existing checkout, a checkout without Git under the existing creation
exception, the empty harness list, unknown harnesses, LF and CRLF, a dangling link,
a checkout materialising links as text, an occupied destination and an obsolete project
definition. Exercise the actual installation on Linux, macOS and Windows.

## Audit subjects

Read `path@model@src/manifest.rs` functions `resolve_agents` and `owned_path`,
`path@check@src/agents.rs` functions `install_into` and `owned_on_disk`, the checker's agent
findings, `path@create@src/command.rs`, the staged writer, Git listing, command help, setup
and the existing project-specific agent configuration. Review the project location and
citation-free globs in `knowledge-architect.toml`, all README adoption instructions,
the workflow tests, fixtures and package metadata.

## Fails alone on

The rendered fixture is correct before installation but the wrong bytes reach disk, or
an installation damages a user's existing work.

## Premises that expire

The old layout remains active until this cutover. The migration instructions must work
from the last Claude-only release. Keep them in the changelog after the plan leaves.

## What is already decided

Rewrite `design@check@agents-table`, `design@check@owned-namespace-check`,
`design@check@installed-files-compared-by-bytes`, `design@check@local-file-ignored`,
`design@check@local-file-committed-is-a-finding` and `design@check@primer-import-line`.
Retire the import-only tests of `design@check@import-on-first-line` and
`design@check@import-line-exact-bytes` with replacement tests for the generated bootstrap.
Preserve the refusal before writes of `design@create@init-asks-no-confirmation` and the
authorship protection of `design@create@init-keeps-existing-files`. Update
`design@create@init-command` and `design@create@component-command` in the activation commit.

### Activation guards

Reuse the command test split of slice 1. Exercise both link modes of
D2 and require deliberate conversion of verified outputs. Test a foreign directory in each
direction. A new clone must be able to check without relying on an untracked ownership
marker. Preserve existing file contents if initialisation encounters any occupied destination.
Keep the empty selection free of installer writes. Treat the authoring migration as a breaking
release under the project's version policy.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@create@init-command` | Codex alone and the shared local file displace the mandatory Claude declaration and ignore path. | 10, 18, 24, 30, 54 |
| `design@create@init-asks-no-confirmation` | Managed links are nonregular destinations and unknown files require protection even inside the former namespace. | 28, 30, 31, 57, 66 |
| `design@create@init-keeps-existing-files` | Adoption must preserve existing instructions while moving to generated files and changing deletion rights. | 28, 30, 31, 66 |
| `design@check@a-fix-counts-the-installer-s-namespace-whole` | A namespace expanded to project paths could delete unknown files on adoption. Define ownership before allowing whole namespace removal. | 64 |
| `design@check@fix-scope` | Root instructions become generated and links require explicit admission. Revise the handwritten import case and restrict apply to deterministic owned outputs. | 17, 19, 22, 25, 66 |
| `design@check@the-regime-has-no-opt-out` | Revise the Claude document list and shipped-only checking rationale for composed files. Selection changes required documents while rules still cover project sources. | 18, 19, 20, 24, 25, 27, 39, 42, 44, 48, 65 |
| `design@check@agents-table` | Codex and joint selection widen the accepted values. Preserve empty selection and specify the default. | 26, 28, 38, 39, 50, 64, 65 |
| `design@check@local-file-ignored` | Change the required ignore target and its repair to the shared local.md for each enabled combination. | 10, 18, 30 |
| `design@check@local-file-committed-is-a-finding` | Move the prohibition to the new path for every judged commit even after later removal. | 18 |
| `design@check@installed-copies-read-at-the-level-entries` | Reporting once at source changes the installed-copy finding location. Preserve checks of matched historical copies. | 2, 13, 18, 25, 38, 41, 42, 43 |
| `design@check@owned-namespace-check` | Generated roots, shared directories and project extensions replace prefix-only ownership. Protect unknown files before cleanup. | 2, 6, 10, 13, 18, 22, 30, 40, 64, 66 |
| `design@check@installed-files-compared-by-bytes` | Compute expected bytes from project additions plus the pinned bundle for each selection. Normalise text only for currency. Explicit installation compares bytes. | 3, 6, 10, 18, 23, 28, 41, 54, 55 |
| `design@check@primer-import-line` | Generated instructions and Claude links displace a project-written import at the old location. | 11, 18, 27 |
| `design@check@import-on-first-line` | Explicit loading replaces the first-line guarantee. Verify delivery in fresh contexts. | 5, 18, 64 |
| `design@check@import-line-exact-bytes` | The generated read instruction replaces the exact import comparison and its repair. | 5 |
| `design@knowledge-architect@install-beside-the-installed-file-check` | Project additions mean the compared set now depends on sources beyond shipped text and manifest. Retain one common plan for writing and comparison. | 54 |
| `design@knowledge-architect@this-repository-s-consumer-interface` | Extend the interface inventory to cover authoring grammar, layout and behaviour while listing the configuration crate as internal. | 1, 2, 13, 16, 21, 29, 33, 35, 37, 44, 46, 47, 49, 51, 53, 54, 55, 59 |
| `principle@nothing-of-a-project-is-compiled-in` | The root import and title described as compiled starting text change with explicit reading. Keep harness selection and project additions in project files. | 17, 19, 24, 30, 36, 37, 39, 40, 42, 60, 61, 63 |
| `principle@reviews-judge-by-the-writer-s-criteria` | The current criteria enumerate root and scoped CLAUDE.md. Give independent reviewers the root and relevant grounding under D1. | 4, 7, 9, 12 |
| `principle@ask-by-reliance` | The Claude-only ask is obsolete. State required capabilities and any new ignore requirement where relied upon. Manual dispatch keeps native workflows optional. | 5, 8, 10, 12, 14, 15, 19, 32, 52, 58, 60, 61, 62, 65 |
| `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | Moving reusable slots outside Git changes the stated example. Justify isolation there and resolve the unshipped namespace deletion conflict before adopting existing files. | 30, 31, 34, 36, 40, 45, 52, 56, 60, 61, 62 |

1. `path@agent-config@agents/klarch-changelog-reviewer.md`
2. CLAUDE.md
3. `path@agent-skills@README.md`
4. `path@agent-skills@content/agents/spec-first-reviewer.md`
5. `path@agent-skills@content/skills/setup/SKILL.md`
6. `register@agent-skills@design`
7. `path@agent-skills@docs/design/design-skill-and-heads.md`
8. `path@agent-skills@docs/design/development.md`
9. `path@agent-skills@docs/design/how-installed-text-changes.md`
10. `path@agent-skills@docs/design/project-configuration.md`
11. `path@agent-skills@docs/design/retrospective.md`
12. `path@agent-skills@docs/design/reviews.md`
13. `path@agent-skills@docs/design/shipped-set.md`
14. `path@agent-skills@docs/design/what-earns-a-record.md`
15. `path@agent-skills@docs/design/where-a-session-works.md`
16. `path@cargo-reader@README.md`
17. `path@check@README.md`
18. `path@check@docs/design/agent-configuration.md`
19. `path@check@docs/design/changelogs.md`
20. `path@check@docs/design/entities-and-headings.md`
21. `path@check@docs/design/extensions-and-api.md`
22. `path@check@docs/design/generated-files-and-fixes.md`
23. `path@check@docs/design/git-and-the-walk.md`
24. `path@check@docs/design/prose.md`
25. `path@check@docs/design/reference-lints.md`
26. `path@check@docs/design/run-model.md`
27. `register@check@rejected`
28. `path@cli@README.md`
29. `path@create@README.md`
30. `register@create@design`
31. `register@create@rejected`
32. `register@gates@design`
33. `path@git@README.md`
34. `register@git@design`
35. `path@history@README.md`
36. `register@history@design`
37. `path@model@README.md`
38. `path@model@docs/design/agent-configuration.md`
39. `path@model@docs/design/anchors.md`
40. `path@model@docs/design/changelogs.md`
41. `path@model@docs/design/git-and-the-walk.md`
42. `path@model@docs/design/plan-documents.md`
43. `path@model@docs/design/reference-lints.md`
44. `path@model@docs/design/the-crate.md`
45. `register@mutate@design`
46. `path@query@README.md`
47. `register@query@design`
48. `register@testing@design`
49. `path@transcript@README.md`
50. `register@transcript@design`
51. `path@worktree-pool@README.md`
52. `register@worktree-pool@design`
53. `path@knowledge-architect@docs/design/build-and-tests.md`
54. `path@knowledge-architect@docs/design/components.md`
55. `path@knowledge-architect@docs/design/naming-and-packaging.md`
56. `path@knowledge-architect@docs/design/reaching-main.md`
57. `path@knowledge-architect@docs/design/run-phases.md`
58. `path@knowledge-architect@docs/design/tools-and-workflow.md`
59. `path@knowledge-architect@docs/design/versions-and-releases.md`
60. `milestone@plans@history-commands` (README.md)
61. `milestone@plans@history-commands` (deliberation.md)
62. `milestone@plans@history-commands` (harvested/replay-and-gather/README.md)
63. `milestone@plans@history-commands` (harvested/write-side-and-reword/README.md)
64. `path@knowledge-architect@docs/principles/the-checker.md`
65. `path@knowledge-architect@docs/principles/the-record-and-the-workflow.md`
66. `path@knowledge-architect@docs/principles/the-tools.md`

## Decided design

### Ownership after adoption

| Path | Writer and constraint |
| --- | --- |
| `.knowledge-architect/` source directories | Authors, seeded by creation only when absent |
| `.knowledge-architect/PRIMER.md` | Installer |
| `.knowledge-architect/local.md` | Machine owner or session, ignored, shared from principal checkout |
| `.knowledge-architect/worktrees/` | Pool only, ignored |
| Root `AGENTS.md` | Installer from the matching source |
| `.agents/skills/` and `.agents/agents/` | Generated in full, reserved even for unprefixed definitions |
| Other `.agents/` entries | Outside installer ownership |
| .claude/skills and .claude/agents | Relative links to `../.agents/skills` and `../.agents/agents` |
| .claude/workflows/ | Only bundled names in the installer namespace |
| `.codex/agents/` | Rendered agent definitions |
| Other harness configuration | Preserve |

D2 selects relative links by default. Set `claude-links = false` in `[agents]` for tracked copies.
Check the link itself and its exact target. No arbitrary link traversal is needed. When
Git or the operating system cannot provide usable directory links, test a checked copy of
the same generated directories as the portability fallback. Decide the representation
for the whole tracked project, so a checkout on a second platform never rewrites a link
to a directory merely because it ran the installer. Demonstrate the chosen fallback before
claiming support on a platform.

### Transition safely

Under D1, remove scoped requirements from the checker, scaffolds, templates, fixtures
and review briefs. Test creation of a nested Component without an instruction file in
each selection. Remove this repository’s old scoped files only after slice 7 accounts
for their contents. Preserve unrelated project files, including optional scoped files.
Tell adopters how to inspect legacy files for discovery conflicts and migrate manually.

Inventory old instructions, local files, named skills, agents and supporting files first.
Copy authored content to its source home and compare before removing any earlier copy.
Keep local content out of Git. Preserve project extensions separately. Replace the Claude
primer import with the generated explicit read and resolve the local-file discovery conflict.
Map the project agent-configuration location to the neutral tree and update citations.
On initial adoption an occupied destination with no established owner is a refusal with
directions to move the content. The installer cannot infer consent from a matching filename.
A collision must leave the entire project intact. Enforce the reserved prefix in authored
names and allow it as an extension target. Never follow a foreign link to delete a file.

Once adopted, source removal removes its generated definition. Distinguish the empty list,
where installation is disabled, from removal of one harness while another remains. Explain
cleanup on opting out without deleting what has become ordinary project content.

## Harvest

Update the checker, create, model and workflow design records together with the installed
files. The root lists supported harnesses and the public authoring interface. Preserve
`thread@supported-harnesses@generated-ownership`,
`thread@supported-harnesses@symlink-management` and `thread@supported-harnesses@authoring-interface`
in the relevant homes. Verify the generated changelog, references and all required indexes.
