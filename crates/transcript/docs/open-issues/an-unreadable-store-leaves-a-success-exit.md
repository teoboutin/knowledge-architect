---
kind: question
---
# Should `transcript` succeed when part of the history cannot be read?

If a file or the whole history of one harness cannot be read, the header names it with the reason and the command answers from the
rest. It exits 0 when it found something and 1 when it did not. A script that checks only the exit code takes a part for all.
A reviewer met this under a memory limit.

Someone who uses one harness should still get an answer when the other's directory is damaged. A result of 1 is the more
doubtful one, since the words could be in the file that failed. See `design@cli@exit-code-ladder`.
