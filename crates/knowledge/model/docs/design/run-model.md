# When a file cannot be read

The set of files is settled by `design@model@git-supplies-the-walk`. This area
covers what happens when one of them does not yield its text.

## What does a run say about a file it could not read? `subject:a-failed-parse-is-loud`

A contributor pastes a sentence from an old document. One dash arrives in a
Windows encoding, and the file is no longer valid UTF-8. A reader that skipped
the file would find no broken citation in it. The report would look the same as
for a sound document, and every definition in the file would be missing without
explanation.

### Keep the file in view and report the trouble

A file that cannot be read keeps its place in the model with an empty text and
the reason attached. The checker reports it in the second phase, before anyone
computes what cites what. The reasons are kept apart because they call for
different repairs.

| What went wrong | What the reader can do |
| --- | --- |
| The bytes are not UTF-8 | Convert the file |
| A comment in the Markdown is never closed | Close it, since it hides the text after it |
| The Rust source does not parse | Repair the source |
| The code nests more deeply than the reader follows | Simplify the code |
| Git lists the file and the working tree lacks it | Restore it or stage its deletion |
| A directory stands where a file was listed | Move or exclude the nested repository |
| The system refused to open it | Repair the permissions |

The depth limit is there because the reader descends the syntax tree by
recursion. Without a limit, one extreme file could exhaust the stack and end the
whole run without naming the file. An ordinary finding can name it.

### Do not guess at the text of a document

We could replace the invalid bytes and carry on. The rest of the document would
then be checked. It would also contain words nobody wrote, and an identifier
damaged by the replacement would be reported as a broken citation. Restoring
the encoding once is easier than explaining those findings.

### Files outside the walk answer a narrower question

An extension can ask whether a file we do not parse contains something it
shouldn't. Thaum, for example, checks that no configuration file states one of
its rule numbers, since nothing there would verify it. That question is about
ASCII characters, which survive the replacement of invalid bytes around them.
Such a file is therefore handed over with its text repaired. The project's own
handbook sources are the exception and must be UTF-8.

A file with a zero byte near its start is treated as binary, as Git does, and is
handed to nobody. The page size inside a PDF was once mistaken for a rule number.
A file that is missing or cannot be opened is still reported, because the
extension's answer would otherwise cover less than it appears to.

### Stop before the answer is used

An empty text is safe to hold only if whoever uses the model looks at the
trouble first. The checker and the commands that write generated files do. The
agreed direction is that every exploration of the record will rest on one
verdict from the model, as argued in
`design@knowledge@validity-for-exploration`.

#### Lookups can still answer past an unread file `tag:implementation-gap`

`show` can report that nothing refers to a subject when the only file that cites
it could not be read. Shown directly, that file appears empty. Some requests do
refuse, for example a register with an unreadable area, so a refusal in one
place says little about another. Run the checker before drawing a conclusion
from a lookup. The work is tracked in
`issue@knowledge@validate-record-for-exploration`.
