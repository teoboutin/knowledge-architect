---
kind: opportunity
---
# A submodule is a project of its own, or nothing, and the tool has no model for either

A submodule is a checkout of another repository at a path of this one. Git records it as one entry that names a commit, and never lists
what is below. The walk therefore reads nothing there and reports the entry, since the documents in it would otherwise seem to have
been checked. An `exclude` row silences the finding.

Behind the finding is a question we have not decided. What is a submodule to the project that holds it? No project we know of has one that uses this
tool, and we plan none. Two answers are defensible.

- **With a `knowledge-architect.toml`, it is a project of its own.** Its documents follow its own manifest. The outer walk
  stops at the entry as it does today, and the finding names it as another project. That leaves open how one project cites the other, since an
  anchor is a name declared in one manifest. The inner project could be an anchor of a new kind, or its anchors could be
  mounted under a prefix. We would also have to say how its paths are checked from outside.
- **Without one, it is code from elsewhere and no documentation.** The tool ignores it as it ignores an excluded path, which is what an
  `exclude` row does today.

## When to revisit

A project needs a submodule that is itself checked by this tool. Whoever adds it has to decide how its documents are checked, so the
two answers are part of that work. Until then an early decision costs a design discussion and a change of the model that nobody needs, and
waiting costs nothing. A submodule that does not use the tool is no reason to come back. Its `exclude` row is enough.
