---
kind: question
---
# No command applies the repair a finding on a commit message names

`commits` reports each reference in a message that lacks its backticks or its kind, and names the repair. Often only one spelling fits.
Nothing applies it. `check --fix` writes generated files only, and `design@check@check-fix-flag` says that no fix should alter the history that
`commits` judges. Contributors wrote scripts, amended and ran `commits` again, in a loop.

| Where | How many |
| --- | --- |
| Thaum, 1 November 2026 | 111, then 35, then 4 references in one message |
| Here, 2 and 3 November | 21 in one message. 41 in another, and 49 after it was reworded. |
| Here, 5 December | 11 in one message, by a regular expression |
| Here, 6 December | Two messages by hand, after an entry was removed and another replaced |

`klarch history reword` has since learned `--replace` and `--filter`, which edit the messages of several commits. The contributor still has to
type each replacement that the finding already names. We have not examined whether that is enough.

## Which repairs follow from the finding?

- A reference without backticks, or a bare id in backticks with one candidate, already names its target. Even then the sentence may be about
  another entry that had this id, as `design@check@backticked-bare-id` tells.
- A plain word that is an entry's id has two repairs, the citation or another name for the entry, per `design@check@an-id-used-as-a-plain-word-is-reported`. A tool would have
  to choose, which `design@check@safe-fix-definition` refuses.
- For a reference to a heading of a deleted plan, the author chooses between words and a design that took it over.

## Two shapes that were proposed

- `commits` writes the repaired message of the newest commit to a file for `git commit --amend -F`, and never amends by itself. The
  message is judged after its commit exists, as `design@check@one-command-judges-messages-after-the-commit` wants.
- A `--fix` rewrites a file that holds the message, where a finding names exactly one replacement.

Either would change what `design@check@check-fix-flag` says about `commits`. The question is the same for a document written by hand, where
`design@check@id-lints-write-no-fix` leaves the repair to the author. In November sessions applied such respellings to documents by script six times. A session also proposed that
`check --fix` turn the citation of a planned file into an ordinary path citation once the file exists. `design@model@planned-path-form` wants a person to look at the plan at that moment.
