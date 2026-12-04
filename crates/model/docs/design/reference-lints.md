# Model design: Reference spans

## Reference spans

### A backticked `@` span with no whitespace or angle bracket is a reference candidate when its head is a kind or an anchor, and every other `@` span is silent `##at-span-candidate-rule`

The scanner records every backticked span that holds an `@` and no whitespace, backtick or
angle bracket, as written; it has no manifest, so it cannot tell a kind from an email address.
The resolver reads the head — the text before the first `@` — and decides: a known kind is
segmented and resolved, or, in a file a glob of `[walk.citation-free]` matches, where the file's
level refuses it, at either level, segmented and refused unresolved, per
`design@check@citation-free-paths`; a declared anchor or a reserved anchor in that position is the old form
and is reported with the repair "prefix the kind", a rewrite in words in a file a glob of
`[walk.citation-free]` matches; anything else is not a reference and reports
nothing, so an email address or a git remote in backticks is silent unless the word before its
first `@` is a kind or an anchor. Every kind but `path`, `planned`, the harness kinds and a register the
root alone carries takes exactly three non-empty segments; `path` and `planned` take an anchor and
then everything after the second `@`; a harness kind takes the arities of
`design@model@harness-kinds-cited-without-anchor`; and a register the root alone carries, with its
home under `register`, takes two, per `design@model@root-register-reference-has-no-anchor`.

**The silence is bounded and named.** A typo inside the kind, `desing@<anchor>@<id>`, is silent under this
rule, because widening it to "any span with two `@`" would report every email address with a
plus tag. `register@model@tripwire` guards the gap: a review finding a reference the scanner
reported nothing for widens the rule to the shape found.

**A fullwidth at sign is not an `@`.** A span written with `＠` is no candidate, and nothing
reports it. Reading lookalike characters as the grammar's would put every script's
punctuation inside the tokenizer, and a census of walked markdown finds no such span outside this
paragraph; re-take it with `git grep -n --untracked '＠' -- '*.md'`, and a span meant as a
reference reopens the silence.

**A span with no `@` is read by two lints and as a definition, and by nothing else**: a
path-shaped span, per `design@model@path-shaped-span`, and a defined id written
alone, per `design@check@backticked-bare-id`; and a slug, `##<id>`, which defines an entry at its
register's heading and is reported as a misplaced definition anywhere else, per
`design@model@a-slug-elsewhere-defines-nothing`. A slug with one hash sign, `#<id>` or
`<word>#<id>`, is read by none of them, per `design@check@hash-slug-span-read-by-no-lint`.

### A backticked span with no `@` is path-shaped when it holds two segments or more of path characters and no space, no angle bracket and no colon outside a line suffix, and keeps a line suffix, or a fragment opening with a letter, only after a file with an extension `##path-shaped-span`

A backticked span with no `@` is path-shaped when it holds two segments or more of path
characters. One segment is a name rather than a path, though the exact name of a skill or an agent
is reported, per `design@check@backticked-bare-id`, and a span holding a space, an angle bracket,
or a colon anywhere but in a line suffix is not path-shaped, which is what lets documentation of the
syntax show a placeholder with no carve-out.

**A line suffix or a fragment keeps a span path-shaped, after a file with an extension.** A
path followed by `:12`, the location an editor prints, and a path followed by a `#` and a
heading fragment opening with a letter each point into a file, so each is path-shaped. Without an
extension, or with a number after the `#`, the suffix is an image tag or an issue number, and
the span is not path-shaped.

**Four shapes are not path-shaped, on purpose**, so each is silent:

- a path in plain prose, with no backticks. The backticks are what mark a pointer, and plain
  text stays free prose.
- a span holding a space, such as a path with a space in a name. It is prose as much as a
  path.
- a span opening with `~/` or `$VAR/`. It names a path outside every tree this tool checks.
- a span written with a backslash separator. No project this tool checks writes one, and the
  census finds none.

Each widening would be measured the way the two-segment clause was: a census of what the widened
shape would report in a tree that is conformant. The census that kept these four outside is in the
message of the commit "Polish before the split: four open issues handled, and the core's documents
point only inside it", which states its method and its counts and holds no command. The command
that takes it again is in the message of the commit "[model] The census of the four shapes kept
outside a path-shaped span is taken again by a command": over the walked files that hold an
observation, in a Rust file its comment lines alone, fences and frontmatter excluded, it lists the candidates of each shape, and a reader
tells each a pointer from another notation, as the first census did.

