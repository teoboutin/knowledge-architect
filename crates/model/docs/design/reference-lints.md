# Model design: Reference spans

## Reference spans `group:reference-spans`

### A backticked span with an at sign is tested against the project vocabulary and reserved forms `##at-span-candidate-rule`

The scanner records every backticked span that holds an `@` and no whitespace, backtick or
angle bracket, as written; it has no manifest, so it cannot tell a kind from an email address.
The resolver first rejects an empty head before a slash-containing
tail. Otherwise an annotation like `@word` is silent. In a tree with the
shared entry a head reserved for a retired harness kind is malformed
whatever follows it, per `design@model@harness-kinds`. A known kind is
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
plus tag. The gap is watched for good, since a span the scanner leaves silent is
reported by no later run: a review, or a session reading a document, that finds a backticked span
meant as a reference for which `cargo klarch check` reported nothing — a typo inside the kind, an
unmigrated span whose head is neither a kind nor an anchor, or a shape the tokenizer does not
record — reopens this rule on the shape found, widened to it under a false-positive census over the
tree for the widened class, or, where the change does not reopen it, opens a `defect` naming the
span. `cargo klarch model` filtered on the file shows whether the span was recorded as a `span`
observation at all. The review of the migration that follows a grammar change looks for such spans.
A slug with one hash sign is no such case: its silence is decided by
`design@check@hash-slug-span-read-by-no-lint`, which names the event that reopens it.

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
characters. One segment is a name rather than a path. A defined id used alone
is still reported, per `design@check@backticked-bare-id`, and a span holding a space, an angle bracket,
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
and are parsed for their definitions alone, per `design@model@a-harvested-slice-is-frozen`. A string literal bound to a name in Rust yields no
reference, per `design@model@grammars-not-prefixes`.

### A historical harness kind is cited with no anchor `##harness-kinds-cited-without-anchor`

A historical harness kind takes no anchor, covering a skill, an agent, the primer and the root CLAUDE.md. A skill or an agent is cited by its name, two segments, and one of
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
- **A register reference with no anchor, `<kind>@<id>`, for a register a project declares or
  carries in every Component**, loses on two reasons. Its first, that the tool cannot
  know which register is single-instance in a project, does not hold here: the tool fixes the four
  kinds and their layout, and no project declares one. Its second, one grammar with no special case
  in the resolver, is the cost of this form.
- **The kind is read first**, so a word that is both a kind and an anchor would read as the kind;
  no anchor may wear a kind's name, per `design@model@kind-names-refused-as-anchors`.
- **`instructions` names the historical root document's role**.
  It never names a section of AGENTS.md. A migration must identify the
  project decision needed for a justification or give the activity
  that supplies the procedure.

The nearest rival, an anchor the tool constructs for the agent configuration with three segments
everywhere, lost: every name for it stutters or names a provider, and it carries nothing. Serves `goal@accessible-adoption`:
one grammar, the same in every project, with a global namespace naming no anchor.

The rival, a kind of its own for a section, as `section@<skill>@<slug>`, would keep one meaning per
kind, and loses because its reference would no longer say whether the section belongs to a skill or
to an agent, which the owner reported as important.

**Relies on:**

- `design@model@kind-names-refused-as-anchors`

### A register that the project's root alone carries is cited with no anchor `##root-register-reference-has-no-anchor`

A register the project's root alone carries, by a rule compiled into the tool that no declaration
changes, is cited `<kind>@<id>` for an entry and `register@<register>` for its home: today the
registers `goal`, as `goal@<id>` and `register@goal`, per
`design@model@goal-register-carried-by-the-root-alone`, `principle`, as `principle@<id>` and
`register@principle`, per `design@model@design-principles`, and `assumption`, as
`assumption@<id>` and `register@assumption`, per `design@model@assumption-register`. The reference is read at the root's
anchor. The candidate rule reads the arity from the kind and the register, never from the segment
count alone, so a declared register, a component-scoped one and every other kind keep
`<kind>@<anchor>@<id>`. What becomes of the same reference written with an anchor is
`design@model@anchored-root-register-reference-is-malformed`.

- **No anchor, because the tool fixes the register's one carrier**: a register reference with no
  anchor, for a register a project declares or carries in every Component, loses on two reasons.
  Its first, that the tool cannot know which register has one instance in a project, fails here, since the tool gives the
  register to the root and no declaration moves it. Its second, one grammar with no special case in
  the resolver, is the cost this form accepts, as `design@model@harness-kinds-cited-without-anchor`
  accepts it for the harness kinds. A declared register keeps its anchor because a manifest edit
  changes its carriers, not because the tool cannot read them.
- **The choice is the owner's at a fork**: this form over `*` read as every anchor that carries the
  register, a new reserved anchor word for the root, and the root's goals home named in words with
  no reference, which no goal ranks: the owner's ranking. `*` so read keeps the form the shipped
  text wrote resolving and adds no reserved word, but it would read as every Component under `path`
  and as every carrier under `register`, two readings of one word, and a goal would still be cited
  with an anchor each project spells with its own name. A reserved word would name the root in
  every project and give a root path a checked form too, but `is_anchor_word` of
  `path@model@src/entity.rs` covers every reserved word, so every backticked span of that word
  before an `@`, as a login `root@<host>`, would be a finding in every project, and a Component or a
  project named by the word would be refused; a reserved word for a root path alone stays open in
  `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`.
- **The plan registers keep their anchor**, over dropping it for `milestone` alone and over
  `spec@<id>` beside `spec@<milestone>@<slice>`, at a fork no goal ranks: the owner's ranking. `spec`
  has two carriers, `plans` and each milestone, so a spec cited by its id alone would read the
  anchor from the segment count within one kind, the special case the form with no anchor refuses.

It serves `design@model@what-the-model-represents`: a reference is written the same in
every project, with one reading, and a goal named by its id alone is written so in every project
that uses the workflow.

### Each anchored form of a reference to a register the root alone carries is malformed, never a second spelling `##anchored-root-register-reference-is-malformed`

A reference to a register the root alone carries, per
`design@model@root-register-reference-has-no-anchor`, written with an anchor,
`<kind>@<anchor>@<id>`, `register@<anchor>@<register>` or `register@*@<register>`, is malformed,
its one repair the form with no anchor.

- **One shape per meaning**: two spellings of one entry would put two shapes on one meaning, so the
  anchored form is not kept resolving beside the form with no anchor as a second spelling.
- **Installed text could not write the anchored form**: the root's name differs in each project.

It serves `design@model@what-the-model-represents`: each entry has one reference, with one
reading.

**Relies on:**

- `design@model@root-register-reference-has-no-anchor`

### Every level-two heading of a section home of the harness is a section, and owes a slug `##section-homes-carry-slugs`

Only a historical installed Claude tree has section homes. Read the
root CLAUDE.md, primer, skills and agents at level two per
`design@model@harness-kinds`. Each heading outside fences and frontmatter
owes a slug unique within its document. A slug elsewhere defines nothing,
per `design@model@a-slug-elsewhere-defines-nothing`. The slug keeps a
reference stable across reordering. A rename exposes a dangling pointer.

Installed copies supply definitions without findings on the sections
themselves. The judged consumer cannot repair the producer's headings.
Still check project-authored sections. For copies, preserve
`design@check@installed-copies-read-at-the-level-entries`.

The current entry, project additions and generated guidance supply
no section homes. Route to the activity or cite a project decision.
