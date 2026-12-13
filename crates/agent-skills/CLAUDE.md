# Agent skills

Before writing under `path@agent-skills@content/`, read
`design@agent-skills@content-mirrors-the-install-layout` whole.

Before writing a reference or a name under content/ or `path@agent-skills@snippets/`, saved
workflows included, read `design@agent-skills@shipped-text-cites-no-entry` whole. A skill names
another installed skill by its installed name, which carries the installer's prefix.

Before writing a `%%` line under content/ or `path@agent-skills@fragments/`, read
`design@agent-skills@shipped-text-line-comments` whole. In a saved workflow under
`path@agent-skills@content/workflows/`, the build removes a `%%` line even inside a template
literal, so a line of a prompt never opens with `%%`.

Before editing a saved workflow, read whole the module documentation of
`path@agent-skills@src/workflow_parse.rs` and the doc of its `function_source`, which say what
the script must keep for the crate's tests to parse it and run the record search's `briefs`.

Before writing a literal the checker would misread, read the documentation of `SUBSTITUTIONS` in
`path@agent-skills@build.rs` whole; a row carries its reason in a comment.

After editing content/, snippets/ or fragments/, run `cargo klarch install-agent-skills` and
commit the installed copies under .claude with the change, or the check fails.

Before editing a block the setup skill shows for a Rust project, read
`design@agent-skills@rust-templates-one-home` whole. Edit its file under snippets/, not the
skill. rustfmt does not reach an included file, so `rustfmt --edition 2021 --check` the main by
hand after an edit.

Before moving a block into or out of fragments/, read `design@agent-skills@shared-text-fragment`
whole. Edit the fragment, not its copy in a host's installed text. A fragment cites no entry, as content/ does. A
review of a change to content/, fragments/ or snippets/ names, in the brief of the
agent-facing-text axis, the feature worktree's installed copy of each text the change reaches,
each host's for a fragment, which the reviewer reads whole, and the source, through
`cargo x skill`, per `design@agent-skills@reviewer-judges-the-installed-copy`.

Before adding to `path@agent-skills@content/PRIMER.md`, read `design@agent-skills@primer-limit`
whole.

## Editing an installed skill or agent

The text under `path@agent-skills@content/` is the source the install copies, not an installed
file, and it is edited here by hand. It is written under
`skill@knowledge-architect-agent-configuration`, read whole, as a project's own skill or agent is.
Three parts of that skill concern a project's own names and the installed copies, and do not apply
to this source: the first sentence of its scope, the prefix rule of
`skill@knowledge-architect-agent-configuration@shaping-a-skill`, since a shipped skill or agent is
named with the installer's prefix, and
`skill@knowledge-architect-agent-configuration@installed-files-never-edited`.

**Argue each edit from the side of a target project other than knowledge-architect that installs
the text, following what knowledge-architect asks**, per
`principle@installed-text-works-with-what-an-installing-project-holds`, read whole.

Before writing text for a finding on the design skill, read
`design@agent-skills@outcome-over-display` whole.
