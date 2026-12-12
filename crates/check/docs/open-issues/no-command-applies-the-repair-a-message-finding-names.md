---
kind: design
---
# No command applies the repair a finding on a commit message names

## Summary

`commits` reports each reference in a commit message written without backticks or without its kind,
and names its repair, a respelling with one candidate. Nothing applies it: sessions apply the
repairs by scripts of their own, then amend and run `commits` again, in a loop. `check --fix`
writes generated and installed files only, and `commits` takes no `--fix`.

## Details

### What

What the commands do today: `commits --help` takes a range and no option;
`path@check@docs/design/generated-files-and-fixes.md` states that "`commits` judges history and
takes no `--fix`"; `design@check@fix-scope` admits two kinds of fix, the generated files and the
installed agent files.

Instances seen, from retrospective files:

- a pass of the design-record axis in thaum, a project that installs the workflow, 2026-11-01:
  `commits` reported 111, then 35, then 4 such references in the pass's commit message, each naming
  its repair; a script applied them;
- the development-and-components milestone of this repository, 2026-11-02: 21 findings on one
  audit's message, applied by a script, then an amend;
- the revision of the rules on Components, 2026-11-03: 41 findings on a message and 49 on its
  rewording, applied in a loop;
- this repository's branch on the goal case answered by layer, 2026-12-05, C1 of its workflow
  file: a first commit's message cited eleven entries without backticks; `commits` named each with
  the repair "write it in backticks", every one resolved, and the session applied them by a regex
  over the message file, then an amend;
- this repository's milestone on review rounds, 2026-12-06, C1 of its workflow file: after a goal
  was removed and a head reversed, `check` and `commits` named each stale form with its exact
  replacement, applied by hand at nine sites of the removed goal, three of the new head's slug, and
  in two commit messages refused for a bare slug whose first parent held the entry. It proposes a
  `--fix` that applies a finding's single named replacement, where the finding names exactly one;
- a slice of a project that installs the workflow, 2026-12-01, C3 of
  2026-12-01-ventus-protocol-slice-2-klarch-workflow, on knowledge-architect 0.11.0: three planned
  references whose files the slice created, which `check` reported with their `path` form, converted
  by `sed`. It proposes that `check --fix` rewrite a planned reference whose target exists to its
  `path` form. A fact for that case: `design@model@planned-path-form` leaves the conversion to the
  commit that creates the file, "and whether the plan still holds is that session's report to make",
  which a fix applied with no reading would skip.

Suspected mechanism, in one sentence: the repairs that are respellings follow from the finding, but
no fix reaches a message, since a message is history and `--fix` writes the working tree.

Three classes of finding differ, and only the first follows from the finding:

- a reference written without backticks, and a backticked bare id with one candidate: the span
  already names its target, so the respelling has one candidate;
- a plain word naming an entry: `design@check@plain-word-lint` names two repairs, the reference or
  a rename where the word is meant as an ordinary term, so a fix would choose, which
  `principle@safe-fix-definition` refuses;
- a reference to an item of a deleted plan document: the session chooses between the bare name and
  a harvested head, so a fix would choose too.

The nearest rival, from one of the files: `commits` writing the repaired message of a commit it
judged to a file, after the commit exists, for `git commit --amend -F`, "never amending by itself".
It edits no history, keeps the amend the session's, and does not judge a draft before the commit,
which `design@check@one-command-judges-messages-after-the-commit` refuses to a hook and to a
subcommand judging the tree and the message at the moment of committing. A `--fix` that rewrites a message file is the other shape a
file proposed. The same respellings in documents are applied by no command either:
`design@check@fix-scope` admits no respelling of a hand-written file, per
`design@check@id-lints-write-no-fix`. Six instances of such respellings applied by script in
documents, three in this repository and three in thaum, from the retrospective files received
from 2026-11-07 to 2026-11-13, are in
`path@elsewhere@docs/open-issues/path-quickfixes-read-against-the-lints-on-ids.md`, an entry
closed unbuilt, in the tree of the parent of the commit "[plans, knowledge-architect,
agent-skills, check] The spec of the path quick fixes leaves unbuilt, on the owner's word, with the
issues on it".

### Why it matters

The respellings follow from the finding with no judgement, a task
`goal@tasks-a-tool-does-better-are-the-tool-s` gives the published checker, and each loop
of script, amend and run repeats per message. A repair mode for a message rewrites the sentence of
`design@check@check-fix-flag` that "`commits` judges history and takes no `--fix`".

### What would close it

The re-entry point: a discussion under `skill@knowledge-architect-design` that admits or refuses a
`commits` output of the repaired message of the newest commit it judged, the respellings alone,
rewriting the sentence of `design@check@check-fix-flag`; held at the first design discussion that
adds a fix replacing a span of a file to the kinds of `design@check@fix-scope`, whose question
includes this one, or earlier on the owner's word. The design that made a fix data a finding carries,
`design@check@fixes-after-a-full-check`, weighed such a fix and set it aside, leaving this question
unruled. If admitted,
with a test through the binary over a mock project whose commit message holds one finding of each
class above, only the first repaired.
