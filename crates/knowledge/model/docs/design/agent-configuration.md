# Model design: The agent configuration as entities

## The agent configuration as entities `group:the-agent-configuration-as-entities`

### Shared instructions leave the historical kinds reserved `##harness-kinds`

Under the shared root entry the worker selection controls dispatch only.
It grants no ownership of project skills, agents or workflows. Treat a
citation headed by any of the four retired kinds as a migration finding.
Do not guess a new target even when an existing decision has the same
slug. An activity routes work. Only a project record can supply a local
justification. Keep the four kind names reserved so that a new register
cannot silently capture an old citation.

For historical trees using installed instructions, preserve the old
declaration and lookup rules below. The four harness kinds, `skill`, `agent`, `primer` and `instructions`, exist under the `claude`
harness alone, per `design@check@agents-table`. They are kinds, not registers: a register is what
an anchor carries, and no anchor carries them and no project declares them, since the harness fixes
where each lives. So they sit beside `path`, `planned` and `register`, the kinds already no
register. The
rival, built-in registers of a new shape carried by no anchor, would make every reader of a
register handle a register with no carrier: the manifest's refusals, the index, the extension view.

| kind | an entity | named by |
| --- | --- | --- |
| `skill` | a directory directly under `.claude/skills/<name>/` holding `SKILL.md` | the directory, per `design@model@harness-entity-names` |
| `agent` | a Markdown file at any depth under the agents directory whose frontmatter sets `name` | the file, its `.md` removed once, per `design@model@harness-entity-names` |
| `primer` | the installed primer; its sections alone are entities | none |
| `instructions` | the root CLAUDE.md; its sections alone are entities | none |

The layout is the harness's, read in its documentation of skills,
https://code.claude.com/docs/en/skills.md, and of subagents,
https://code.claude.com/docs/en/sub-agents.md: a skill in a `<subdirectory>/.claude/skills/`
directory is loaded only when a session reads a file there, and is no entity here; the agents
directory is scanned "recursively"; a file there with no `name` is treated "as documentation kept
beside your agents", so it is no agent, and no README or index is owed there.

In a historical tree without the shared introduction, `harness = []`
leaves those kinds inactive. An otherwise unrecognised span headed
by one stays silent. The files are ordinary documents and a section
slug in one can be a misplaced definition. With the installed suite
enabled, the model checks references against the historical definitions,
which serves `goal@discover-and-use-project-knowledge`. The current `show` command
has no installed sections to list.

**Relies on:**

- `design@check@agents-table`

### Only the root CLAUDE.md defines instruction sections in an installed historical tree `##root-instructions-alone-modelled`

Preserve the root section definitions for citations in installed
Claude snapshots. A walk exclusion or generated declaration hiding
that root file prevents a complete entity table and fails phase 2.
Scoped files in these trees are Component documents
without a section namespace. The owner reported unreliable delivery
of scoped instructions. The shared entry has no such requirement
or section namespace, per `design@check@shared-entry`.

### In historical Claude snapshots a project skill is named by its directory and an agent by its file, and a frontmatter `name`, where one is set, equals that name `##harness-entity-names`

"The directory name also invokes the skill", in the harness's documentation of skills, even where a
frontmatter `name` sets a second command. An agent's "identity comes only from the `name`
frontmatter field", in its documentation of subagents. A frontmatter `name` that differs from the
directory's or the file's name is a finding, so the name a reference cites and the name the harness
uses are one. The match is kept over the frontmatter `name` alone as an agent's id: a stricter check
keeps the workflow simpler, and the owner reported doubting that the installed workflow would work
properly without the match. Its cost: the harness documents a skill whose `name` differs from its
directory as a second command for it, which is a finding here, so a project that wants a short alias
renames the directory. Read only the unindented `name:` lines of the opening frontmatter
block. Other fields, including multiline descriptions, supply no names
and cause no finding under this rule.

### Reject unspellable skill and agent names and reserved skill names in installed Claude snapshots `##unusable-harness-name-is-a-finding`

A skill or an agent named outside the id grammar of `design@model@two-segment-ids` could not be
cited. The harness's documentation of skills says a skill folder is not named "`synced`, in any
capitalization", and that one named `anthropic-skills` or beginning `anthropic-skills:` does not
load. So a skill whose directory begins `anthropic-skills` is a finding, and one named `synced` is
one under the grammar, which refuses a name of one segment. The rival, recording the
documentation with no check, would pass a skill no session can use. This check enforces the historical name rules above.
It cannot establish that an agent loads or that a current client
accepts a given name.

**Relies on:**

- `design@model@two-segment-ids`

### The installed skills, agents and primer are defined from the installed copies of the tree being judged `##installed-entities-from-the-tree`

For an installed historical tree, `commits` hands the model the
commit's own installed blobs even when walk rows skip their directory.
Resolve each citation against that set. Looking up the tip's headings
would fail earlier commits on a branch that renames a section and
migrates its citations, per `design@check@every-commit-judged-by-the-tip-checker`.
Read these copies for definitions and only the declared portability
check of `design@check@installed-copies-read-at-the-level-entries`.
A tree using the shared introduction has no installed definitions.

**Relies on:**

- `design@check@every-commit-judged-by-the-tip-checker`
