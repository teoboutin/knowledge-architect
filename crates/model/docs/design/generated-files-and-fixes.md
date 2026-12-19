# Model design: Generated files

## Generated files

### A register's generated index is a banner, a count and one row per entry, with no summary and no date `##a-file-register-index-is-rows`

The generated `index.md` of a file-register instance, in order:

| line | content |
| --- | --- |
| 1 | `**Generated — do not edit.** \`<command> index\``, with the project's declared command, per `design@check@declared-command` |
| 2 | blank |
| 3 | `<n> entries`, over every entry of the instance, grouped or not, and `1 entry` where the instance holds one |
| then | the ungrouped entries' table, under no heading |
| then | per group, a blank line, `## <group>`, and that group's table |

A table's columns are the register's declared metadata keys, **ordered by name**, then `title`
holding the entry's level-one heading as a link to the file, relative to the index's own
directory. Rows sort by the first metadata key and then by id, or by id alone where the register
declares none. Groups sort by name, and the ungrouped entries come first.

**A `|` inside a cell is escaped as `\|`.** It is the one character of a title or of a metadata
value that would otherwise end the cell and shift every column right of it, turning a listing into
a table that says something else. Nothing else in a cell is rewritten.

**Rows only: no summary and no date.** A row changes on create, delete, retitle, regroup and a
metadata change, and on nothing else, so an index is regenerated rarely. A summary column would
restale it on every wording edit, and a date would break
`design@check@generated-files-are-pure` outright.

**A Directory register's index has the same bytes with one column before the title, `id`**: one
row per entry, its id, then its README's level-one title linking `<id>/README.md`, sorted by id. Its rows come from the
entries, which are anchors, so no file inside an entry is a row; the entry's own index lists those.

The plans index uses the same columns. Only a plan's README supplies a
row, regardless of how many nested documents or earlier versions it holds.

Which entries the rows of a file register, and of specs/, list is
`design@model@index-rows-from-walked-entries`. How an index on disk is compared with this shape is
`design@check@generated-text-compared-without-line-endings`: a change of the shape fails the check on every
committed index at once, and a listing cannot drift by a character, line endings apart, without being named.

**No line numbers either.** A `--lines` flag on thaum's interpretation index, a temporary copy
carrying each citation's line numbers, was refuted by a census over the file's whole history rather
than by argument: in thaum, `git log -p -- docs/rules/interpretations/index.md` matches no
line-numbered citing row, so the flag's output was never one of its commits. Every generated index
gates on data that does not move when unrelated prose shifts a line, and what the flag would have
bought is answered instead by filtering `cargo klarch model` on the rule number.

**Relies on:**

- `design@check@generated-files-are-pure`

### The index of a file register, and of specs/, takes its rows from the walked entries, not from the instance's declarations `##index-rows-from-walked-entries`

A group is the subdirectory an entry sits in, so an undeclared group still lists its entries and a
declared group holding none prints no heading; an entry whose id, title or metadata the shape check refuses is
still listed, under its basename and an empty cell. A listing that hid what the directory holds
because a declaration disagreed would be a listing that stops listing, and the declaration is
`check::registers`' to report.
