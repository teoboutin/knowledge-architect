# history

The commands that rewrite a branch's history and answer queries over it, the logic of `klarch history`. What it does for a
user is `path@history@README.md`; why it is shaped this way is `register@history@design`.

**This crate depends on `git` alone among the workspace's crates, and asks git through it alone**: every question and every
write is a function of `knowledge-architect-git`, never a `Command::new("git")` here, per
`design@history@history-depends-on-git-alone` and `principle@an-operation-in-git-s-terms-is-the-library-s`. A question git does not answer yet is added to `git`, in the module
of its domain.

**`path@history@src/output.rs` is a copy of the writer**, per
`design@knowledge-architect@a-copy-of-the-writer-per-crate`: every write to stdout goes through it, and a closed stdout ends
the command with exit 2, per `principle@exit-code-ladder`, which `path@testing@tests/history.rs` tests through the binary.

**A failed git is an `Err`, exit 2, never an empty answer**, per `design@history@history-reads-a-failed-git-as-exit-2`: an
empty listing would read as a range that adds nothing.

**`run` refuses `GIT_INDEX_FILE` before any command runs git**, for every command, per
`design@history@every-command-refuses-the-index-file-variable-at-the-entry`: a command added later is refused there with the others.
