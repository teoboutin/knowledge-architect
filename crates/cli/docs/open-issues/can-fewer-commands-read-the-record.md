---
kind: question
---
# Can the commands that read the record be fewer still?

The owner thought in December 2026 that we have "accumulated two many direct subcommands of klarch", which makes the help hard to
navigate. `list` has since replaced `issues` and `anchors`, per `design@query@list-finds-what-show-reads`, and `search` was added, per `design@query@search-finds-a-phrase`. Two
questions are left.

- `id` distinguishes an invalid spelling, a free identifier and one used in several places. The owner doubted that it is still
  useful. A search without a row cannot replace it, since `list` looks in one register.
- `show register@<component>@<register>` prints the outline with introductions and headings, so an inventory comes from
  either command. Watch whether people take the wrong one.
