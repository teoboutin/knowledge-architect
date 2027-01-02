# knowledge-architect-transcript

List, show and search recorded sessions. The Claude Code and Codex readers decode local
files into ordered events. The queries keep source locations, distinguish
calls from results and report gaps in what the reader could recover.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `transcript`, and never names this crate; its usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-transcript>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@built-for-rust-projects-developed-by-agents` for the
conditions of the development workflow.

## What a program does with it

Call `transcript` with a `Project`, a verb, `List`, `Show` or `Search`, and the `Environment` that holds the variables it uses. The `Project` holds the directory and says what makes
it a project: a manifest, a Git work tree, or neither. The function prints nothing and returns an `Answer`, and the module `render`
prints that and gives the exit code. It reads the sessions that Claude Code and Codex stored for the project and, in Git, its main checkout and its live worktrees. Under `Show` with `redact` set, it also reads the home directory,
the user name and the hostname of the machine, and the user-level file `redact.toml`, and it returns an error where the
home directory is unset, the file's location cannot be found, or the file cannot be read or is refused; the documentation
of `ShowOptions::redact` says what it reads and what it replaces.

Why it is shaped this way is `register@transcript@design`.
