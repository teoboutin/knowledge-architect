---
kind: question
---
# Pointers written as bare plain text to clear a finding reach no check, and the rule against them is reopened

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

`design@knowledge@plain-text-is-no-repair` refuses plain text as the repair of a finding. Its
tripwire fired at its second instance, so the decision is reopened, with a mechanical check for
plain-text pointers among the candidates. Ten instances are known, and the re-entry point has
been met seven times with no discussion. Of the first three, the finding on a reference-shaped token outside backticks, `design@check@reference-shape-outside-span`, reports the
first, references in the checker's syntax with their backticks removed, and neither of the other
two: a bare path, and the bare name of a skill still to be created, which no table defines.

## Context

The instances:

- The first pass of the design-record axis on this repository: its report file had its references
  to the heads the pass removed turned into plain text in the checker's syntax, in the commit
  "[audit] Pass 1 of the design-record axis applied: its edits in the branch, F1 to F18 and F21
  carried out, two issues opened". The form the decision admits for such a file is the bare slug in
  backticks.
- A thaum session on knowledge-architect 0.7.0: a commit message named a directory its plan will
  create; backticked, `commits` reported it as a path naming no anchor, and the session wrote it
  bare, with no issue beside it. The checked form existed, `path@elsewhere@<path>`, which the
  finding's repair named "for a path outside this tree"; the repair line now names it for any
  other path this tree does not hold than one of this project that its ignore rules cover, as
  primer “where-knowledge-goes” does. Standing answer and C1 of that
  session's retrospective workflow file.
- This repository's session that shipped the retrospective intake: a spec and several commit
  messages named the skill the work would create in plain text, beside no issue, since a reference
  to a skill that does not exist is a finding. A record of a deliberation now names a skill or an
  agent its work removes or will create by its bare name in backticks, as it names such an entry,
  per primer “where-knowledge-goes”. C1 of that session's retrospective workflow file.

The suspected mechanism, in one sentence: a writer who meets a finding with no form it recognises
removes the backticks, and nothing reads text outside backticks unless it is reference-shaped.

Re-entry point: the owner's word. A further instance is added to the list above, as evidence for
that discussion, and reopens nothing by itself.

The tripwire that watched for these instances left the tripwires home when it fired, per
skill “knowledge-architect-issue-tracking / movement-instruction”; this entry carries its instances.

A fourth instance, which meets the re-entry point, and a form the checker lacks: a path at the root
of every installing project, named from a published Component's text. Two heads of
register “design”, decision “committed-intake-analysis” and
decision “received-file-marked”, name docs/retrospective-reports/ at the project's root
in plain text; each now cites this entry beside the path. `path@*@<path>` names each Component's own
copy and resolves in no Component of an installing project before its first intake, and a path
anchored at this repository's root names this repository's directory only. The installed text names
the same directory and docs/audit-reports/ in plain text too, in the primer's knowledge table and
closing paragraph, the intake skill and the design-record auditor's definition; it cannot cite this
entry, per decision “shipped-text-cites-no-entry”, and a mention of a directory the reader
is not asked to follow is outside `design@knowledge@plain-text-is-no-repair`. Two more sites:
decision “committed-audit-report” writes the audit directory as a span with a
placeholder, which the checker reads as no reference, and this repository's own intake skill,
skill “klarch-retrospective-intake”, names the analyses' directory bare in its description, and
the former query issue on pending reports wrote the installing
project's paths bare at five sites. A
candidate for the discussion: a reserved anchor for every installing project's root, which changes
`design@model@reserved-anchors` and `design@model@nothing-of-a-project-is-compiled-in`. Reported by the
retrospective of the intake of 2026-10-19, analysed at the intake of 2026-10-24.

Three further instances, each meeting the re-entry point again, in the retrospective files of the
intake of forty files; the other twenty files answer no, two of them saying they ran no search for
one:

- the narrowed goals, 2026-11-01: the owner's message quoted two goal slugs, each backticked with
  two hash signs before it; copied into a record, the checker reported each as a slug mid-line
  that defines nothing, and the session removed the backticks and said so beside them, with no
  issue entry. A slug span with its backticks removed is not reference-shaped, so
  `design@check@reference-shape-outside-span` does not report it. The case sits in a quotation,
  which `design@check@quotation-read-by-no-id-lint` exempts from the lints on ids, but the finding
  it met was the misplaced-slug finding, which that head does not name, and changing the owner's
  words to clear it kept no quotation verbatim. This instance matches the mechanism above word for
  word. Since December 2026 the misplaced-slug finding leaves quotations alone too;
