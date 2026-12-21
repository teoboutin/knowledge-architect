# Model design: Plan documents

## One plan per undertaking `subject:plan-register`

Plans hold work still to do and the reasoning behind it. The same discussion
can grow from a short proposal into a refactor spanning several components.
Give the undertaking one identity throughout. Reclassifying the document
when the work grows used to change its location, references and obligations
without changing what the reader needed to learn.

The checker establishes the structure needed for discovery and citation.
It cannot establish whether the author has considered the right questions.
In particular, the presence of every prescribed section gave no assurance
that another contributor could carry out the plan. Let the authors choose
the outline. Review whether a new reader can proceed and whether the plan
faithfully reflects the discussion.

## The plans directory is docs/plans/ of the root, fixed by the tool `subject:plans-dir-fixed`

The shared planning method can give a new contributor the exact path
to use before they have learnt how to query the project. Allowing a
different location would require either a lookup or substituting that
location wherever the handbook names it. A project with existing plans
elsewhere pays the cost of moving them at adoption.

A common convention lets the same instructions work across projects.
Project-specific content still comes from the adopter's tree. See
`design@model@nothing-of-a-project-is-compiled-in`.

## A project has one plans directory, in its root component `subject:plans-at-root`

Most work spans components, so a plan sits at the root whatever its subject: the milestone that
built the plans layout touched three, and the milestone that released version 0.1 touched every
component. Two premises are the owner's report: that so many planned tasks should never be open at
once that splitting the directory would make sense, and that plans tend to break each other when one
is designed before the other is implemented, which one directory keeps in one view. The reference
grammar names the anchor, so a later split adds anchors and rewrites no citation.

## Plans share a single listing `subject:plans-split-dirs`

The plans directory holds an optional introduction and one directory
per plan. The inventory lists the identifier and title of each plan. A reader
looking for continuing work should see the whole set regardless of how its
authors expect to divide implementation.

## The README introduces the work `subject:plan-document-directory`

Keep a titled README at the root of each plan. Add Markdown documents at
any depth when the subject warrants them. Keep progress where someone
joining the work can find it. The older layout made a reader reconstruct
what remained by comparing a milestone, its live slices and past harvests.

## Which files establish a plan's identity? `subject:plan-model-first-class`

A directory can contain evidence before anyone adds the plan's README.
Treating every such directory as a valid plan would hide a missing
introduction. Ignoring it entirely could expose an archived survey to
citation checks and make its quoted definitions appear live.

### Share the rule for discovering plans across readers

Use immediate directories with a README.md file as candidates. In
`path@model@src/entity.rs`, the same discovery supplies candidates to the
layout check and the names from which the model constructs plan anchors.
Keep invalid names for diagnostics. The layout check also looks for
directories the discovery could not admit. The register check follows
the resulting plan anchors to check the README titles.

Recognise supporting material by position even when the introduction
is missing. See `design@model@a-harvested-slice-is-frozen` for why its
contents cannot define items in the plan.

## A plan reference names the undertaking `subject:plan-document-kinds`

Use `plan@plans@<id>` for the whole plan. Reading the plan by this name
starts at its README. Older spellings could mean a standalone document,
a step or an entire milestone. Reconsider the intended target when
migrating them. The migration flag never enables a second plan layout.

## Named headings are optional `subject:plan-items-by-section`

A heading of any level can end in a backticked double-hash slug. This
defines `item@<plan>@<slug>`. Require uniqueness across all authored
documents of the plan so a section can move without breaking a citation.
The item's purpose follows from its content. A prescribed heading level
and section vocabulary used to force authors to fit that purpose into a
fixed list of categories that no reader used to drive the work.

## Plans can point to each other's items `subject:plan-item-scope`

Use an item reference in a plan when a reader needs a specific part of
another plan. In the joint foundations and operations refactor, even two
active plans are large enough that naming one as a whole would lose the
implementation order. This reverses an earlier judgment about the cost
of revisiting callers when a plan retires. Inspect incoming references
before retiring an item. Documents outside plans, including commit
messages, still cite the plan as a whole. Preserve lasting knowledge in
a maintained register before the plan leaves.

## The item register is built in `subject:item-registers-built-in`

Every plan has the same ability to name a heading, with no project
declaration. A declaration would let the same syntax change meaning
between plans or projects, complicating shared authoring guidance.

## A plan's directory supplies its anchor `subject:spec-directory-is-an-anchor`

Use the directory name as the anchor. It must identify one plan and
must not collide with another anchor or register name. Reject collisions
before interpreting any reference against an ambiguous model.

## Large plans use the same structure `subject:milestone-entries-are-directories`

When the execution sequence needs separate documents, keep them beside
the same plan README. The unit of work can change without invalidating
the plan's name or requiring another index.

## Nested documents share the enclosing anchor `subject:slice-directory-is-no-anchor`

A subdirectory groups related documents. It introduces no namespace.
A heading in a nested README has exactly the same identity as it would
have directly in the plan's README.

## Separate source material from authored guidance `subject:a-harvested-slice-is-frozen`

The material/ subtree at the root of a plan can hold surveys, transcripts,
measurements and earlier plans. Keep the files present for link checks.
Exclude their contents from the walk and the definition table in the
checkout, index and committed trees.

The former harvested directory still supplied definitions. It could
therefore conflict with new headings or make a current reference appear
valid solely because an obsolete document defined its target. A survey
may even quote another project's conventions. Preserving it should never
require rewriting what was observed.

## Link to evidence from a current account `subject:a-harvested-slice-is-cited-from-inside-its-milestone`

A relative link from an authored document can lead into material. Keep
the conclusion and qualifications needed for current work in an authored
document. Cite that account when another plan depends on it. This keeps
old plans recoverable without maintaining their former navigation model.
