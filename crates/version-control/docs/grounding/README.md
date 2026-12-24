# How Git behaves

What we read or measured about Git, kept together because the library, the
history commands and the worktree pool each meet the same behaviour from
another side. The checker relies on some of it too.

Give the version of Git with each finding, and say whether you read it or
ran it. Three scripts in material/ run most of the measurements again in a new
directory. Each prints the version it used, so you can compare two of them.

- `grounding-area@version-control@calling-git` — What changes Git's answers from one caller to another
- `grounding-area@version-control@files-and-index` — How Git compares files with its index, and what it writes over
- `grounding-area@version-control@refs-and-collection` — How Git writes refs, and when it deletes what no ref reaches
- `grounding-area@version-control@worktrees` — What linked worktrees keep, copy and leave behind
- `grounding-area@version-control@commits-and-merges` — How Git stores, merges and replays commits
