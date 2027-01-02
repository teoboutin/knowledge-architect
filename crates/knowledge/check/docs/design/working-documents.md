# Check design: Working documents

## What can a check tell us about a working document? `subject:plan-outline-left-to-authors`

An author can fill every prescribed section of a plan and leave out
the one constraint that decides the work. We used to require a fixed list
of sections, which encouraged people to complete the form and told
a reviewer little about whether anyone could proceed from the result.

### Check what the listing and the references depend on

Before placing an anchor, establish that the directory has a usable name
and a README. Require the level-one title of that README, because the
inventory shows nothing else. Check any slug an author chose to supply
and every reference in the authored documents.

### Leave the outline to authors and reviewers

Neither the README nor the other documents owe a section. The last tool
to read one by name chose the starting points of an audit from what a plan
listed as already decided. An author now selects a document directly.
A future tool that wants a named section should bring that
need to `design@model@work-in-progress-can-be-listed-and-cited` before asking every working document
to carry it.

A passing document can still mislead its reader. See
`design@methodology@plan-handoff` for how to test whether a newcomer
can act on it.

## Who notices when preserved evidence changes? `subject:a-frozen-file-is-guarded-by-the-review`

A working document keeps a survey in its material/ directory. Someone later edits the survey, and the
conclusion that depends on it no longer matches. Every link still resolves, so the checker
reports nothing. This is deliberate. Reviewers judge changes to preserved evidence.

### Why a check on the edit was not enough

We once refused any commit that changed completed work set aside in a directory of its
own. Three commits could get around it. The first moved the file out, the second edited it
as ordinary work and the third moved it back, each one allowed. Refusing the first step
would have prevented people from removing a file that was there by mistake. The owner
concluded that a check could not reliably cover every such sequence and that a review
handles them with more flexibility.

The directory has gone and the reasoning still applies to material. An edit can be right.
Someone may remove private information, or correct a wrong attribution. Whether the
evidence still supports the document's conclusion depends on what changed.

### What helps a reviewer notice

The change is visible in the diff of the contribution. Compare it with the statement in
the document that relies on it, and look for an explanation in the commit. If the evidence was
replaced by a new investigation, keeping both is often clearer. See
`design@model@material-is-not-checked-and-defines-nothing` for why material is exempt from the checks in the
first place.

- `relies-on` `design@model@material-is-not-checked-and-defines-nothing`