- thaum's tripwire audit, 2026-11-01: about 60 horizons naming a file whose deletion an occasion
  counts from were written with bare paths in the application commit, beside no issue entry; the
  routing reviewer caught it, and after the review 17 plain paths stand beside an issue entry that
  project opened, which the exception of decision “plain-text-exceptions” admits. A
  bare path is read by no check;
- the slice that moved the consumers out, 2026-11-06: a goal drafted and not committed was named
  as a hash sign and its slug, in plain text, beside no issue entry, after both checked forms
  failed one of the two trees a commit message is judged against. A plain hash name is read by
  nothing, per `issue@check@a-plain-hash-item-name-is-read-by-nothing`.

The re-entry point has been met since the fourth instance and again by each of these three, and no
discussion has followed: a re-entry point met at each intake orders nothing by itself, and the
order of known work is the owner's. The analyses are the sections "The pointers written bare of
three files" and the one on this entry's re-entry point of
2026-11-01-knowledge-architect-narrowed-goals-klarch-workflow, in the commit "[intake] The analyses
of forty received retrospective files, three outcomes for the owner".

A further instance, meeting the re-entry point again, from the retrospective files of the second
slice of the goals' milestone, 2026-11-11: the anchored form of the root goals home's reference, which the checker refuses as
malformed in backticks, written without backticks at ten sites of the slice's plan documents,
beside no issue entry, as syntax examples of the form the slice refused. The bare-token lint did
not report it: it reports a token that reads as a well-formed reference, and the candidate rule
reads this one as malformed; a copy of the minimal mock project still passes with the form bare on
0.10.0. A candidate for the discussion, from that file: the lint also reports a token of a known
kind in a shape the backticked form refuses, with the backticked form's repair. The checked form
the case needed already existed: a sentence that names the form in words.

A further instance, meeting the re-entry point again, from the retrospective files of the intake
of twenty files: C2 of 2026-11-22-knowledge-architect-owner-rulings-and-title-rules-klarch-workflow.
In the spec on head titles that must not mislead, heads still to be created whose slugs their
threads hold were written as a plain hash sign and the slug, after the bare slug in backticks was
reported as the thread written without its kind; the plain form is read by no check, per
`issue@check@a-plain-hash-item-name-is-read-by-nothing`. The checked form existed: inside the spec,
the thread's reference, which the finding names as its repair, since the heads were still to be
written and the reference to the thread holding each one's decision was the only checked form
inside the spec that reached it.

A further instance, meeting the re-entry point again, from the retrospective files of the intake of
seventy-nine files: C1 of 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow, the project whose
tripwire audit of 2026-11-01 is listed above. Twelve tripwire horizons counted occasions from the
commit that deletes a plan document's file, written as plain paths beside the project's issue that
records the missing form, which the first exception of decision “plain-text-exceptions”
admits. The 0.11.0 migration of plan documents into directories moved each such file, so the
deletion each horizon waited for had already happened, in the migration commit, and `check` passed;
the standing-state reviewer found it. The session rewrote the twelve paths by a text substitution
to the plain path of each plan's directory, again beside that issue. The file proposes a check over
every `**Watches until:**` line reporting a path-shaped span the tree does not hold, a scoped form
of the question this entry's closing names; it meets
`design@check@unanchored-path-first-segment-here`. Tripwires have retired since, so nothing is left for that check to read.

## Why it matters

A pointer written bare is read by no check, so it dangles unseen when its target moves, against
`goal@documentation-stays-consistent`. Of the first three instances, the two later each had a
repair in reach, a checked form or an admitted bare name, which the finding's message did not name
or no text gave; so did the instances of the second slice of the goals' milestone and of the intake
of twenty files, whose checked form already existed, while the fourth met a form the checker lacks.

## Possible resolution

A design discussion under skill “knowledge-architect-design” that keeps
`design@knowledge@plain-text-is-no-repair` with its reasons, or changes it: at least, whether a
check reports a path-shaped or a skill-name-shaped token outside backticks, beside class A, with a
census of its false positives over this tree and thaum's.
