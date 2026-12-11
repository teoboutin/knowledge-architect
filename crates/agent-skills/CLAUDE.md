# Agent skills

This crate carries text, not behaviour; `check` reads it to install and to check.
`path@agent-skills@content/` holds the shipped files in the install layout, and
`path@agent-skills@build.rs` generates the list that `path@agent-skills@src/lib.rs` exposes, each
entry the install path and the text, per `design@agent-skills@content-mirrors-the-install-layout`.
A file under content/ that the layout does not map fails the build.

**A saved workflow under `path@agent-skills@content/workflows/` is JavaScript, which the checker
does not read**: a reference in it is checked by nobody, so it cites none. Its `meta` declares the
installed file's stem as its `name`, which the build asserts. The harness runs the file's body as
an async function, so a top-level `return` is legal there and `node --check` refuses it on the
bare file: `path@agent-skills@src/workflow_parse.rs` parses each installed workflow so wrapped,
with `node`, in the crate's tests, and runs the record search's builder of the searchers' prompts,
`briefs`, on fixed `args`, taking it from its `function briefs(` line to the next lone `}`; all
skip without `node` unless `cargo x gates --ci`, which CI runs, requires it,
per `design@gates@ci-flag-for-ci-only-requirements`. The build's passes run over it as over any shipped file: a `%%` line is
removed, even inside a template literal, so a line of a prompt never opens with `%%`.

This repository installs its own skills, and its check compares each installed file with the shipped
text. After editing content/, snippets/ or fragments/, run `cargo klarch install-agent-skills` and
commit the installed copies under .claude with the change, or the check fails.

**content/ is in the walk, and every reference in it is checked against this repository.** So a
reference to an entry of this repository passes here and would dangle in every installing project:
the text cites no entry, per `design@agent-skills@shipped-text-cites-no-entry`, and the check
judges that on the installed copies of the primer, the skills and the agents, which
knowledge-architect.toml declares at the level `entries` of `[walk.citation-free]`: a finding names
the installed copy, and its repair is here. It names no
Component and no convention of this repository; it writes only the forms
`design@agent-skills@shipped-text-cites-no-entry` admits, read whole, and the project's command as the install placeholder. It may cite the shipped set's own skills, agents, primer and their sections,
`skill@<name>@<slug>`, which every project serving `claude` holds. A level-two heading under
content/ ends with its section slug as a placeholder, `{{slug:<id>}}`, which the build renders. A skill names
another installed skill by its installed name, which carries the installer's prefix.

**A line whose first two characters are `%%` is a comment for this repository**, per
`design@agent-skills@shipped-text-line-comments`: it may cite design heads and issues, and the build
removes it. Indented, or inside a fenced block, it fails the build. **A literal the checker would
misread** goes in `SUBSTITUTIONS` of `path@agent-skills@build.rs`, with the reason in its comment,
and the text writes its placeholder; a row no text uses fails the build.

**The blocks the setup skill shows for a Rust project are files under
`path@agent-skills@snippets/`**, which the skill names by placeholder lines,
`{{snippet:<file>}}`, and the build script inlines; `klarch init --rust` writes all of them but
`ci.yml` from the crate's `SNIPPETS`, per `design@agent-skills@rust-templates-one-home`. Edit the
file, not the skill. The example `path@xtask@examples/setup_snippet.rs` compiles the main, and
`path@testing@tests/scaffold.rs` builds a project written from the other three and parses the CI
workflow's gates command. rustfmt does not reach an included file, so
`rustfmt --edition 2021 --check` the main by hand after an edit. The checker reads the main as
Rust source: its comments are prose, a reference in them that resolves here passes the check and
ships, and the text it ships cites no entry, as content/ does, per
`design@agent-skills@shipped-text-cites-no-entry`. The level `entries` of `[walk.citation-free]`
reads the installed copies, which hold the snippet inlined.

**A block that the installed texts of two separate activities apply whole, whatever its length, is a
file under `path@agent-skills@fragments/`**, which each host names by a placeholder line,
`{{fragment:<file>}}`, per `design@agent-skills@shared-text-fragment`. Edit the fragment, never a
host's installed copy. A fragment cites no entry, as content/ does, and the build refuses one
holding a heading slug, another fragment, or a build placeholder but `{{command}}`. A review of a
change to content/, fragments/ or snippets/ names, in the brief of the agent-facing-text axis, the
feature worktree's installed copy of each text the change reaches, each host's for a fragment, which
the reviewer reads whole, since that copy is what a session loads and a sentence true in one host's
context can be false in another's, and the source, through `cargo x skill`, for its `%%` reasons and
as where a repair lands, per `design@agent-skills@reviewer-judges-the-installed-copy`;
`FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` lists each fragment's hosts, and its tests fail
while a fragment has no row, or ships in other texts than its row names.

**The primer is the part of every installing project's root `CLAUDE.md` that is the same in every
project**, per `design@agent-skills@primer-limit`.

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
`principle@installed-text-works-with-what-an-installing-project-holds`: the edited
instruction must be followed, and give the result it intends, with none of this repository's
record, its `%%` comments included, and where that project's own goals and records say nothing on
its subject.

For the design skill, a finding about an intermediate table rather than the outcome is
not worth text (`design@agent-skills@outcome-over-display`). A rewording needs no design entry
(`design@agent-skills@instruction-record-is-minimal`).

The decisions about the skills are `register@agent-skills@design`.
