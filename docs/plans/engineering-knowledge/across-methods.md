# What happens when several methods apply?

Q1201–1202. A contributor may decide a check is adequate, only to
encounter a reviewer who interprets the suggested technique as required.
Follow the same work through both readings. Distinguish an obligation
in the text from a plausible interpretation and from behaviour actually
observed. Try the methods without this repository's additions too.

The study starts at the commit “Distinguish testing a configuration
file from testing effective settings”. Four independent Claude Opus
investigators used the published searcher role. Each received the same
revision and a different problem. These are readings of possible work.
They cannot tell us how frequently someone will make a mistake.

## What does the local Review addition contribute?

The standards addition predates the shared project context. At the
commit “Adopt the committed handbook in this checkout”, a reviewer
could not rely on receiving the project introduction. Now the shared
project source gives readers of AGENTS.md and all eleven published
roles the guide and release pointers. See [the division of context](review.md)
at Q1080–1087. The main session also gets explicit reading conditions
in its own introduction.

A reviewer starting with a role can judge an implementation without
ever opening the dispatcher's Review chapter. The addition cannot
reliably communicate a special assignment to that reader.

There is one useful reminder for a dispatcher on a release branch.
The change relative to main can omit most of the work that users will
receive. The release procedure already requires the comparison from
the previous release tag to the candidate, including a reading of
the net effect. See `design@knowledge-architect@changelog-reviewed-at-the-release`.

Q1203. We removed the duplicate addition. When revisiting release
work, consider how the dispatcher should give the reader
the changelog standard, exact comparison and scope in the assignment.
The release procedure still asks for fields of the retired review
system, as the earlier review study noticed. Keep the substantive
redesign of release and changelog work for later.

## A question for the authoring method

To judge a reminder, try removing it, then start with the question
that would lead someone to need it. Who can recognise the occasion?
Who actually receives the reminder? With release review the dispatcher
knows this is a release. A reader assigned one crate might have no
way to tell. A reminder addressed to the dispatcher could be useful
even if it adds nothing to the reader's standards. Judge its placement
by whether it prompts the handoff in time.

## What the four readings established

### Verification · What must agree?

Q1204. Begin the discussion with how authors can reveal the difference
between apparently similar cases. Try the lesson on verification before
deciding which changes to ship.

The [catalogue investigation](material/across/verification.md) found
no requirement for a mutation. An older convention survives in test
comments. Copying that convention could bring the obligation back in
practice. We have no measurement of that effect. In particular, the
investigator's deliberate use of many mutations to compare tests was
an experiment on the technique, not a sample of routine development.

A catalogue label and a detection limit can each occupy one line.
A reader checking the catalogue page can catch a missing label and
miss a tenfold error in the limit. Following the value to the report
shows where to look for the effect.

| What might be wrong? | What could distinguish the mistake? |
| --- | --- |
| The limit for this sensor | Compare with its specification. Try a reading between the old and new limits. |
| The comparison at equality | Give the classifier a known limit and try that value. |
| The catalogue omits a valid entry | Supply a collection and check what the reader receives. |

We replayed both versions of the fixture. Restoring the previous limit
left the rule tests green and failed the version that also checked
the specific value. A test derived from the configured limit can be
excellent for one question and useless for another. When a deliberate
behaviour change leaves existing tests green, ask what they could
distinguish. A permanent test of each value may still be unnecessary.

The [rule](material/across/rule-test.patch) and
[value](material/across/value-test.patch) histories apply independently
with git am in empty repositories. We normalised trailing whitespace
and compared the resulting Git trees with the originals. See the
[trial outputs](material/across/experiments.md) for all eighteen runs.

### Q1205–1207 · Which examples should reach the reader?

Authoring asks writers to try both variations while drafting. A reader
may need only the distinction they revealed. We removed the presumption
that an ordinary case needs an example. Check other chapters as we
revisit them for familiar techniques illustrated without benefit and
for recurring examples whose context changes silently.

Implementation now gives the questions directly and identifies a cue
for examining test sensitivity. Test Oracles carries the sensor trial
in place of a separate handbook example. The intended result is a
choice of evidence, with no obligation to demonstrate a failing run.

Q1208–1209. See [which examples to keep](examples.md) for the
examination of all eight methods before resuming the other findings.
Keep the useful trials accessible even when they leave the handbook.

### Repair · Does the example or the product need to change?

The [broken example investigation](material/across/example.md) found
that the route from a review finding to reconsidering an interface
works. The earlier choice is easier to miss. If the example calls
a nonexistent command, first recover what the reader needs. Try an
existing route, check for a broken promise and separate any proposal
for a new capability. An example alone grants no authority to create it.

