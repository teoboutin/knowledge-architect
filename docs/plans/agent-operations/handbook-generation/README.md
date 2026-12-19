# Generate, check and adopt the handbook `##handbook-generation`

Read the `plan@plans@agent-operations` first. This slice builds on worker dispatch from the
execution slices and on the journal that preserves each delivered assignment. The
project foundations milestone supplies the lighter methods, references and role texts. This
slice supplies the machinery that assembles, checks, publishes and installs them, whatever
their wording. It takes part in the iteration across phases 4 to 6, where the entry experience
and the material actually delivered are what get examined.

## Builds

1. In the methodology crate, assemble one edition from values. The inputs are the bundled
   sources, the configured command and the project sources read from a chosen tree. The result
   is either a complete edition of destinations and text or a list of located problems.
   Assembly reads no files. Bundled and project Markdown share one assembly, generalized from
   the fragment, `%%` comment and fence handling in `path@methodology@src/project.rs`.
   Comments stay in the sources and never reach the handbook or an assignment. An empty
   expansion stays an error for methods and references. An empty or comment-only project
   introduction is accepted.
2. Generate .knowledge-architect/handbook with an index, every shared and project method and
   reference, and the reusable instructions of each worker role. Project additions in it must
   be identifiable. Qualify project methods and references with `project/` and list both
   origins in one catalog for each kind. Give addressable roles stable identities so a project
   can extend a named role or define its own reviewer. Generated documents may use relative
   Markdown navigation. Leave out timestamps and repeated global revision identifiers so that
   diffs stay local to the documents that changed.
3. Generate and track the whole root AGENTS.md in four parts. First comes the shared rationale
   and responsibilities. Then the project introduction. Then every shared and project method
   and reference with a short description linked to its assembled document. Last come practical
   tool discovery and local configuration. A new capability must be visible to a reader who
   never asks for a listing.
4. Read project sources from .knowledge-architect/handbook-src. It holds introduction.md,
   methodology.toml, Markdown additions, specialized methods, references and fragments. The
   TOML declares each source and where it participates. A source can extend a method or a role,
   define a reviewer, or publish a reference or a specialized method. Upgrades move the current
   .knowledge-architect/methodology.toml into this directory. Machine notes, local state and
   historical evidence go in neither directory. Report duplicate identifiers, unknown and
   recursive fragments, unreadable or ambiguous declarations and missing extension targets
   during generation and checking. A method that lacks a declared addition is never published
   as complete.
5. In the model crate, classify paths by their role in the selected layout. Use the same
   classification for working files, Git blobs and small in-memory projects. Expose authored
   documents, other input files, generated destinations and read failures. Classify the
   handbook directory by location before assembly. This keeps retired outputs and failed
   assemblies out of the project's record. Authored project Markdown stays in the record, and
   its citations are checked where they are authored. A broken citation in a fragment that
   three methods include gives one finding at the fragment and three places to check
   navigation. Model takes no dependency on methodology.
6. In `path@check@src/commands/history/tree.rs`, replace the path and text pairs of
   `generated_list` with a difference over the complete set. The difference covers missing,
   changed, retired and conflicting paths, and index, staged index and `check --fix` share it.
   After adoption the generator owns the whole handbook directory. It retires files there by
   location alone, including a regular file without a generated notice. Reject competing
   claims to a destination, such as an extension output inside the handbook. Validate the
   whole edition and every destination before any write. Keep refusal before writes distinct
   from an I/O failure partway through publication. A failed assembly leaves the previous
   edition readable, including the introduction and the repair instructions. This comparison
   replaces the managed-entry test and the separate additions parse in
   `path@check@src/check/agents.rs`.
7. Add an explicit handbook layout declaration to the project manifest. It identifies the
   format and grants the generator the root AGENTS.md alongside the handbook directory. Missing
   sources or outputs are diagnosed from the declaration, even when both the introduction
   source and the generated file have disappeared. Keep the first-line test in the history
   reader for the earlier prefix layout alone. An earlier commit is read through its recorded
   edition. It is never checked for currency against the current bundle or regenerated with
   today's catalog.
8. In `path@create@src/setup.rs`, replace the prefix planning of
   `path@methodology@src/introduction.rs` with an adoption and upgrade preview. The preview
   shows where existing AGENTS.md prose will go and any conflicts in the handbook directory,
   and it assembles over the proposed sources before applying anything. Propose introduction.md
   with a short authoring comment and require it from then on. Migrating an existing root
   introduction stays an explicit setup operation. Ownership is explained in setup, the
   authoring reference and repair diagnostics. The generated introduction and worker texts
   carry no file management notices by default.
