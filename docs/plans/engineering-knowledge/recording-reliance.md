# Which declaration depends on which premise?

Keep the ownership and reading examples. The sketches follow the planned
recursive layout. Under Q966–974 a subject moves to level
two and its immediate declarations to level three. Read the
[migration summary](recording.md) before applying them.

## Following direct reliance

### Reading from a principle or assumption in both directions

Give the reader the declaration's title, citation and complete authored
body. Name the component, area and enclosing subject with its title and
citation. Follow that route for the deeper justification. Also list the
titles and citations of entries declaring direct reliance. When the source
is an embedded principle or assumption, show that exact declaration
and a route to its enclosing subject. Attributing the dependency to the
entire subject would change its meaning. Include any explanation given
with the reliance so a reader can see which premise mattered.
These give concrete applications to investigate. Make clear once in
the collection that reliance is optional and ordinary citations serve
many purposes. A missing declaration says nothing about applicability.

In a text inventory at the commit “Give project and methodological
knowledge a common component”, read level-three design subjects from
the declared components. Count backticked targets in the final reliance
lists. The 625 subjects yielded 440 design targets and 12 principle
targets across five principles, with no assumption targets. Printing
each of the latter twelve applications as a bullet with source title,
em dash and backticked citation took 1,814 UTF-8 bytes. The sample
predates the migration of the record. It cannot predict later volume.
For instance, the assumption about linear history has several incoming
citations but no declared reliance in that inventory.

### Give each direct reliance one source

Keep the meaning in `design@knowledge@direct-reliance`. Replace the
mandatory final position of the optional list. It can leave the same
line looking like part of both the last embedded declaration and its
surrounding subject. Use one bullet per relationship, with a marker
followed by an ordinary typed reference. Allow an explanation when
the reason for the relationship would be hard to recognise.

```markdown
## Handling upgrades `subject:upgrade-policy`

- `relies-on` `principle@<migration-support>`

### Offer mechanical help where it preserves meaning `principle:<migration-support>`

Compare the cost of manual repair with the risk of losing a distinction.

#### When a hand repair is feasible

- `relies-on` `assumption@<adopter-repairs>`
  A contributor must be able to recover the intended destination.

### Testing the result

- `relies-on` `design@<reader>@<map-order>`
```

Start the bullet at the left margin with a dash. Keep the marker and
one checked target alone on the first line. An optional explanation
continues on immediately following lines indented by two spaces, ending
at a blank or unindented line. This gives a reader following the
relationship backwards the relevant explanation without taking in
the rest of the argument. Use Markdown list items to distinguish
declarations from examples in code blocks. Diagnose recognisable
misuse of the marker without guessing the intentions behind ordinary
bullets. Leave the wider question of Markdown structure to
`issue@model@markdown-structure-in-the-model`.

The first and last declarations belong to the subject. The middle one
belongs to the principle, even inside a deeper subsection. At each
site take the nearest enclosing entry with its own identity. Ordinary
headings divide the argument without becoming sources. Allow a subject
and a declaration inside it to refer to each other. Containment alone
establishes no reliance. An entry referring to itself is a separate case.

Represent containment, citations and semantic relationships distinctly
in Rust. A reliance contributes a citation to its target. Further
citations in its explanation remain ordinary citations. Accept design
subjects, grounding subjects, principles and assumptions on either
end. See [investigation](investigation.md) for the shared subject
layout and delivery of grounding qualifications. Diagnose malformed
declarations, unresolved targets, direct self-reliance and duplicate
declarations of the same relationship from the same source to the same
target. Bring multiple reasons together. Two declarations in one
subject can independently rely on the same premise. Leave other
relationship kinds for later.

### Use cycles to test the division into subjects

A text inventory of the same revision as the delivery trial found 452
reliance items in 292 subjects. All 17 subjects on cycles participated
in reciprocal pairs. Use these as leads when revisiting a subject.
Allow cycles without a checker finding. The judgement is explained in
`design@knowledge@direct-reliance`.

For example, read `design@knowledge-architect@checker-asks-git-through-the-crate`
and `design@knowledge-architect@git-crate` together. The old division
asks us to justify both the existence of a crate and the direction to
use it. The owner proposed starting with the problem shared by several
tools. Try this outline when we revisit the subject.

```markdown
## How can several Rust tools drive Git safely and consistently? `subject:shared-git-access`

### What can go wrong across tools

A checker can judge a different repository from the one a contributor
intended if Git inherits repository settings from the caller. Dropping
every setting can also give the wrong answer. A commit hook needs the
index selected for that commit. Every new operation faces these choices.

### Sharing the implementation

Give callers operations on repositories and keep process setup and
its tests together. A separate library lets history and worktree tools
use those operations without bringing in the checker's dependencies.

### Adding a Git operation to a tool `principle:shared-git-access`

When a tool needs to query or change a repository, look for the
operation in the shared Git library. Extend it there if necessary.
A private invocation can silently bypass the rules that keep callers
in agreement about which repository and index they are operating on.
```

This is an illustration. Preserve the open question of scope for test
fixtures and maintenance tools in
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`.
A second reciprocal pair connects the crate choice to
`design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`.
Check whether that local constraint follows from the same argument.
The details of how an invocation selects the right index still answer
a separate question. The similar split between
`design@knowledge-architect@cargo-reader-crate` and
`design@knowledge-architect@tools-read-cargo-through-the-crate` gives
another case to try. Keep the specific reason for sharing each service.

### What the knowledge concerns and how a contributor uses it

See `design@knowledge@experience-into-guidance` for the progression
from project experience to a potential shared method. The owner also
suggested direct use of a local principle as a fragment in a handbook
extension. Revisit `issue@knowledge@handbook-principle-fragments`
after we can read declarations independently.

The shared component now has two areas under `register@knowledge@design`.
See `design@knowledge-architect@knowledge-component` for the current
relationship to the four implementations. Model, Methodology, Check and Query now sit under Knowledge. Keep the
parent free of Rust code. Whether to merge any crates is independent.

At v0.12.0 the agent-skills design on components already distinguished
a code-free intermediate component from a crate and warned that readers
starting in a child might overlook the parent. Recover that route while
retaining selection by the engineering question. The parent's map can
help a reader decide what to open. Reading every sibling's design would
defeat the purpose of grouping shared knowledge.
