---
kind: question
---
# Do agents need the other options that `tcfd` had for editing messages?

The history commands were ported from `tcfd history`. The owner agreed to leave its editing
options out "for this slice" and asked for a list of them. Of these, `reword` has since gained
`--replace` and `--filter`, the two they called useful to agents, per
`design@history@reword-takes-a-file-a-filter-or-a-replacement`. Nobody has asked for the others.

| Option | What it did | Today |
| --- | --- | --- |
| `--replace-re` | Replace a pattern | A filter, such as `sed` |
| `--all`, after `--replace` | Replace every match | A filter |
| `--subject` | Replace the first line | A filter |
| `--append` | Add a paragraph, before the trailers if there are any | A filter, which has to find the trailers itself |
| `-m` | Give the whole message on the command line, where the shell can change it | A file |
| Ranges of commits, where `--replace` skips a message without the text | Edit without looking up the commits first | Name each commit |
| `--confined-to`, for `move-commits` and `squash-scattered` | Choose commits by the paths they touch | Name each commit |

They are in the directory tools/triocfd-cli/src/triocfd_cli/ of the triocfd repository.

## Leads

- Look at which filters agents write. If many of them do the same thing, that option is worth
  having. If none come up, close this.
