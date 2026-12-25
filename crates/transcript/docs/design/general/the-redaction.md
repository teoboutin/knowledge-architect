# The redaction

A project may keep a design discussion beside the work it led to, and this repository is public.
`transcript show --redact` takes private data of the machine out of the text first.

## What does `show --redact` remove, and what must a reader still look for? `subject:show-redacts-private-data`

Before the option existed, sessions cleaned transcripts by hand. The first one we committed had 100 paths under the
owner's home directory. The owner "did not really like" to see such paths in public files, "but not to the point
of requiring approval from me", and asked for an option that removes them.

### It saves work and guarantees nothing

In December 2026 the owner found that we were taking privacy "too seriously". "I think a bit of redaction is useful,
and screening for private data is too, but it should not be a primary question of our design I believe." We know of no
harm that a committed transcript has done. Repair what leaks in ordinary use. An unusual case rarely
deserves more code.

### What is replaced

| In the text | Becomes | Why |
| --- | --- | --- |
| A path of the project, in any of its live checkouts | `<project>` | |
| The home directory | `~` | The rest of the path still says which file was meant. |
| Another user's home | `<home>` | |
| The local user name, as a part of a path | `<user>` | A contributor "might use a pseudonym", in the owner's words. In prose the name can be a common word, so it stays. |
| An e-mail address | `<email>` | |
| The hostname, as a whole word | `<host>` | |
| A term the user listed | `<redacted>` | See `design@transcript@user-level-redaction-file`. |

The owner asked for paths, for the user name and hostname "if possible", and for a list of terms. Agents proposed the
rest. Seventeen lines of counts survive from transcripts committed up to December 2026. In all of them only the first two
rows had replaced anything. Most saved discussions kept no such line, so we do not know about those.

The owner sees no need to hide what a GitHub login or its address already shows, "Since they endup in the git repo in
any case". We replace every address because the tool cannot tell which is public. Some things
that only look like one go too, such as the address of a Git remote, `icon@2x.png` or the web route `/home/dashboard`.

### What stays, most of all with `--tools`

- **Names of people**, and the local user name outside a path. The output of `git log` and `ls -l` is full of them.
- **Names of clients and other projects**, as in `~/dev/acme`.
- **Tokens and keys.** The owner is "not worried about things like a secret token/key being leaked that way, mostly
  because such a token being in a transcript means it already got leaked". A short list of token shapes would also look like
  full protection.
- **IP addresses.** Nobody weighed them.
- **Commit ids.** They "identify nothing of importance".
- **Session identifiers.** A review of the option judged that they are not private. We know of nothing they open
  without the files on the machine. A session in a consumer project still replaced 63 of them by hand. Nobody has
  asked the owner.
- **Unusual spellings**, such as `%2Fhome%2Falice`, `_/home/alice_` or the encoded path of another user.

### The last line says what nobody looked for

The counts let a reader notice a wrong replacement, for instance on a machine named `laptop`. They were
easy to misread. `email 0` looks like a promise that there was no address. So the output ends with what was not
looked for, and says when no term is listed.

### `list` and `search` do not redact

Only the output of `show` is meant to be kept. Reconsider if someone wants to publish the others.

## How does a user hide a name that the tool cannot know? `subject:user-level-redaction-file`

They list it in `redact.toml`, which `path@cli@README.md` describes. The owner asked for a "user/project level manifest which is not
committed in projects". We know of nobody who has one yet. The owner's machine had none in
November and December 2026.

### One file for each user

A file inside the project would have to be ignored by Git, and an ignored file does not reach a new worktree. A session there would
print the terms. An option on the command line would need the session to know them. One file for all projects
has a cost too. A term of one project is also replaced in the others.
`issue@transcript@a-project-level-redaction-file-beside-the-user-level-one` keeps the other half of the owner's idea.

On Linux and macOS its place follows `grounding@transcript@configuration-root`. A relative `XDG_CONFIG_HOME` is ignored, so a
project cannot supply the file.

### A term is plain text, in any case

`C++` means those three characters. Spaces around a term are dropped. `acme corp` finds neither `acme-corp`
nor `AcmeCorp`, so the shortest distinctive word works best. A very short one cuts other words. `cat`
turns `concatenate` into `con<redacted>enate`. If terms overlap, as `acme` and `acme corp` do, all they cover is replaced.

