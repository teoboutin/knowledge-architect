%% See `design@methodology@one-commit-for-the-records`. The owner wants the shape and the tools here, and no
%% sequence of commands, since no sequence fits every branch.
### Focused commits for the code, one commit for the records

| Commits | What goes in |
| --- | --- |
| The code | Each commit holds one change that a reader can follow by itself, with its tests and comments. A refactor stays apart from the change it enables, and so does a move. It can help to divide by the parts of the project that have a responsibility of their own. |
| The records, last | One commit with the final text of designs, grounding, issues, guides and changelogs, and with the pages generated from them. |

Someone who searches the history later, often an agent, takes the text of an old commit for valid. Gathered in one commit,
the records show their final text and no version that a review corrected. That commit is large, so its message can say little about each
line. Keep the reasons for the present state in the designs themselves, and tell in the message which judgements changed and why.

A commit of code can cite a design that arrives with the records. Prefer commits that build, unless that would blur
the division.

This is a default and not worth much effort. If the branch already reads well, or the rewrite meets conflicts,
leave it as it is. No reviewer needs to ask for it.

It is easier if you commit code and records separately while you work. Then only the commits of records have to be gathered, once,
after the last review and before you integrate or open a pull request. How to do that depends on the branch. The tools below can help.
