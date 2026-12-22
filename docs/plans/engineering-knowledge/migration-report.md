# Knowledge migration discussion report

## Starting points

- [Smoke study](smoke-test.md) covers the two changes to Git history.
  Review the differences between default delegation and the context
  a particular review needs before changing dispatch. Orchestration
  ownership stays parked.
- [Working agreement](migration-method.md) explains the scope, including
  following misplaced knowledge outside the five components.
- [Implementation gaps](implementation-gaps.md) records the assignment
  and implementer's choices. Independent review precedes integration.

## Progress

The [smoke study](smoke-test.md) has had an independent evidence check.
The five gap commits are now on this branch. Their combined tree matched
an independent Git merge calculation. The [code review](material/migration/gapcode.md)
and [record review](material/migration/gaprecord.md) examined the gap
branch before incorporation. The extra mutation runs did not complete.
The reviews established cases where even damage inside a selection
can pass unnoticed. See `issue@knowledge@validate-record-for-exploration`.

The [discussion recovery](material/migration/transcript.md) and
[root investigation](material/migration/roots.md) exposed conflicting
accounts of Model's role. Readers need to resolve relationships before
relying on them even while the implementation permits weaker checks.
The root now distinguishes that direction from the current phase boundary.
The owner clarified that a single Model function should establish
all conditions for exploration, independently of the query. The current
differences in refusal are gaps. Whether to combine Check and Model remains open. I would test the shared
validity boundary with separate crates first. Which clients would actually
benefit from depending on the remaining policy checks?

The [plan investigation](material/migration/plans.md) traces a question
across the reader, checker and handbook. Child component drafts are in
progress. The reports preserve earlier readings, including superseded
paths and recommendations. Treat them as evidence of what was examined.

## Reviewer resources

The owner identified memory pressure as a reason to keep permanent
reviewer slots. See `design@worktree-pool@slot-persistence` for the
distinction between cache reuse, running processes and storage.
During recovery we moved inactive scratch off tmpfs and limited
subsequent workers separately. A concurrent process failure is under
`issue@transcript@memory-during-transcript-discovery`. Neither the
move nor the kernel's choice of victim establishes a single cause.

## Plans and registers

The [register trials and consolidation map](material/migration/registers.md)
recover why a plan can be free to evolve while keeping one identity.
The goal citation question is resolved. A goal cannot cite a plan.
Plan items are narrower still. Only plan documents may cite them.
The checker can ignore a configuration file beside a design map.
See `issue@check@ignored-subject-settings`.

A plan recognises material/ only at its root. Subject registers
recognise it at any depth. I would keep the documented root location
for plans unless a real project needs nested archives. A silent
change could take an existing authored document out of checking.
For an agreed design that anticipates a new file, I would keep
planned paths in the undertaking and identify the intended behaviour
in design. A file name often changes while that agreement holds.

## Participation and knowledge in the handbook

The [participation investigation](material/migration/method1.md)
found an old rule surviving in an identifier and two issues. Verifying
a consequential premise and paying for a second reading of every
conclusion have different costs. See
`design@methodology@weighing-investigation-results`.

For the next discussion, should a short exchange that settles a
design question always warrant transcript review? I would keep the
test about the choice made, even when both messages fit on a screen.
Use the same reader for compatible concerns. A request to apply a
bounded repair with no discussion of alternatives is different.

The smoke study prompted small advice on examples that outlive a
requirement and on what to keep from a mutation experiment. The rule
about current reality in the local guide now permits historical
evidence explaining a live decision. A wider change to how we learn
from retrospective reports can wait for that discussion.

## Reading references

The [path investigation](material/migration/links.md) and
[language investigation](material/migration/language.md) cover the
merged explanations and where to follow them. Text search found a
test comment the checker missed during a redirect. Check both the
meaning and the scan boundary before treating an empty result as
evidence that a subject has no users.

The agreed scope in [navigation](recording-navigation.md) lets a
README point across the project. Today the checker can refuse that
link while interpreting reference definitions beyond the intended
scope. Before narrowing it, establish what split heading registers
use for their maps. See `design@check@links-are-navigation-rows`.
For scanner collisions I would first compare actual missed mistakes
with valid examples such as package names. See
`issue@model@a-span-with-an-empty-head-is-malformed-against-its-head`.

## One model, one verdict

The checker report and refusal rules now live in
`design-area@check@run-phases`. The phase that produces a finding
determines what the checker has to withhold. The proposed exploration
verdict belongs to each model. It can reuse a cached boolean on that
model. A single run over several commits can build several models.
The existing checked structure borrows the model and manifest and
does not yet establish relational validity. Keep that distinction
visible when deciding what to expose from Model.

## What survived a change of meaning?

Three issue accounts continued to use a count of intercepted errors
as a reason to relocate instructions. The target citation still
resolved after that rule had been reversed. The cases now separate
old observations from the questions worth pursuing today. The shared
reasoning is in `design@knowledge@interpreting-reports`. This is a
useful example for the eventual audit discussion.