A path as a term, such as `~/clients/acme`, is also found in the directory names that Claude Code makes from paths.

### All other paths, if the user wants

The owner first thought of every path outside the project, and added "Depending on the user setup they might want to
redact them". It is therefore a choice, and off by default. Other paths often help a reader. With
`paths-outside-project = true`, a path that begins with `/`, `~/` or a drive is replaced whole, also in `PATH=/opt/acme`,
in a list and in `file:///opt/acme`. Some of it can still be printed.

- A single component stays, since `/clear` is a command.
- A relative path stays, such as `../acme`.
- A path with a space in it is cut there and its end is printed.

Someone who hides an employer's directory should list its name as a term too.

### A mistake in the file stops the run

`term = ["acme"]` used to print a warning, and then a text with `acme` in it. If the term itself was written as a key, the
warning printed it. An unknown key is now refused before anything is printed, like a file that cannot be read. The message quotes nothing
from the file.

The owner had accepted the warning in November 2026. The reason was that a key added for a newer version should not stop a project
still on an older one. No key has been added since. If we add one, such a project will refuse the file until it
updates. On 24 December 2026 the owner was told of the reversal and agreed (Q1523).

We cannot notice two names in one string, or a file in the wrong place. `terms 0` and the last line are the only signs.

- `relies-on` `grounding@transcript@configuration-root`

## What can make a replacement miss? `subject:what-makes-a-replacement-miss`

Read this before changing a pattern, their order, or a place that prints. Each case below once let
something through or replaced too much, on a machine, in CI or in a trial.

### An earlier replacement breaks a later match

With the hostname replaced first, `jane.doe@box.example.net` became `jane.doe@<host>.example.net`, which is no
address any more. The hostname therefore comes last. A term such as `/home/alice/clients/acme` never matched, because the home was
already `~`. We now find out which replacement would touch a term, and look for the term just before it.

### A path begins or ends elsewhere than expected

`/home/alicex` is not in `/home/alice`, and `/mnt/backup/home/alice` is not the home. With a home of `/root`, the option
`--root` became `-~`. So the characters on both sides have to be ones that cannot belong to a name. That must still allow
`PATH=/home/bob/bin`, `file:///home/bob`, `-I/home/bob` and the second home in `/home/bob:/home/carol`. A full stop can end a sentence or belong to `/home/alice.bak`, so what follows it decides.

### Escapes hide what they stand for

A tool's input is printed as JSON. A new line in a command is then a backslash and an `n`, which seems to begin the
name before `/home`. In 15 real sessions, 48 of the 65 user names left in a home path followed such an escape. Windows
doubles the trouble, since each backslash of a path is written twice. An error message that quoted a path with `{:?}`
failed in the same way.

- Redact a value before you serialise or quote it.
- For text that arrives serialised, we read each quoted string that holds an escape, redact what it means and write it back.
  This also covers JSON in a tool's result. A string that is cut short, or has escapes JSON does not know, is taken as it stands. Only
  `\n`, `\r` and `\t` are recognised there.

### One directory has several names

A home or a checkout can be reached through a link. On macOS, Git reports a temporary checkout under its resolved path
while Codex recorded the other. Claude Code names a directory after the project's path with `-` for each `/`. For a session in a scratchpad that name has the home in its
middle, as in `-tmp-claude-1000--home-alice-dev-acme`. In 12 real sessions the user name was left that way 95 times.
We derive these names from the checkouts we know. We never follow a path found in the transcript, since recorded text should not decide which files we open. The
same failure appeared on Windows in December 2026, and its exact cause was not established.

### A place that prints forgets to redact

What `show` prints goes through one type in `path@transcript@src/render.rs`, which redacts it. Text added to the output past its
methods would not be redacted. A test puts the home directory
everywhere it can appear and looks for it in the whole output. Errors are redacted too, because a caller may save both streams.

### A citation looks like an address

`path@model@README.md` ends like one. We once spared every run of characters with two `@`, which also spared
`a@x.org,b@y.org` and compact JSON. Now an address is spared only right after a word and an `@`.
