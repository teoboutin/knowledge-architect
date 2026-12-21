---
kind: opportunity
---
# `show` on a register home in the directory shape still omits documents with no entries

`cargo klarch show register@<anchor>@<register>` on a home in the directory shape prints the
directory, the entries with source locations and the incoming references.
An entry inventory can still omit a document containing introductory
knowledge but no entries. It also leaves readers reconstructing area
titles and reading order from the files. Compare
`design@query@inventory-before-validation`.

## Context

Instance: C3 of the retrospective of the session that moved two design homes to the directory
shape, 2026-10-25: `cargo klarch show register@check@design` printed the directory path and the
references only. `design@model@register-home-reference` now describes the expanded output.

## Why it matters

Every text that asks a session to read a design home whole, by its register reference, reaches a
directory whose index the session must find itself, against
`goal@discover-and-use-project-knowledge`.

## Possible resolution

`show` on a home in the directory shape lists each subdocument with its title, with a test, and
`design@model@register-home-reference` states the output, through
design guidance since it adds to that head.
