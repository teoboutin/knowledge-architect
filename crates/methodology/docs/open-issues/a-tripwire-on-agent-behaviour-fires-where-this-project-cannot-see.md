---
kind: design
---
# A tripwire on agent behaviour under the workflow fires in sessions this project does not see

## Summary

Consumer sessions may hide tripwire evidence even with retrospective reports.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The tripwires that guard this Component's decisions fire on how agents behave under the installed
skills. That behaviour happens mostly in the sessions of consumer projects. Every re-entry point
these tripwires name is an occasion of this repository, so a firing elsewhere is not guaranteed to
reach it. Finding W2 of the retrospective of 2026-10-05.

## Details

### What

The instances, in register “tripwire”:

- The tripwires first recorded from the premortem of the decision now recorded as
  decision “new-or-reshaped-head-needs-design”, and of `in-change-path`, now decision “bounded-path-records-in-the-commit-message”,
  named the transcript review and the standing-state review as re-entry points. Some have since
  fired or been replaced. Neither reviewer does the check: the transcript reviewer does not read
  the tripwires homes, and the standing-state reviewer is given no transcript. The standing-state
  reviewer of that branch found it, and the re-entry points were moved to the session's
  retrospective.
- The tripwire on a ruling lost at assembly had the same defect, repaired after that
  retrospective; it left its home when its horizon passed, in the commit "[plans] The spec of the graded entries' assembly and of `klarch id` leaves: its work has landed, and every default is ruled".
- The premortem of the plain-text escape for text in the checker's syntax, an exception of
  decision “plain-text-exceptions”, named a
  cause it could not guard: a consumer's own entry for a gap of the checker stays open, with its
  plain-text sites, after a release ships the checked form, because nothing tells the consumer.
  The evidence is in the consumer's sessions, so it gets no tripwire and is recorded here as one
  more instance. The retrospective's standing question on references written without backticks,
  in skill “knowledge-architect-retrospective / what-it-examines”, is the one channel that carries such a gap
  to this repository.
- The premortem of the work that built decision “settled-means-recorded” named two causes of agent behaviour
  whose evidence is only in sessions: the paragraph that opens the primer's list of installed skills
  not recalled at the moment it binds, and a plugin's skill loaded in place of an installed one. Both
  were dropped as tripwires, the owner seeing them while carrying work.

After those repairs, the re-entry point each tripwire of this Component names is one of these
occasions of this repository, read in the `**Re-entry:**` line of each entry of
register “tripwire”: a retrospective of one of its sessions; the standing-state
review, or another axis of the review of a change, the decision-record review among them; a step of
a session's own procedure, such as the session's verification of each pass's report of an audit.
Several name two of them. The repairs moved the gap rather than closing it: the
installed retrospective skill opens no tripwires home, and runs only when the owner accepts it, so
the tripwires whose evidence is in a session's transcript are read by no step of any procedure. The
standing-state reviewer reads them, and has no transcript. One of them fired on the branch that
opened this entry, and was judged only because that branch's transcript reviewer raised it as an
item with no outcome. Its replacement guarding
decision “new-or-reshaped-head-needs-design” read its evidence from the commit history,
which the standing-state reviewer holds, and left when its horizon passed unfired.

A session of a consumer project that meets the firing evidence reaches this repository only if its
owner runs the retrospective and sends the workflow's file as an issue.

The suspected mechanism, in one sentence: a tripwire about the shipped skills watches how agents
behave in sessions, and no occasion that reads a tripwires home holds a session's record, in this
repository or in a consumer project.

The installed issue-tracking skill defines the re-entry point as "the checkpoint at which it is
read again", and names the standing-state reviewer as the standing one. It does not ask that the
occasion holds the firing evidence.

### Why it matters

`goal@the-workflow-improves-through-real-use` relies on evidence from real
sessions reaching the decisions it bears on. decision “standing-state-review-before-every-merge”
makes the standing-state review the standing re-entry point of every tripwire home, and that review
holds only the tree. A tripwire whose evidence arises where nobody reads the tripwire guards
nothing, and the decision it watches is treated as safe without having been watched.

### Re-entry

A design discussion about how the tripwires of the shipped skills are watched, raised on the owner's
word. An incoming retrospective file is analysed under
skill “knowledge-architect-retrospective-intake”, with what this repository's
skill “klarch-retrospective-intake” adds, and the seed review of the installed intake's search
reads the firing clause of every tripwire its selection does not hold against the file, and names
a tripwire it meets, which a searcher then reads whole, as it reads each tripwire the selection
holds.
That search reads only what the file carries. The owner reported a shape under consideration:
tripwires that watch agent behaviour under the workflow get a re-entry point at the receipt of a
retrospective, and the watched behaviours are recorded in the shipped retrospective skill itself, or
in the agent-skills crate behind a command, so that they are not committed in other projects. The
owner reported it as larger design work. In a later discussion, about where the search for the
issues and tripwires a piece of work bears on runs, the owner reported the later aim of that work:
the retrospective skill reads the tripwires of this project with no hand edit of the questions it
asks.
`klarch transcript search`, with `--all-projects` and `--subagents`, reads every session on a
machine, consumers' included, which that work can use, per
`design@transcript@transcript-query-verbs`.

### What would close it

A decision on how a tripwire about the shipped skills is re-entered when its evidence arises in a
consumer project, recorded and built: the retrospective watching the tripwires of this repository,
the owner's plan above. The rule for a tripwire written here is decided:
decision “tripwire-admission-test” admits a cause only where its evidence lands where
tripwires are read, the tree, the history, an audit report or a retrospective file the intake
receives, so a tripwire whose evidence lives only in a session's transcript is no longer written.
