# knowledge-architect-transcript

List, show and search recorded sessions. The Claude Code and Codex readers decode local
files into ordered events. The queries keep source locations, distinguish
calls from results and report gaps in what the reader could recover.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `transcript`, and never names this crate; its usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-transcript>.

## Who it serves

knowledge-architect serves one kind of project, a target project, which holds all of these, per
`goal@serves-one-kind-of-project`:

- the code it builds and ships is Rust, built by Cargo, apart from the code in another language that a platform it is built for requires;
- AI agents drive its development: its code, its documents, its entries and its reviews;
- its main branch has a linear history, with no merge commit;
- its owner has decided to use knowledge-architect;
- it takes knowledge-architect from a version knowledge-architect publishes, unless it is
  knowledge-architect's own repository.

It asks more of a target project than these conditions: among what it asks, the project is a git
repository, and its agents run under the `claude` harness. Nothing is guaranteed outside these
conditions, or where an ask is not followed.

## What a program does with it

Call `transcript` with the project's root and a verb, `List`, `Show` or `Search`. It prints as it works and returns its exit
code. It reads the directory of Claude Code's transcripts, and from a linked worktree it also reads the sessions of the same
path in the main checkout. Under `Show` with `redact` set, it also reads, before it prints anything, the home directory,
the user name and the hostname of the machine, and the user-level file `redact.toml`, and it returns an error where the
home directory is unset, the file's location cannot be found, or the file cannot be read or is refused; the documentation
of `ShowOptions::redact` says what it reads and what it replaces.

Why it is shaped this way is `register@transcript@design`.

## Internal review extraction

`review_evidence` in `path@transcript@src/command/review.rs` returns one
result per requested source. Use exact listed handles, confirm the opening
words and preserve both returned line bounds for replay. Read all gaps.
Check linked sessions separately. The JSON lines for messages and tools
share the source coordinates and labels of the command. Tool contents are
excluded from serialization and belong in local scratch. Inspect sensitive
material before sharing any excerpt.
