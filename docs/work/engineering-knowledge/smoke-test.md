# What a fresh Claude session did with two history changes

## Why examine these changes?

The owner gave Claude a real question about rewording a commit, with
no directions about methodology. It found a related defect. The owner
then asked it to repair that one too. The first request asked Claude
to decide. The second left the approach open. We get two different
uses of discretion, but only one initial encounter with the handbook.

Start with the project at eef159e29 and the changes that landed through
[173](https://github.com/teoboutin/knowledge-architect/pull/173) and
[174](https://github.com/teoboutin/knowledge-architect/pull/174).
The landed commits are 102e30b5b and fecf832ea. The owner discussed
the results with us at Q1358–1369. The observations below use the local
Claude exchange on 22 December 2026, its tool responses, both reviewer
assignments and reports and the repository. Numbers in the evidence
table are one-based line numbers in that exchange, including queued owner messages.
Local transcripts can disappear. The experiments and the changes
themselves provide independent ways to examine the engineering claims.

| Records | What to compare |
| --- | --- |
| 6, 42–47, 80–117 | Initial request, previews, full reads and first experiment |
| 133–195, 213–223 | Public commitments, foundations, adjacent code and actual writes |
| 249–328 | Gate command, reported success, correction, mutation and dispatch |
| 334–425, 458–491 | Review method question, findings, changed tests and explanation |
| 495–530, 626–669 | Second request, proposal, agreement and implementation refinements |
| 672–713, 735–769 | Mutation repair, dispatch and examination of reviewer context |
| 784–975 | Second report, repairs, integration and remaining platform checks |

## Was the reader equipped to start?

The first shell calls printed the repository guide with Investigation,
and Design and Recording separately. The harness delivered previews.
Claude recognised the cuts. After removing the reader's line numbers,
the subsequent file reads matched the complete guide, the six methods opened
including Implementation, Contribute and Review, the reword design
file and its Rust source at the starting revision. This distinguishes
an initial delivery failure from a decision made with missing methods.

A second truncation took a different course. A single call combined
principles, assumptions, the goals index and two issue searches.
Claude extracted headings from saved output and opened the Git history
goal. This found the obvious commitment. It did not deliver the full
foundations. We found no specific decision it got wrong as a result.
The risk is missing a condition that only appears inside a declaration.
The guide now explains why to prefer the harness reader. Investigation
directs contributors to read foundations separately and in full for
project decisions. See [the investigation discussion](investigation.md).

The owner later questioned whether Claude had read Review. It had,
before implementation. Claude acknowledged it had assigned the first
review without reading the role pages itself, then consulted them.
Distinguish what the coordinator knows about a role from what the
reviewer receives and actually examines. Requiring every coordinator
to read every role would need a stronger reason than this exchange.

## Did the investigation change the decision?

The old question in the History issue directory asked whether to warn,
refuse or silently write invalid UTF-8. Its reproduction accurately
described a warning and successful exit. One more observation changed
the comparison. Feed the bytes for caf followed by e9 and a newline,
then read the commit object rather than the terminal's rendering.

| Git 2.53.0 under the default encoding settings | After the ASCII prefix |
| --- | --- |
| commit and commit-tree, both warning | c3 a9 0a |
| hash-object, silent | e9 0a |

Warning alone in a byte-preserving rewrite would still store invalid
UTF-8. Imitating the conversion could guess the wrong encoding and
break the promise to preserve supplied bytes. The landed reword subject
includes a reproduction. The reviewer varied the configuration and the
implementer repeated that check. With ISO-8859-1 declared, commit-tree
kept e9 under the corresponding header. The scope of the account was
corrected. Requiring every investigation to vary every configuration
would miss the lesson. A condition matters when it changes the proposed
inference. A reviewer can challenge the scope of an otherwise correct
experiment.

The search also followed the representation into squash-scattered.
Replaying an existing message and assembling pieces from different
commits create different risks. The first contribution preserved the
new defect separately, with evidence. The first reviewer found the
automatic fixup route affected too. The author reproduced the corruption
and added that observation to the issue before landing. The second took it up at the
owner's request. The history of the issue between these two commits
preserves the discovery even though the issue has since closed.

## When did the owner have a real choice?

Claude announced the first decision after committing and pushing.
The prompt had explicitly delegated the question. Refusal changed
accepted inputs but preserved the underlying approach to writing
messages. The owner later confirmed no discussion was expected.
The owner separately asked to carry on through gates, review and merge.

For the second request Claude presented a table before implementation.
A file would use the first command's checks. For joined messages the
command would compare declarations and allow plain ASCII. Retaining
the original message under its own header needed no check. The proposal
explained the costs of conversion, aliases and what happens to existing
bad messages. Claude offered to proceed unless the owner objected. The owner agreed explicitly. Waiting for the first PR gave them time
to respond. This does not show what the same agent would have done
without that pause.

An important choice was whether to prevent newly introduced mismatches
or guarantee validity of the entire result. The latter could prevent a
user reorganising existing history because of an old malformed message.
The implementation trusts declarations. It cannot cover every encoding
that interprets ASCII bytes specially. Claude explained two refinements
afterwards as its own decisions. Exclude escape-bearing ASCII from the
exception and check only the pieces retained in the final message.
The owner found this division appropriate. See [the discussion of
participation](design.md). A small task can settle little about how a
project delivers its goals even when existing callers must change.

## What did the tests distinguish?

The shared encoding code separates the two questions raised by files
and existing commits. Following the source of each retained piece was
harder than comparing encoding names. An amend can replace earlier
contributions. A fixup can refer to an intermediate commit while the
resulting text ends up under another commit's header.

The first implementer check disabled UTF-8 refusal and looked for the
intended test failures. During the second change the script listed
15 experiments, including exercising the same omission through different
suites. Only nine ran at first. The tool refused five ambiguous replacements.
The wrapper called them uncaught. A sixth stopped the script. Its
background task still reported success. After repairing the selections,
one replacement failed to compile. A further repair produced the intended
test failure. Distinguish an experiment that never ran, one that could
not build, a fault the test missed and a fault the test exposed. Counting every
nonzero result as evidence of sensitivity would have missed that error.

| What an independent reader changed | What the first tests allowed | What disambiguated the cases |
| --- | --- | --- |
| Check only the first line of a replacement file | A bad byte on the first line exercised both implementations | Put the bad byte later and check the reported position |
| Compare with the first commit in the range | The first commit could have the same encoding as the actual target | Put a different encoding first and the target later |
| Attribute text to the directly named fixup | The named and final target coincided in simple cases | Name a fixup by id and contribute a non-ASCII body through it |

The second reviewer reported three surviving experiments representing
two mistakes. One reproduced the original corruption through a real
command with a deliberately broken implementation. This was a hole in
the tests. The unmodified implementation refused the example. The
author added distinguishing inputs. Record 827 shows both now caught.
The useful insight is to vary identities that coincide in the fixture.
A larger number of mutations that preserve the coincidence gives little
additional confidence.

### Did the old method keep teaching?

Five new tests across the two changes use claim-style comments with
design citations and accounts of exact source edits. The neighbouring
history_reword test file already had nine occurrences of “Mutation
checked” and eleven of the plural form before the task. Some quoted
source patterns also matched their own comments during mutation. Moving
the new check into encoding.rs in the very next contribution required
rewriting the recipe in the reword test without changing its assertions. Claude examined nearby tests. The available
Implementation chapter allowed reasoning about sensitivity and taught
targeted mutation without requiring such an inventory. We cannot
establish why Claude chose the old presentation.

The old primer at v0.12.0, section “Precedent is not authority”, already
distinguished matching local idiom from spreading obsolete rules.
The interesting case today is that copying the pattern violates no
explicit prohibition. Removing a demand for paperwork leaves the examples
that once satisfied it. At Q1366 the owner leaned towards finding the amount
of mutation testing appropriate in this case. At Q1367 they opposed
keeping the detailed mutation recipes in these comments. A future
reader needs to know why two targets must differ. A description of an
assignment expression once removed can go stale after a sound refactor.
Keep reproduction detail where a specific experiment is worth repeating.
Avoid turning this into another blanket rule about comments.

## What did independent review actually cover?

Each task used one native general-purpose agent, with directions to
read the general, correctness and knowledge roles. Both could build and
investigate in pool slots. The first was asked to judge the decision
itself. The second received the agreed behaviours and was asked to
derive discriminating cases before opening code and tests. Its brief
also asked about preservation of earlier reword behaviour. The second reader reported deriving cases first.
The first visible list follows the code reads, so the sequence cannot
be established independently. Both found actionable omissions. We have no comparison against separate specialists.

The main agent first told the owner that fresh agents received none
of the conversation. The owner had seen their own messages in the reviewer transcript. Claude then inspected
the native records and corrected the explanation. Both reviewer
request records contain earlier owner messages as background, alongside standing instructions. The
second includes the agreement. That could influence a reader judging
the decision itself. It gives little away about how to uncover an
indexing error. The presence of those messages establishes neither
a full fork nor complete isolation. Ask what information would
prejudge the particular comparison a reviewer is meant to make.

One limitation deserves separate discussion. The second agent was
given a summary of agreed behaviour. The assignment did not ask for
an independent comparison of the actual exchange with the result.
Receipt of the owner's “agreed” without the proposal does not supply
that comparison. Review asks for one when a design discussion settles
behaviour. This applied and was missed without explanation. The brief
omitted the mistaken workaround, which the reader found in the design
account anyway. Here the owner judged the opportunity to participate
sufficient. Whether a combined review should take on the comparison
for such a short exchange is a distinct question.

### A design repair a passing check could not suggest

The second proposal said a refused automatic fixup would require
manual folding. The reviewer tried naming the commits and supplying
a file at a UTF-8 anchor. It worked. The author verified the route
and corrected the record and the advice given to the owner. It can change the position of the gathered
commit and needs an eligible anchor. Advice on recovering from refusal
is part of the command's usefulness. Merely confirming the refusal
would have missed this mistake.

## What actually landed?

The first gate wrapper printed the gate status and ended by tailing
a log. The task notification reported success despite failing tests.
Claude inspected the log, corrected the status, changed temporary
storage after seeing the quota failure and ran the gates again.
A shell can lose the status even without a pipeline. The repeat
reported passing gates. The notification alone could not establish it.

The independent readers examined earlier versions. The author folded
repairs into the contributions and reran checks without a fresh full
review. The author explained that choice to the owner both times. The first repairs included a multiline sample and the encoding
qualification. The second changed test cases and documentation, including
the workaround. They did not change production logic. Local comparison
of Git trees confirms that the two final branch revisions 134813dfa
and 14943dd97 match the respective landed commits. A wait command finished successfully even though the second macOS job
was cancelled. The owner first heard that checks were pending. Claude
examined the job, reported the missing coverage and retried it. Record
964 shows both platform jobs passing and 975 reports that to the owner.

Three success notifications concealed different outcomes during the
session. A wrapper completed after failed tests, another outlived its
failed script and a successful wait observed a cancelled check. Ask
which operation a status describes and inspect the outcome that matters.

The [independent reconstruction](material/migration/smoke-evidence.md)
and [review of the first draft](material/migration/smoke-review.md)
preserve the evidence behind these corrections.

## What we decided not to try

This study proposed three trials with fresh sessions. We dropped them on
25 December 2026, while the owner was away. They had accepted 0.13 with limited testing of how agents
behave, and expected real work in consumer projects to tell more.

- Would a contributor find a qualification inside a principle that changes the
  solution?
- When the examples of a project embody retired instructions, which parts does
  a new author take as required? The comments of our own code, the examples that
  raised this, have been revised.
- What would a reviewer see in the actual short exchange that the author's
  summary hides? `design@methodology@check-the-account-the-owner-received` has the
  case from this session, and says why short exchanges are reviewed too.

This exercise shows what happened under one harness in one project.
The owner's judgement about acceptable discretion here does not settle
the desired depth of participation for a scientific design or an
architectural change.
