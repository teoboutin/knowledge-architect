# Changelog of knowledge-architect-transcript

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: `ShowOptions` gains the public field `conversation`.
  A program that builds it by a literal adds `conversation: false` for
  the run it made before.

- Migration, major: `ListOptions` gains the public fields `before`,
  `limit` and `agent_runs`. A program that builds it by a literal adds
  `before: None`, `limit: None` and `agent_runs: true` to print every session.

- New features, minor: `ShowOptions::session` also takes `<session>/<agent>`, one agent of a session.

## 0.11.0

- Migration, major: `ShowOptions` gains the public fields `to` and `redact`, so a program that
  builds it by a literal adds them, `to: None` and `redact: false` for the run it made before.
- New features, minor: `ShowTo`, the end of `transcript show`, after the first line the owner typed
  that holds a text or after a line number, as `ShowOptions::to`; and the redaction of
  `ShowOptions::redact`, which replaces the machine's private data in everything `show` prints, by
  rows read from the project's roots, the home directory, the user name, the hostname, the e-mail
  addresses and the user-level file `redact.toml`, and prints the counts of the replacements last.
  The file sits under `$XDG_CONFIG_HOME/knowledge-architect` where that variable holds an absolute
  path, else under `~/.config/knowledge-architect`, and under `%APPDATA%\knowledge-architect` on
  Windows; a home directory or an `APPDATA` unset or empty, and a file that cannot be read or is
  refused, are an error before anything is printed.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- New features, minor: the package `knowledge-architect-transcript` holds the reader of Claude Code's session transcripts and the
  logic of `transcript`, as a typed function that takes the project's root, and the rules on its date and its pattern,
  `check_since` and `check_pattern`, which a declaration calls while parsing.
