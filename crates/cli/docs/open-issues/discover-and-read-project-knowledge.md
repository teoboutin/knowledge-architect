---
kind: question
---
# Do `list` and `show` have the right shape, and is `id` still needed?

The owner raised this on 20 December 2026. "I think we have accumulated two many direct subcommands of klarch", which
makes the help hard to navigate. They thought of two commands, `show` for the text and `list` for compact titles, and of moving
`anchors` and `issues` below them. On 25 December, before leaving us to work alone, they
included these shapes: "the design is not settled but there's not that many solution and any would be easy to check the output for me".

`list` has replaced both, per `design@query@list-finds-what-show-reads` and `design@query@where-each-component-keeps-its-records`.

## What the owner has yet to judge

These choices are ours. Show the output of a few real questions before a release announces it.

- The rows of a register begin with the citation, and issues stand under their kind.
- `klarch list` alone gives the number of entries of each register and no path that follows the common pattern.
- They described `list` as "titles, slugs and provenance". A row has no file and line. Its citation names the component, and
  `show` gives the place. Nobody weighed adding it.
- They wanted `list` and `show` to "take overall the same shapes of arguments". `show` takes `register@query@issue`, and `list`
  takes `issue --in query` and refuses that citation.
- The option is `--in`, while `partition` calls the same thing `--anchor`.

## What else might be consolidated

- `id` distinguishes an invalid spelling, a free identifier and one used in several places. The owner doubted that it is still
  useful. A search without a row cannot replace it, since `list` looks in one register.
- `show register@<component>@<register>` prints the outline with introductions and headings, so an inventory comes from
  either command. Watch whether people take the wrong one.
