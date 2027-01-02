# The shell an agent's commands run in, and what they leave behind

Observed with the Bash tool of Claude Code 2.1.354 on Linux, on 23 December
2026, unless a passage says otherwise. We have not tried Codex. For what the
operating system does with processes, see
`grounding-area@knowledge-architect@process-supervision`.

## `set -e` has no effect and standard input can stay open `subject:bash-tool-shell`

### Bash ignores `set -e` in part of an `&&` list

The tool passes a command to Bash as `eval '…'` followed by `&& pwd …`, which
records the directory. Bash ignores `set -e` in every part of such a list
except the last. A subshell inherits that.

| Command | After a failure in the middle |
| --- | --- |
| `set -e; false; echo survived` | Carries on |
| `(set -e; false; echo survived)` | Carries on |
| `bash -c 'set -e; false; echo survived'` | Stops |
| `false \|\| exit 1; echo survived` | Stops |

A script file run by its own `bash` stops too. In
`grounding@harnesses@failed-directory-changes` a reviewer wrote in a live
checkout after `set -eu` and a failed `cd`.

### A command that reads standard input can wait until its time limit

The tool normally gives a command an empty standard input, so a stray `cat`
returns at once. A redirection or a heredoc anywhere in the command changes
this. After `true < /dev/null; cat`, the `cat` waited.

On 5 December 2026 an agent's stray `cat >> /dev/null` waited 53 minutes, until
the owner asked whether the agent was stuck. The version was not recorded.
Today a command is stopped after two minutes by default and ten at most, or
thirty minutes in the background. Give a command that might read its input
`< /dev/null` explicitly.

### `SHELLOPTS=pipefail` in front of a command does nothing

Bash refuses to assign the variable, prints “readonly variable” and runs the
command without the option. It works when the shell inherits it from its
environment, as setup arranges.

## Commands can outlive the agent that started them `subject:commands-outliving-an-agent`

### Killing the harness does not reach them

Every call to the Bash tool runs in a session and process group of its own.
A background command wrote its file twenty seconds after its call had
returned. With 2.1.347, killing the process group of the harness left a
command able to write later. A stand-in for a worker once printed its final
reply, exited with success and left a child that was about to write.

So neither a final reply, a clean exit nor `timeout claude -p …` shows that a
checkout is free. See `design@methodology@a-report-does-not-prove-the-worker-stopped` for what
this has cost.

### Finding what is left

- `grounding@knowledge-architect@termination-evidence` gives a command that
  lists the processes working in a directory.
- Commands inherit `CLAUDE_CODE_SESSION_ID`. Looking for it in
  /proc/PID/environ also found a child that had left its process group.
  The main session and all its agents share one value.

## An environment variable names the session and not the agent `subject:session-identity`

### What a command can read

| Variable | What it names |
| --- | --- |
| `CLAUDE_CODE_SESSION_ID` | The main session, with the same value in its agents. Observed on 2.1.347 and 2.1.354. |
| `CODEX_THREAD_ID` | The session. We do not know what a native child sees. |
| `CODEX_TOOL_CALL_ID` | One shell call, which can run many commands. It matched the transcript in 15 of 15 cases on 0.177.4. |

A tool that attributes work by such a variable credits an agent's work to
its main session.

### One harness started from another carries both

A `claude -p` started from a Codex shell inherits the Codex variables. We
recorded our own commands for five days in December 2026. Of 2,173, 243 carried
the identity of both, and 238 of these came from such launches. A tool that
looks for “the current session” cannot choose between them.

Inherited variables can change the output too, as
`grounding@harnesses@headless-output` describes.
