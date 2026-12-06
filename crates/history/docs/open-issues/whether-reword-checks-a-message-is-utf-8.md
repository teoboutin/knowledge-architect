---
kind: question
---
# Whether `reword` warns on, or refuses, a new message that is not valid UTF-8 under a UTF-8 header or none

## Summary

`klarch history reword` writes a new message byte for byte from a file, and checks it against no
encoding where the named commit carries a UTF-8 `encoding` header or none. The commit then asserts
UTF-8 for bytes that nothing checked, while `git commit` and `git commit-tree` warn on a message
that does not look like valid UTF-8. Whether `reword` warns, refuses, or writes such a message
silently is undecided.

## Details

### What

`reword` refuses a named commit whose `encoding` header names another encoding than UTF-8, per
`design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8`, since it cannot know the
encoding of a message file's bytes. Under a UTF-8 header or none, it writes the bytes as the file
gives them: `reword` reads the file with `std::fs::read` (`path@history@src/reword.rs`), its plan
checks the `encoding` header alone, and `git::check_message` checks for a NUL byte alone. It writes
the commit through `git hash-object`, which warns on nothing.

The question: under a UTF-8 header or none, does `reword` warn on a message that is not valid
UTF-8, as git's porcelain does, refuse it, or write it with no word?

`git help commit`, section DISCUSSION, point 1, read with git 2.53.0: "git commit and git
commit-tree issue a warning if the commit log message given to it does not look like a valid UTF-8
string". Reproduced with git 2.53.0, in a new empty directory: `git commit-tree` prints
`Warning: commit message did not conform to UTF-8.` and exits 0, and `git hash-object` writes the
same message with no warning, exit 0:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; T=$(git rev-parse HEAD^{tree})
printf 'caf\xe9\n' > ../m; git commit-tree $T -F ../m          # Warning: commit message did not conform to UTF-8.
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\ncaf\xe9\n' $T > ../o
git hash-object -t commit -w ../o                              # an id, no warning, exit 0
```

### Why it matters

The argument of `design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8` against
writing the message under another header, a commit that asserts an encoding nothing checked, holds
under a UTF-8 header too. A caller whose message file is in another encoding gets, with no word, a
commit whose message every reader decodes wrongly, where git's porcelain would have warned.

### What would close it

The question judged under `skill@knowledge-architect-design`: a check of the message against UTF-8
built in `reword`'s plan, as a warning or as a refusal with its exit code, with its tests; or the
silent write argued in the head against git's warning.
