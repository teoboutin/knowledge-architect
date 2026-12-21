---
kind: defect
---
# An unreadable source can make a partial reference list look complete

A contributor examining the impact of retiring a subject may miss a
caller even when the caller uses the correct citation. The argument
in `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
assumes that every answer from `show` survives missing inputs. Compare
`design@query@reverse-lookup`. A readable hierarchy can supply all
declared applications while other references are missing.

In a temporary project, put one checked citation to a design subject
in notes.md at the root. Confirm that `show` on the subject lists
notes.md. Append an invalid UTF-8 byte to notes.md. The checker
reports the file. The same lookup exits successfully and says
“referenced by nothing”. With another readable file citing the subject,
it lists only that second site without signalling the gap.

Looking up notes.md itself by its path prints an empty body. The model
retains the read problem alongside an empty string. The path lookup
prints the string as though the file had been read.

The owner expects contributors to use checker diagnostics and ordinary
file inspection to repair broken structure. Withhold an unreliable
lookup. Check both the lookup of a file and its effect on the answers
about other files.