9. Pass the committed text of the selected role to the orchestration driver. The worker's
   initial prompt gets that text with the dynamic assignment and protocol, and the journal
   preserves what was delivered. A review of an earlier commit receives that commit's role
   text plus the invoking executable's assignment and protocol. Keep protocol instructions out
   of reusable prose. If a role is missing or unreadable, explain the gap before dispatch and
   offer an explicit alternative. Never substitute another edition silently.
10. Use the library entry point introduced with the operation drivers. The embedding program supplies
    the configuration, extensions and command prefix. The entry point also handles the
    exceptional cases: initialization, manifest-free history, MCP startup, version and checkout
    checks and internal execution modes. Keep the standalone klarch executable and Rust
    extensions. Expose mutation and restoration through the standard executable without the
    documentation manifest. Gates stay a configurable library that can be composed with or
    without the documentation checker. Update the generated maintenance binary and its compiled
    example together. Retire static CLI and MCP lookup, listing, preview and export of
    methodology, since reading the handbook replaces them.

### Ownership and earlier editions

Move substantial instructions, including worker prose in orchestration
and methodology Rust strings, into authored Markdown. Keep dynamic protocol
data separate. Verify that model, methodology, check and create can still
serve handbook generation and validation without execution, journal or
live providers. Switch ownership with the manifest declaration, editable
sources and complete generated edition in the same commit.

On assembly failure, report the affected sources and publish none of the
new edition. Contributors can still read the previous edition, including
unaffected advice. Never present old content as an updated partial edition.
For review read the selected commit's actual role bytes, even if a newer
assembler would produce different text. Report known drift. If the commit
predates adoption or lacks the role, let the caller explicitly supply a
brief or select a known edition. Preserve this choice in the assignment.
Use a mismatched bundle and a stale committed role in the acceptance test.

## Claims

- Assembly tests in methodology run fragments and comments through both bundled and project
  sources. Comments must be absent from the output, and fenced examples must be unchanged.
  Empty introductions pass and empty methods fail. Each malformed declaration gives a located
  problem.
- A comment-only change to a source leaves every generated document unchanged.
- Rename a project method in the Git index alone and leave unstaged edits in the old generated
  file. Staged generation must update the catalog, add the new destination and retire the
  staged copy of the old file, and leave the disk edits alone. Add a project method in the
  index alone while the working tree differs.
- A file without a notice inside the handbook is retired. A competing claim is refused before
  any write. A failed assembly leaves the previous edition intact on disk.
- A project addition reused at different depths keeps valid navigation in each assembled
  document. A broken destination in a staged tree is reported.
- For the same inputs, the role portion of a captured prompt equals the generated role
  document. Material specific to the assignment never appears in the handbook.
- Change a shared reviewer between commits A and B. Review A with B's executable, then ask
  that reviewer to reassess B. Check the original brief, the changed brief and the new
  assignment independently.
- Deleting both the introduction source and AGENTS.md gives a diagnostic. A project whose own
  AGENTS.md predates adoption still reads as an earlier layout. Old prefix layouts are still
  recognized in history.
- In this repository, an unstaged edit to a bundled method and an unstaged edit to a project
  addition are exercised separately. The running bundle is the tool input, and publication is
  verified from a clean checkout of the resulting commit.
- A standalone invocation without a prefix and an embedded one with a project prefix both
  dispatch. Mutation and restoration run without a documentation manifest.
- In a fresh checkout with no usable build, the committed root introduction and handbook lead
  to the methods and to the instructions for repairing the build.

## Fixtures

Use in-memory projects through `Model::from_documents` for classification and assembly. Use
small Git repositories with separate index and working tree contents for the staged cases.
Include a fragment that holds a project citation, a fenced example containing `%%` and
`{{fragment:...}}` text, a project reviewer, an extended shared role and a pre-existing
AGENTS.md with prose in both LF and CRLF endings. Avoid depending on an authenticated harness.

## Audit subjects

Read `design@check@one-list-of-generated-files` and `design@methodology@project-additions`.
Read the actual root introduction and handbook as a fresh contributor would, and separately
check what each supported harness actually loads. Inspect the adoption preview of a project
that already has its own AGENTS.md. Check that ownership explanations reach the reader who
needs them without appearing in ordinary working documents.

## Fails alone on

A list of desired writes cannot express retirement, so a renamed method would leave its stale
document published. Readers that each know their own source paths would let a staged source go
unseen. Inferring adoption from the presence of files loses the difference between a project
that never adopted and one whose sources and outputs were deleted. A single renamed method
exposes the first two, and a deleted pair of files exposes the third.

## Premises that expire

The source location of methodology.toml, its version 1 format and the prefix block in
introduction.txt last until the upgrade moves adopters. After that they remain only for
reading history. The owner expects few methods. If references come to dominate the root
introduction, advertise broad reference categories there and keep the complete list in the
handbook. Preserve Rust embedding through this upgrade.
