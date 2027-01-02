---
kind: opportunity
---
# No command renames an entry or a component, or moves entries between components

A session that renames something rewrites every citation with `git mv`, `sed` or a script. `check` finds the citations that no longer
resolve. It cannot find what the script changed by mistake.

## What went wrong

About ten sessions did this, here and in another project, between November and December 2026.

| Case | What happened |
| --- | --- |
| A component renamed and its directory moved | The first expression "rewrote too much, and it broke one code line". `check` saw neither 33 paths written without a citation nor the names in prose. |
| One goal renamed over 11 files | The script also changed a quotation and an argument in a plan. |
| Subjects of the Git tools merged in this migration | A script redirected 27 files. Everything resolved, and six citations supported something the new text does not say. |

## What a command could do

It could rewrite each citation that the model recognises, move the entries, and list what it leaves to a person. That includes quotations, names in prose, paths
without a citation, and files outside the scan. Moving a document changes only the anchor in a citation, per `design@model@an-entity-belongs-to-its-anchor`.

A smaller step would help after any rename. `show` with a name that is gone says only that it resolves to nothing. It could list who still cites that name, the places that no check reads included. Today one has to run it before the rename to see those.

The last of the cases above shows the limit of a command. Print the passages that cite a merged or changed subject, so that someone reads whether the argument still holds. See
`principle@preserve-opportunities-for-judgement`.
