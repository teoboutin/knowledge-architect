---
kind: defect
---
# `squash-scattered` can write a message in another encoding than its commit's header says

`klarch history squash-scattered` checks the gathered commit's message only for being empty and for
a NUL byte. It can write bytes that are not UTF-8 in a commit that says UTF-8, or join messages of
two encodings under one header, with no word in either case. `klarch history reword` refuses the
like, per `design@history@reword-refuses-a-message-that-is-not-utf-8` and
`design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8`.

## Observed

Each case was run with `--apply`, with git 2.53.0, and exited 0 with the commit written.

| Case | What was written |
| --- | --- |
| `--message-file` naming a file that holds `caf\xe9`, the anchor with no `encoding` header | the byte `e9` under no header, which readers take as UTF-8 |
| no message option, an anchor with `encoding ISO-8859-1` and the message `caf\xe9`, gathered with a commit whose message is `thé` in UTF-8 | both messages joined under `encoding ISO-8859-1`; `git log --encoding=UTF-8` prints the second as `thÃ©` |
| `--fixups`, a target with `encoding ISO-8859-1` and the message `cafe`, folded with a `squash!` commit with no header whose body is `thé` in UTF-8 | the body joined under `encoding ISO-8859-1`, printed as `thÃ©` |

An `amend!` commit's body goes under its target's header too. That case was not run.

## Expected

A gathered or folded commit whose message can be read under its own header, or a refusal of the
plan, exit 1.

## What a repair has to settle

- A message file is the case `reword` settles: the same two refusals would serve, the header being
  the anchor's.
- Joined messages come from commits, each with a header of its own. Comparing the headers of the
  commits joined would find the second case. A refusal there stops a gather whose messages the
  caller did not write; `--message-file` with a UTF-8 message is no way out under an anchor with
  another header, where another `--anchor` may be.
- `--keep-anchor-message` keeps the anchor's bytes under the anchor's header, so it adds no
  mismatch.

The code is `gather` and `fixups` of `path@history@src/squash_scattered.rs`.
