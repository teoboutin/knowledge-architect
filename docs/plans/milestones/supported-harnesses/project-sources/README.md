# Slice 2 — Assemble the project's sources

Read `milestone@plans@supported-harnesses` first. Follow its “How the work is done”.

## Builds

1. Read an empty project source set alongside the bundle and compare with slice one.
   Keep the operation in memory. Treat unreadable files, duplicate logical names and
   ambiguous relative paths as errors before producing a write plan.
2. Parse project files with the shared source grammar. Split front matter from Markdown.
   Apply the existing comment and fragment rules to authored instruction text. Carry each
   text span's original path, line and inclusion chain through expansion. Reject missing
   fragments and cycles with the chain. Copy other assets byte for byte.
3. Compose extensions with the matching bundled definition exactly once. Preserve identity,
   required instructions and supporting files. Report the source of every invalid target.
4. Expose both the expanded author view and the installed view to the model. Compare a
   source span across the two. Document the grammar in the installation instructions.

## Claims

- One bad reference in a fragment included twice has one location with both uses available.
  A test substitutes an installed location for the source and must fail.
- Repeating assembly over identical inputs in a different discovery order produces the same
  bytes. Reverse inclusion order in a test implementation to expose unintended sorting.
- A project addition survives both renderers. Dropping its trigger or changing a tool field
  instead of appending the instructions fails the paired fixture.
- Unknown targets, duplicate extensions, conflicting names and attempts to escape the source
  root produce no write plan. Remove one refusal at a time to show each fixture detects it.

## Fixtures

Use a standalone release skill with an executable script and an opaque asset, a development
extension without a new trigger, a retrospective intake extension that adds a trigger and a
reviewer extension that names a further location to check. Give the reviewer and the skill
one common fragment. Add a cycle and a missing target in separate negative fixtures.

## Audit subjects

Read the parser of slice one, the project skills for development and retrospective intake,
the setup and agent-configuration skills, and the reference scanner. Compare the Agent Skills
specification at https://agentskills.io/specification with the fields the renderers consume.

## Fails alone on

The assembled definition loses a local trigger, misplaces a source line or interprets a
supporting script as templated prose before any files have been installed.

## Premises that expire

The installer still writes the prior layout. Exercise project sources in library fixtures
until the adoption slice can install and check the same output in one change.

## What is already decided

Reuse `design@agent-skills@shipped-text-line-comments` and
`design@agent-skills@shared-text-fragment`. Rewrite `design@agent-skills@overlay-by-separate-skills`
for additive composition at adoption. Keep the reason for `design@agent-skills@no-routing-table`.
The target belongs to the extension itself. Revise `design@knowledge-architect@this-repository-s-consumer-interface`
when the syntax first ships to adopters. Update the agent-configuration and setup instructions
and the project skill loading rule in the same activation.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@agent-skills@content-mirrors-the-install-layout` | Per-project assembly and multiple outputs break the build's final install-path mapping. Retain exhaustive source discovery and rejection of unmapped files. | 1, 9 |
| `design@agent-skills@overlay-by-separate-skills` | Project additions to installed bodies, triggers and briefs widen the separate skill overlay. | 2, 3, 4, 5, 6, 7, 8 |

1. `path@agent-skills@CLAUDE.md`
2. `path@agent-skills@README.md`
3. `path@agent-skills@content/skills/retrospective/SKILL.md`
4. `path@agent-skills@docs/design/development.md`
5. `path@agent-skills@docs/design/project-configuration.md`
6. `path@agent-skills@docs/design/retrospective.md`
7. `path@check@docs/design/agent-configuration.md`
8. `path@check@docs/design/generated-files-and-fixes.md`
9. `path@model@docs/design/agent-configuration.md`

## Decided design

### Authors edit one tree

All paths in this table are under `.knowledge-architect/`. D1 leaves one instruction source per project.

| Source | Meaning |
| --- | --- |
| `instructions/root.md` | Project body of the root AGENTS.md |
| `skills/<name>/SKILL.md` and siblings | Standalone skill and its supporting files |
| `agents/<name>.md` | Project subagent definition |
| `extensions/skills/<target>.md` | Additions to one bundled skill |
| `extensions/agents/<target>.md` | Additions to one bundled agent |
| `fragments/<file>` | Shared local body text |

Use the target filename as the single binding. A skill extension may carry a YAML
`additional-triggers` list of complete sentences. Append them as distinct sentences to the
description, preserving the original trigger and checking the final description against
each destination's limits. An extension without extra triggers needs no front matter.
Append its body after a paragraph boundary. An agent extension adds brief text under the
same rule. Neither extension replaces identity, permissions, model choices or existing rules.
Reject unsupported metadata with a source finding. Render from clean inputs on every run.

A line beginning with `%%` is a maintainer comment. A fragment line such as
`{{fragment:release-checks.md}}` expands from the author's own fragments. Keep shipped
and local lookup separate. Preserve authored comments for source review. No installed text
depends on editing its rendered copy. Plain source files need no special directives.

## Harvest

The new crate owns the source grammar, composition and origin tracking. The root owns the
consumer boundary. The installed workflow owns how project authors amend their instructions.
Cover `thread@supported-harnesses@project-owned-skills`, `thread@supported-harnesses@skill-composition`,
`thread@supported-harnesses@agent-composition` and `thread@supported-harnesses@source-provenance`.
