---
kind: observation
---
# `commits` passes a message with no blank line after its subject

Git takes the whole first paragraph of a message as its subject. If the body follows with no blank line, `git log --format=%s`
prints both on one line. A commit whose message is the two lines "a subject" and "its body with no blank line." passes `klarch commits`,
and `git log -1 --format='[%s] [%b]'` prints `[a subject its body with no blank line.] []`. References in it are checked all the same.

A commit of the branch has to be named by its subject, per `design@check@branch-shas-are-refused`. Whoever cites such a commit by its
first line sends the reader to a subject that `git log --format=%s` does not show.

Should `commits` report it? That would ask for this shape in every message, although few are ever cited. `design@check@a-commit-message-is-a-document` says what is read of a message today.
