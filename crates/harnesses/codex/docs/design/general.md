# Local workers

## Start a separate turn for every assignment `subject:independent-exec`

Run [Codex in non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode)
with a prompt on stdin, the `workspace-write` sandbox and JSON events. Leave
credentials with the installed client per `design@harnesses@adapter-boundary`.
Disable user configuration and automatic project instructions to avoid
inheriting the operator's assignment. The scratch directory may be outside
a repository. Keep the thread available to history queries. Only an explicit continuation
uses `exec resume` with its thread id. Supply the new scratch directory via
`-C` as well as setting the process directory. A resumed client can otherwise
reuse the old root after the checkout has changed hands. In a two-turn probe
with Codex CLI 0.179.0 the resumed thread returned a random key supplied only
on the first turn and reported the second directory from `pwd`.

A local probe with Codex CLI 0.177.4 read a random marker and returned
the expected object. The fixture's project instruction marker was absent
from the stored thread. Progress appeared as a separate assistant message.
Record commentary separately. Deliver the final text when it arrives.
A later failure or conflicting thread adds a diagnostic without erasing
that text. Confirm the handle on the matching thread start.

Start in scratch under `design@agents@worker-request` and add the checkout,
and a target outside it, with `--add-dir`. The sandbox then lets shell
commands and edits write scratch, the checkout and its target. Shell
commands inherit the assigned Cargo target. The sandbox
disables network access, so a build needs its dependencies available
offline. It keeps `.git` paths read-only and leaves a linked checkout's
private Git directory outside the writable set, so staging and commits
in the checkout can fail. Use a repository in scratch for those
experiments. Never add the whole Git directory to the writable set. A
restriction that blocks ordinary investigation is reported through the
launch diagnostic or a worker gap and reopens this decision, never a
silent switch to a weaker sandbox. The flag names are those of
codex-cli 0.179.0's help. The opt-in live test reads a checkout file and
writes a copy there while instruction markers sit in scratch and the
checkout.
A broken stream can still identify a session worth investigating. Keep
cache observations optional. Use the supervisor in
`design@agents@cli-supervision` for stopping and exit evidence and apply
`design@agents@worker-response` before using any reply.

- `relies-on` `design@harnesses@adapter-boundary`
- `relies-on` `design@agents@worker-request`
- `relies-on` `design@agents@cli-supervision`
- `relies-on` `design@agents@worker-response`