Q1228–1229. Authoring now helps the contributor choose a response
after trying the example. An existing route can help the reader even
while a broken promise still needs attention. Keep review focused on
what the instructions let someone do. No additional review is required.

The distinction between working, maintained and historical material in
`design@knowledge@kinds-of-account` tells readers where to
start. It leaves open which details within a single passage or test
carry a commitment. See `design@knowledge@preserving-understanding` for that question, including the risk
of erasing a real promise by correcting the example alone.

The same investigator found that a direct edit to a generated chapter
can disappear. We reproduced the overwrite in a disposable project.
See `issue@check@handbook-edit-before-regeneration`. A contributor
who knows they edited a chapter may have no idea it has a separate
source. A catalogue trigger mentioning only source edits misses them.

Q1230–1232. Name the generated entry point and pages in the catalogue.
Give the recovery steps before recommending regeneration, including
staging source changes when appropriate. Keep the mechanical protection
question open. A diagnostic helps a reader who runs the check first.
It cannot protect someone invoking a writer directly.

### Handoff · What has already changed?

The [importer investigation](material/across/handoff.md) examined a
fictional owner discussion and a real trial. The [fixture](material/across/importer-case.patch)
includes all four sample files and an intentionally incomplete plan.
We rebuilt the importer and report libraries and ran the
[driver](material/across/prototype.md). Five readings in ten scheduled
intervals gave 50% completeness in the live export and 100% in the
archive. The latter omitted rows for missed readings. Following the
citation to the importer alone misses the report's denominator.

The archive observation can invalidate a general claim now even if
the team never implements archive support. Check the original scope.
An assumption limited to live exports can remain valid. If the entry
claimed every export, correct that scope as soon as the counterexample
is established. Keep intended changes to the importer in the plan.
If others still rely on the old account, consider how to reach them
before the feature lands.

Try comparing the plan with affected knowledge before handoff. A plan
can be usable and faithful to the discussion yet silently depart from
an assumption. The Knowledge role already teaches following implicit
dependencies. Planning could give a reason to use that perspective
alongside cold and transcript readings. Bring back questions requiring
the owner while they are available when practical. If another session
will continue the work, give it a route to the design exchange. Its own
journal need not contain that discussion.

Q1233–1236. Recording addresses a discovery that invalidates current
knowledge. Planning adds the standing record comparison and recommends
getting consequential questions back while the owner can answer them.
Design and Recording identify when to preserve the discussion, including
the owner's signal before an iterative session ends. Review and Planning
point later readers to the exchange that actually informed the work.

A conversation-only journal export of part of this discussion in a
disposable project retained two intermediate agent updates around the
owner's reply in order. Intervening tool bodies were absent. We checked
the exported file in the history directory and again as a linked plan
supplement. Both passed. This observation covers the local Codex trace.
A synthetic Claude transcript also preserved intermediate text in the
same message as a tool call and omitted the call and its result.
The conversation view cannot prove display or recover missing messages.

### Authority · Who can now act?

The [historical investigation](material/across/permission.md) found
a qualification lost when permission to repair unrelated mistakes
was shortened. We checked the ruling in the extraction plan and the
repair recorded in “Eight reviewers read PR 4”. A clear new sentence
can still grant more discretion than anyone intended. Compare a case
that the earlier condition excluded and the new wording admits. Try
the reverse for a permission that could have disappeared.

Q1237. Authoring and the instructions role now compare the permitted
actions in both directions. See `design@knowledge@learning-from-our-own-use`.

Q1238–1242. The owner confirmed that the useful part of the original
test was how readily a reader could establish the correction. The
v0.12.0 primer explicitly named wording that had become false. Keep
that expectation for documentation, allowing readily available evidence
outside the diff. A disagreement with an implementation can still be
a defect in the implementation.

The main session now distinguishes work needed for the requested
result, incidental repairs and unresolved discoveries worth preserving.
See `design@methodology@incidental-repairs`. The old ban on changing
behaviour or test outcomes, separate commit per fix and required
end-of-turn inventory stay retired.

## Questions to take back into authoring

| Trial for an author | What it can reveal |
| --- | --- |
| Keep the edit the same size and vary what depends on it. | An example teaches the visible shape of a change as the reason to choose a technique. |
| Let the example fail. | An illustration silently becomes a product requirement. |
| Follow one discovery from a trial into the standing record and a handoff. | Two methods each leave responsibility for the transition to the other. |
| Try a case just outside an earlier permission. | A concise rewrite changes who may act. |

These are proposed techniques. Use the existing distinctions about
responsibility and discretion to decide which changes deserve inclusion.
Implementation and Planning lack the separate responsibilities heading
used by the other six methods. Identify the actual obligations before
adding headings. An example should not become compulsory to fill one.
