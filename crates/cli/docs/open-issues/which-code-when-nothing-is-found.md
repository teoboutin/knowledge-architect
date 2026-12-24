---
kind: question
---
# Which commands should still follow the rule for finding nothing?

`path@cli@README.md` states the rule, which the owner agreed to for three commands. The cases below are close to
it and were not put to them. Each keeps its old code until they decide, since the codes are promised to users. We know of no script
that was misled.

| Case | Code today | Why it is open |
| --- | ---: | --- |
| `issues <anchor>` and nothing else, for a component without issues | 1 | `show register@<anchor>@issue` lists the same collection and gives 0 |
| `partition <register> --anchor <anchor>` without entries there | 2 | The same collection again. The whole register gives 0. |
| `transcript list` without a filter, for a project without sessions | 1 | It lists everything, but leaves out sessions without a message from the owner, and a file may have been unreadable |
| `issues --kind` or `--group` with a name that does not exist | 1 | A typing mistake looks like an empty answer. `partition` refuses an unknown name with 2. |
| `history move-commits` when the commits already sit where they should go | 1 | It has nothing to do, and calls that a refusal |

## Leads

- Give 0 for the first two. A narrower collection is still a whole one. `partition --heading` with no match can stay at 2, since the
  heading may be misspelled.
- Leave `transcript list` at 1 until `issue@transcript@an-unreadable-store-leaves-a-success-exit` is settled. A 0 would hide that a part of the
  history could not be read.
- Let `issues` refuse an unknown kind or group with 2 and name those that exist.
- Give 0 for `move-commits`. A script that brings a branch up to date must today first ask whether it already is.

`history reword` also gives 1 when the new message equals the old one. We would keep that. Three scripted rewords once changed nothing
and nobody was told, per `design@history@changing-past-commits`.
