# Relying on programs we do not control

## Keep evidence about a harness where the next change can find it `subject:evidence-about-a-harness`

Claude Code and Codex change every few days, their documentation is
incomplete, and most of what we rely on took a trial to establish. The
people who need it work on unrelated parts, such as the transcript reader,
the worktree pool or setup.

### Two removals show how it gets lost

In December 2026 we deleted the crate that installed agent skills. Its trials
of Claude Code worktrees left with it, and two designs pointed to an unnamed
investigation. A second page, on which instruction files reach a session,
disappeared without anyone noticing. Days later its answer mattered again.

When we then removed our own launcher, five readers looked through it for
such knowledge first, at the owner's request. Most of what they found was in
comments, tests, commit messages and retired plans. A finding filed with the
code that uses it leaves with that code. This component therefore outlives
any program of ours.

### What makes a finding usable later

- **Name the version, the date and how you know.** A vendor's page, a trial with
  a real model and a probe against a scripted server support different
  claims.
- **Say what you did not try.** A reader on the other harness will assume that
  it holds there too.
- **Distinguish what our own code assumed.** Our launcher treated every error
  row of Codex as fatal. Nothing showed that it was.
- **Correct a finding in place** when a later trial contradicts it, and look at
  who relies on it.

### Working with either harness

- Recheck the installed options and the vendor's conditions before changing
  how something launches a harness.
- Reading a transcript must never require signing in or permission to launch.
- Never use another provider because a model or an account is unavailable. A
  client's default says nothing about the exact model.
- Keep real sessions, credentials and raw streams out of test fixtures.
