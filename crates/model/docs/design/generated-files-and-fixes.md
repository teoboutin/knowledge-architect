# Model design: Generated files

## Generated files `group:generated-files`

### Register inventories on demand `##a-file-register-index-is-rows`

#### The cost of a second copy

A contributor looking for an existing issue needs to see the titles,
groups and declared metadata together. A directory listing gives only
filenames. We used to commit a generated table so a reader could browse
those details without running the tool.

That made unrelated work edit the same file. In the hundred commits
ending at “Limit automatic warning comparison to revisions with matching
pins”, 18 changed at least one issue or plan listing outside fixtures and
archived material. That counts edits. A separate replay test demonstrated
conflicts when reordering two changes to the same issue register.

#### Discovery without a committed table

Derive the inventory on demand from the model. Include paths and titles,
each declared metadata field, and the identifier for a plan or directory
entry. A plan's own README supplies its row regardless of how much
supporting material sits under it. A reader browsing without the tool
can still open the files directly.

#### Retiring the old paths

Reserve index.md at the root of each such register. Otherwise yesterday's
listing can become today's issue. Keep these paths outside the walk and
outside the set of writable generated files. Derive them from the declared
instances so an archived file of the same name stays ordinary material.

The migration command removes clean committed listings on request. Git
retains those contents even when the listing is stale. Comparing against
a reconstructed table would require maintaining a second implementation
of yesterday's format and would strand stale listings. Leave local changes
and files whose status Git hides for inspection.

### Inventory rows follow the entries on disk `##index-rows-from-walked-entries`

A group is the subdirectory an entry sits in, so an undeclared group still lists its entries and a
declared group holding none prints no heading; an entry whose id, title or metadata the shape check refuses is
still listed, under its basename and an empty cell. A listing that hid what the directory holds
because a declaration disagreed would be a listing that stops listing, and the declaration is
`check::registers`' to report.