The gap summary can repeat an ambiguous title. I kept the implemented
output for now. See `issue@query@premise-limit-summary`. A source
location could disambiguate a repeated heading without expanding
every premise to its full outline.

## Generator ownership and history

The [assembly trials](material/migration/assembly.md) found two
important exceptions to the old account. A replay preserves historical
handbooks. A conflict only in AGENTS.md can still stop a rewrite.
A working-tree repair can delete an untracked file from the handbook.
See `issue@check@handbook-edit-before-regeneration`.

Should an untracked file absent from the edition stop publication?
I would keep directory ownership and the warning for now. Refusing
every untracked file could strand pages generated by a previous
iteration before the first commit. A preview of exceptional removals
might help if we have evidence that people keep original work there.
The trials establish the behaviour, not how often people lose work.

The assembly investigator reported a failed directory change followed
by staging and a commit attempt in the feature checkout. The checkout
was clean and the reflog confirms no additional commit. Subsequent
readers have an explicit brief to avoid Git writes even for trials.
Use a checked working directory and stop on a failed change of directory.

## Following a register across boundaries

The register maps now separate declaring a home and interpreting
subjects from reading a conversion in progress. Follow
`design-area@model@registers` into `design-area@check@registers`
for what a failed check means. File and issue checks have a route
of their own. A reviewer of today's subject structure need not start
with the history of the tripwire register. The original area citations
and individual subject identities still work.

## Release history can lose information

The [release investigation](material/migration/release.md) reproduces
a skipped version that makes the next correct bump fail. See
`issue@check@release-without-entries`. I would settle whether the tool
can assume every release has an entry before altering the check.
Weakening the comparison would also hide mistakes. Comparing Cargo's
version to the latest heading would answer a different question.

The trials also showed that rebasing an unreleased entry can silently
place it under a released heading, and changing today's ignore rules
can mask a missing path in yesterday's message. The latter corrects
an assurance in both the design and a source comment. Keep the former
in view for the release-method discussion.

## Extension boundaries

The [API trials](material/migration/api.md) distinguish a path absent
from a staged snapshot from a binary file the reader omits. They also
confirm that a finding raised without a source over a commit tree loses
its commit. I updated the defect and closed the question about why an
extension should use the existing snapshot. See
`design@check@an-extension-reads-a-snapshot`.

The proposed exploration verdict needs the configured model. A common
call to today's structural checks would catch duplicate principles but
still accept a missing target. Decide how to ensure configuration when
implementing that function. No extension mechanism was changed.

## Which tree did we actually read?

The [walk trials](material/migration/walk.md) cover staged files,
omissions, unreadable sources and the checker's own source. The
historical foreign-build experiment changed a message in only one
checkout. Its appearance in the other established that recognising
the right source directories at runtime would still run the wrong
code. Which commands need protection remains open in
`issue@check@where-to-refuse-foreign-builds`.

A failure to start the Rust parser could produce silence where a
syntax error produces a finding. See `issue@model@parser-startup`.
We have yet to establish whether a supported build can reach that path.

## Which parts of the old workflow still reach contributors?

The [delivery and review study](material/migration/method2.md)
separates the occasion for early scrutiny from reviewer independence
and from resolving ambiguous instructions. Three source comments
still resolved after the split but would have led to the wrong
arguments. I redirected them. Setup still ships as a reference.
The agreed split between adoption decisions and host instructions
now appears as a gap in `design@methodology@guidance-selection`.

The [planning and verification study](material/migration/method3.md)
distinguishes choosing who can lead a design from choosing whether to
delegate work. I kept both explanations. The workspace optimisation
measurement remains local. The old issue about a maintained mutation
recipe checker now asks whether a one-time survey here would help.

For review, consider teaching a last comparison with the actual reports.
A repair can cover only half of one finding. A required disposition
per finding would repeat the administrative cost. For Retrospective,
consider where a contributor should send an observation if they have
no retrospective planned. Neither proposal changes a responsibility here.

## Query and the new validation boundary

The [query study](material/migration/queries.md) led to separate
routes for lookup, selection, audit, interfaces and upgrades.
I removed the intervening general directory. The scope of a limit
on a direct premise has its own explanation under
`design@query@limits-of-direct-premises`. Both a reviewer and the
maintainer of the selector need to find it.

I treated `id` as exploration. It asks about the record's definitions
and a caller can act on its answer. The common verdict would prevent
a contributor looking for a new name after adding a citation to it.
Choose the name first or finish the edit from the source files.
The checker still has to support repair. The distinction between
exploring a record and locating the declared homes of a project
deserves a look when implementing the common verdict.

The existing audit function has only test callers. Before building
on it, decide during Audit whether ordinary partitions plus validation
serve the need. An inventory's ability to locate everything says
little about which subjects to assign together.
