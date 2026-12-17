# Retrospective intake at knowledge-architect

Read with `cargo klarch guidance --activity intake` when the owner asks for action or
advice on a received report and while carrying out its analysis. This repository is the
upstream. Resolve common workflow and checker findings here. Omit the sending steps
under `design@knowledge-architect@workflow-findings-stay-here`.

## Identify the files

- Analyse a workflow report from any project, whether written by a retrospective or the
  workflow axis of an audit. Accept names ending in `-klarch-workflow.md` and earlier
  `<date>-<project>[-<subject>]-workflow.md` names.
- Analyse this project's own `<date>-knowledge-architect[-<subject>].md` report too.
- Read another project's companion project report locally for context only. Leave its
  findings to that project. Keep everything beyond what its workflow report discloses
  out of the analysis and shared materials. Omit the other project's paths, design heads
  and internal details even when explaining an interaction. Describe the role of the
  affected text in words.

## Compare and route

Identify the comparison commit with `git describe --tags origin/main`. Read the blamed
source at the workflow version named in the report and compare it with the current
source. Use this repository's release tag for a released version and the identified
commit for a self-build. For older versions inspect the source used to assemble the
installed text at that revision. Another project's starting commit belongs to its own
repository. Leave that checkout alone.

Apply development guidance to fixes in the methodology and checker sources. Edit common
instructions at their source in `path@methodology@src/`. Decide each outcome under
`design@knowledge-architect@committed-findings-analysis`. Handle now, open an issue or
explain why no change is needed. If work outgrows this branch, name its issue or plan
in the outcome. Keep the public analysis under
`path@knowledge-architect@docs/retrospective-reports/` until every outcome is carried out.

## Preserve standing answers

Give each standing answer its own section. In the commit that writes the analysis also
record the following evidence.

- Add review costs to `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`,
  one line per branch with the report stem.
- Add a missed entry bearing on work added after the search as an instance of
  `issue@agent-skills@a-record-search-misses-what-is-added-after-it`.
- Verify caught slips under `design@knowledge-architect@received-caught-slips-tallied`.
  Give the answer one shared Default and Outcome. Tally each row by instruction and file
  stem in `issue@agent-skills@caught-slips-are-tallied-by-instruction`. Use a checked
  reference if the instruction has a surviving referenceable section, otherwise describe
  the instruction in words. Where an issue already covers that instruction's delivery
  or collects instances of its act, add the row there instead.

For workflow rows include the reported knowledge-architect version. Count distinct
received workflow files since the instruction's last delivery change. On recurrence
in at least two files open a design issue on delivery and move its rows there unless
already covered. For our own project instructions use the same tally with the starting
main commit and count project reports separately.

## Close

Follow intake guidance for removing completed analyses and marking and moving originals.
Apply it to every analysed workflow file and our own analysed project file. Leave another
project's companion report unmarked and in place.
