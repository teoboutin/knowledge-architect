%% The terms shared by writing a plan document and carrying one out: `design@agent-skills@term-defined-at-first-load`.
The word "plan" alone never names a document: say spec, milestone document, or plan document.
**The owner** is the person whose word closes a fork, and every question `primer@question-authority` reserves to the owner.

| word | meaning |
| --- | --- |
| **plan document** | a spec, a milestone document, or the spec of a slice, each a directory (`skill@knowledge-architect-planning@plans-layout`). Temporary: a spec and a milestone leave when their work lands; a slice's spec is harvested when its slice lands, and leaves with its milestone |
| **plans directory** | docs/plans/ at the project's root, the one directory where a project keeps its plan documents. The checker fixes the path (`skill@knowledge-architect-planning@plans-layout`) |
| **spec** | the plan document of work done in one branch and one PR: the converged design and a concise implementation sequence. Cited `spec@plans@<id>` |
| **step** | one item of an implementation sequence, in a spec or in a slice |
| **slice** | a part of a milestone that is one branch and one PR, with its own spec, a directory inside the milestone's, cited `spec@<milestone>@<slice>` |
| **milestone** | work across several PRs, with design sessions between them. Its plan documents are one directory: the **milestone document**, its `README.md` with the files beside it, and one spec directory per slice. Cited `milestone@plans@<id>` |
| **harvested** | the state of a slice's spec once its slice has landed: its directory moved under its milestone's `harvested/`, frozen there, until the milestone's directory leaves (`skill@knowledge-architect-plan-execution@plan-document-leaves`) |
| **frozen** | no commit modifies the file |
| **item** | a thread, an argument, a criterion or an acceptance criterion, defined in a plan document as a level-three heading ending with its slug, under the section of its kind (`skill@knowledge-architect-planning@spec-contents`) |
| **roadmap** | docs/roadmap.md at the project's root, optional: the order in which the owner wants known work done (`skill@knowledge-architect-planning@spec-or-milestone`) |
| **transcript** | the harness's log of a session, on disk. It keeps the records from before a compaction. A plan document's committed copy of a design discussion's sessions is a file of its `transcripts/` |
| **assembly** | writing a plan document from the discussion's transcript (`skill@knowledge-architect-planning@spec-contents`) |
| **converged** | convergence holds, as loop step 6 of `skill@knowledge-architect-design@discussion-loop` defines it |
| **thread** | one open question or proposal of a design discussion, the unit that carries a state, as `skill@knowledge-architect-design@discussion-overview` defines it; a thread closed `approved` or `argued` carries one decision or more, as `skill@knowledge-architect-design@threads-and-states` says |
| **criterion** | what proposals were judged against: **binding** rules a proposal out, **weighed** makes failing it a cost the owner rules on |
| **acceptance criterion** | a check on a decision of the plan document, one a thread closed `approved` or `argued` carries, that only the work's built code can apply, and whose firing would show the decision wrong |
| **material** | a finding made after a thread closed that defeats a reason the closure gave, a premise it rested on, or a criterion it claimed to meet, as `skill@knowledge-architect-design@decision-authority` defines it, which says how one is answered |
| **audit** | the reading of a slice's entry, or of a spec, against the tree and the design homes before its work is implemented |
| **harvest** | the recording of what a landing established into the project's durable homes |
