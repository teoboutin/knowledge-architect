%% The frozen files under `harvested/`: `design@model@a-harvested-slice-is-frozen`; guarded by the review
%% alone: `design@check@a-frozen-file-is-guarded-by-the-review`. A README holds the document because
%% the checker resolves a relative link only there.
- **Every file under a milestone's `harvested/` is frozen, and out of the walk**: the checker reads
  it for the items it defines alone, so an item it defines still resolves from inside its
  milestone, and a live item that reuses one of its ids is reported. **No commit modifies a frozen
  file, or adds one other than by the move that harvests a slice**, which adds each of its files
  unchanged; a commit may delete one. No check reports such a commit: the review before a merge
  does, by its standing-state axis.
- The checker constructs the anchor `plans` at docs/plans/, one anchor per spec directory and one
  per milestone directory. A slice's directory is no anchor: its milestone is the anchor of every
  file under the milestone's directory. A file or a directory directly under docs/plans/ outside
  this layout is a finding, and so is a directory under milestones/ with no `README.md`.
  `{{command}} index` writes every `index.md`, and `{{command}} check --fix` writes them once the
  first three phases of the check find nothing, then runs every check. For a commit of part of the
  working tree, `{{command}} index --staged` writes them into git's index from what is staged, and
  `{{command}} check --staged` checks what the commit will record.
- **A `README.md` reaches the files beside it by relative navigation links**, such as
  `[deliberation](deliberation.md)` and `[the discussion's search](search/discussion-1.txt)`, and an
  item of `deliberation.md` by its item reference. The milestone document links each live slice's
  spec as a navigation row, `[<slice title>](<slice>/README.md)`. The checker resolves a relative
  link only in a `README.md` or an `index.md`, to a target under its own directory, so a slice's
  `README.md` reaches its milestone's `deliberation.md` through item references alone. No file of a
  plan document's directory is cited by a `path` reference.
- **A plan document is cited by its kind**, never by its path: `spec@plans@<id>`,
  `milestone@plans@<id>`, `spec@<milestone>@<slice>`. A `path` citation of one is refused. A whole
  plan document may be cited from anywhere but a goals home, and its citations dangle when it leaves
  (`skill@knowledge-architect-plan-execution@plan-document-leaves`). **A harvested slice is cited from
  inside its milestone's directory only**: a citation of it, or of an item it defines, from
  anywhere else is refused, and its repair names the milestone.