### A backticked span that opens on one line and closes on the next is a finding where its halves join into a pointer `##a-span-is-one-line`

A backticked span that opens on one line and closes on the next is a finding when its two halves,
joined, would be a reference candidate or a path, and the half before the break holds an `@` or a
`/`: read line by line, neither half is a closed span, so the pointer would be resolved by nothing,
and a renderer shows the line break as a space inside it. A wrapped span that is no pointer, such as
a command or a clause in backticks, is prose and reports nothing. The backtick runs are read as
CommonMark reads them: a span closes on a run of the length that opened it, a backslash escapes a
backtick outside a span, and a blank line ends an open span. **This reading only adds findings.**
Every other pattern reads each line as written, so a line whose backticks are misread can gain a
wrong finding and cannot lose a reference or a path it held.

### A reference is live wherever it is prose, fenced blocks included, for every kind `##a-reference-is-live-in-every-prose`

In every file the walk reads: a sketch names what it names on purpose, and an illustration writes a placeholder in angle
brackets, which the tokenizer does not record. A file the manifest declares citation-free reads its
spans at its level, per `design@check@citation-free-paths`: at the level `all` no span is resolved,
since every span that parses as a reference is a finding there; at the level `entries` a span is
refused where it names an entry or an anchor of the project, and takes the level's finding alone,
and a span the level admits is resolved as anywhere else. The frozen files of a harvested slice leave the walk,
and are parsed for their definitions alone, per `design@model@a-harvested-slice-is-frozen`. Reading a fenced slug reference as an illustration is
`rejected@model@fenced-reference-as-illustration`. A string literal bound to a name in Rust yields no
reference, per `design@model@grammars-not-prefixes`. Checking the literal parts of a placeholder
span is `rejected@model@placeholder-literal-part-check`.

### A harness kind is cited with no anchor `##harness-kinds-cited-without-anchor`

A harness kind takes no anchor: today a skill, an agent, the primer and the root CLAUDE.md. A skill or an agent is cited by its name, two segments, and one of
its sections by its name and the section's slug, three: `skill@<name>`, `skill@<name>@<slug>`,
`agent@<name>`, `agent@<name>@<slug>`. The primer and the root CLAUDE.md are one document each, so
a section of either is cited by its slug alone: `primer@<slug>`, `instructions@<slug>`. Any other
arity, and an empty segment, is malformed, with the kind's forms as its repair. The third segment
narrows within the kind, as a path's last segment does, so the kind keeps the information that a
section belongs to a skill or to an agent.

- **No anchor, because the harness fixes one namespace per kind**: a skill or an agent is a
  directory or a file of the harness's layout, unique by name, and a project has one primer and
  one root CLAUDE.md. An anchor would carry no information, the argument
  `design@model@plans-is-a-reserved-anchor` makes for `plans`. A reference to a harness kind loses nothing of what
  `design@check@deepest-anchor-wins` buys, a relocation that edits one line of the manifest
  and no document: nothing a harness kind names moves with a manifest edit.
- **The rejected design "A register reference with no anchor"**,
  `rejected@model@register-reference-without-anchor`, lost on two reasons. Its first, that the tool cannot
  know which register is single-instance in a project, does not hold here: the tool fixes the four
  kinds and their layout, and no project declares one. Its second, one grammar with no special case
  in the resolver, is the cost of this form.
- **The kind is read first**, so a word that is both a kind and an anchor would read as the kind;
  no anchor may wear a kind's name, per `design@model@kind-names-refused-as-anchors`.
- **`instructions` names the document's role**, not one harness's file name, so a move of the root
  instructions to another file name changes no reference, per
  `issue@check@configuration-for-several-agent-providers`.

The nearest rival, an anchor the tool constructs for the agent configuration with three segments
everywhere, lost: every name for it stutters or names a provider, and it carries nothing. It is
`rejected@model@agent-configuration-anchor`. Serves `goal@every-target-project-can-adopt-it`:
one grammar, the same in every project, with a global namespace naming no anchor.

The design this decision did not keep: `rejected@model@section-kind`.

### A register that the project's root alone carries is cited with no anchor `##root-register-reference-has-no-anchor`

