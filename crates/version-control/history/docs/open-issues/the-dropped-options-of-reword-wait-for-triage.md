---
kind: question
---
# Should `reword` be able to edit a message, not only replace it?

`reword` takes each new message whole, from a file. To change one word in ten
messages, an agent writes ten files.

The tool these commands were ported from, `tcfd history`, could also edit in place.
The owner agreed to leave that out "for this slice" and asked for this list. They added:
"I do think at least filter and replace would actually be useful to agents. The tcfd shape
of this command was designed specifically with agents in mind".

## What use shows

In December 2026, 157 of 275 `reword` calls also ran a script or a substitution in the
same command, and 68 printed the old message there first. So agents do edit, and build
the means each time. One such procedure added a blank line to every message, per
`issue@history@the-plan-of-a-reword-shows-subjects-alone`.

## The options

| Option | What it did |
| --- | --- |
| `--replace`, `--replace-re` | Replace a text or a pattern. Exactly one match is required, unless `--all` stands before it. |
| `--filter` | Run each message through a command |
| `--subject`, `--append` | Replace the first line, or add at the end |
| `-m` | Give the whole message on the command line, where the shell can change it |
| `--confined-to`, for `move-commits` and `squash-scattered` | Choose commits by the paths they touch |

They are in the directory tools/triocfd-cli/src/triocfd_cli/ of the triocfd repository.

## A separate question

A branch or a tag inside the range keeps the old commits. `tcfd` refused such a range without
`--allow-other-refs`. The owner ruled that refusal out here, per
`design@history@range-and-base`. The plan could still name such a ref, and it does not. A
branch started from the old commits brings them back when it is rebased.