A register the project's root alone carries, by a rule compiled into the tool that no declaration
changes, is cited `<kind>@<id>` for an entry and `register@<register>` for its home: today the
registers `goal`, as `goal@<id>` and `register@goal`, per
`design@model@goal-register-carried-by-the-root-alone`, and `principle`, as `principle@<id>` and
`register@principle`. The reference is read at the root's
anchor. The candidate rule reads the arity from the kind and the register, never from the segment
count alone, so a declared register, a component-scoped one and every other kind keep
`<kind>@<anchor>@<id>`. What becomes of the same reference written with an anchor is
`design@model@anchored-root-register-reference-is-malformed`.

- **No anchor, because the tool fixes the register's one carrier**:
  `rejected@model@register-reference-without-anchor` lost on two reasons. Its first, that the tool
  cannot know which register has one instance in a project, fails here, since the tool gives the
  register to the root and no declaration moves it. Its second, one grammar with no special case in
  the resolver, is the cost this form accepts, as `design@model@harness-kinds-cited-without-anchor`
  accepts it for the harness kinds. A declared register keeps its anchor because a manifest edit
  changes its carriers, not because the tool cannot read them.
- **The choice is the owner's at a fork**: the owner chose this form over `*` read as every anchor
  that carries the register, `rejected@model@star-names-every-carrier-of-a-register`, a new
  reserved anchor word for the root, `rejected@model@reserved-word-for-the-root`, and the root's
  goals home named in words with no reference, which no goal ranks. The plan registers keep their
  anchor, `rejected@model@plan-register-references-have-no-anchor`.

It serves `goal@documentation-has-a-structure-and-a-model`: a reference is written the same in
every project, with one reading, and a goal named by its id alone is written so in every project
that installs the workflow.

**Relies on:**

- `design@model@goal-register-carried-by-the-root-alone`

### Each anchored form of a reference to a register the root alone carries is malformed, never a second spelling `##anchored-root-register-reference-is-malformed`

A reference to a register the root alone carries, per
`design@model@root-register-reference-has-no-anchor`, written with an anchor,
`<kind>@<anchor>@<id>`, `register@<anchor>@<register>` or `register@*@<register>`, is malformed,
its one repair the form with no anchor.

- **One shape per meaning**: two spellings of one entry would put two shapes on one meaning, the
  reason `rejected@model@at-prefix-root-relative-path` gives. The anchored goal form kept resolving
  beside the form with no anchor is `rejected@model@anchored-goal-form-as-a-second-spelling`.
- **Installed text could not write the anchored form**: the root's name differs in each project.

It serves `goal@documentation-has-a-structure-and-a-model`: each entry has one reference, with one
reading.

**Relies on:**

- `design@model@root-register-reference-has-no-anchor`

### Every level-two heading of a section home of the harness is a section, and owes a slug `##section-homes-carry-slugs`

A section home is a skill's `SKILL.md`, an agent's file, the primer and the root CLAUDE.md, under
the `claude` harness. The rule of `design@model@an-entry-is-a-heading-at-the-register-level` holds
there at level two: every level-two heading outside a fence owes a slug, which defines a section
of that home's skill, agent or document, and a slug anywhere else in it defines nothing, per
`design@model@a-slug-elsewhere-defines-nothing`. An id is
unique within its document. A heading-shaped line inside the frontmatter block, as the harness
reads that block, is no heading.

- **A section slug names a section apart from its position**, where a paragraph number goes stale
  at every insertion, so the published skills cite each other's sections by slug. A slug of the
  installed text is an interface: a rename dangles a consuming project's citations of it, which
  `design@knowledge-architect@changelog-entries` owes a Migration entry for. That dangling is the
  staleness of a paragraph number made visible, and so is wanted: a renamed slug leaves a citation
  that the consuming project's check reports.
- **An installed copy defines its sections and raises no finding of the section rule.** It is
  never the project's to repair, and under `commits` a commit holding an earlier version's set is
  judged by a later checker. Its references are read only where the project declares it at the
  level `entries` of `[walk.citation-free]`, per `design@check@installed-copies-read-at-the-level-entries`, which the
  project does to be told what its installed text cites. The shipped set is held to the rule where it is written, by a test of the checker over the
  shipped text, which also requires every reference of a harness kind in it to resolve within the
  set.
- **A project skill's or agent's slug at a level-two heading defines a section** of that skill or
  agent, whatever anchor holds its file.

The finding on an unslugged heading names the repair, and the setup skill states the requirement,
so an adopting project meets it in the documentation. Serves `goal@records-reach-their-reader`:
`show` on a section lists every text that cites it.
