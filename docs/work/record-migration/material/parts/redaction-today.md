# What `transcript show --redact` protects today, and what can still leak

Question: someone wants to commit part of a session to a public repository. What does
`cargo klarch transcript show --redact` protect them from today, and what could still leak
without them noticing?

Revision 767ec17aa, klarch 0.12.0 built in slot 6, Linux. The repository is public.
Code: crates/transcript/src/redact.rs (rows in `text`, l.450) and command.rs (print sites).
Scripts beside this file. `trial.py` and `trial2.py` build transcripts for an invented user `jdoe`
(outputs `trial.out`, `trial2.out`). `scan.py`, `shapes.py`, `over.py` count leftovers in real sessions and
print no text. `arch.py` did the same for archives extracted from Git (copies since removed). `mut.py` runs the mutations.

## Answer

For the documented use (`--conversation --full --redact`), it removes the machine paths well. In 40
recent Claude sessions and 1 Codex session of this project (6.8 MB), 406 checkout and 337 home replacements were made, and
my patterns found no remaining home path, local user name, hostname or token. What was left was the owner's
surname, 259 of 260 times in the repository's GitHub address, and 7 checker citations shaped like an address.

With `--tools` it does not hold. The same scan of 15 Claude sessions and 1 Codex session found
thousands of names and some paths. Three causes matter most:

1. A tool call's input is printed as JSON text, and the bounds of the rows do not understand it.
2. Personal names and the bare user name are outside every row unless listed as terms. Nothing reminds
   the user to list them, and this machine has no `redact.toml`.
3. A mistake in `redact.toml` can turn the terms off with exit 0.

The closing count shows what was replaced. It cannot show what was missed, so `terms 0` or `email 0` reads as "none
there" when it may mean "not matched".

## Protected (observed)

- Home, checkout, live linked worktrees: plain, after `=`, `:`, `(`, quotes, `file:///`, and the encoded
  directory name after `/`. Also in `--json`, subagent titles, refusal messages and errors.
- Other users' homes, when followed by a separator.
- A lone address, Unicode included. The hostname as a word in its exact case, and its first label.
- Listed terms, any case, Unicode folded, as literal text.
- Attachments: file attachments and their names are not printed at all. An image is dropped, only the text
  `[Image #1]` stays. A Codex message holding an image is dropped whole and reported in the header.
- Setup errors do not quote the terms or the file's location.

## Defects, most consequential first

**1. Paths and addresses in tool calls escape (`--tools`).** The Claude reader prints the input with
`Value::to_string` (reader/claude.rs l.567). A newline becomes the two characters `\n`, and the `n`
counts as continuing a path segment. Reproduce with `trial2.py`, "claude tools text", L2 and L4:

| in a call's input | printed |
| --- | --- |
| newline, `/home/bob/z` | `\n/home/bob/z`, name leaks |
| newline, checkout path | the whole checkout path. In the trial it lay under a home that was not `HOME`, so that home's user name leaked too |
| newline, `/home/jdoe/bin` | `\n/home/<user>/bin`. Rescued by the user row. If `USER` differs from the home's directory name, it leaks whole |
| `C:\Users\bob\b` | `C:\\Users\\bob\\b`, leaks |
| `a@x.org b@y.org`, newline, more, another `@` later | the second address leaks |

The same input as a tool *result* is replaced correctly. Codex has it for function calls, JSON outputs and MCP calls,
since those carry JSON text too. Command results are correct. In the 15 real Claude sessions, 48 of
65 leftover `/home/<user>` followed an escape, and 26 of the 65 exposed the checkout's place under the home.
`emit_value` redacts before serialising for exactly this reason, but this text was serialised earlier, in the reader.

**2. Two addresses with no space between them both leak.** `a@x.org,b@y.org`, `<a@x.org>;<b@y.org>` and
`{"a":"x@y.org","b":"z@w.org"}` print unchanged. The exception for citations (`path@x@y`) applies
to any run of non-space characters with two `@`. Recipient lists and compact JSON are such runs. In the real tool
output, 66 non-citation addresses were left this way.

**3. A term that contains a path or an address never matches.** With the term `/home/jdoe/clients/zed`,
`~/clients/zed/x` is printed and `terms 0` counted, because the home row runs first. The natural way to
hide a client's directory fails silently. (A term that is an address is hidden by the e-mail row.)

**4. Mistakes in `redact.toml` with exit 0 and the term printed:**

| mistake | what tells the user |
| --- | --- |
| `term = [...]`, `Terms = [...]`, `paths_outside_project = true`, keys under a `[table]` | one header line naming the key |
| the term used as a key (`acme = true`) | the header line itself prints the private term |
| `["acme, widget"]`, a pattern, `"widget "` with a trailing space | nothing but `terms 0` |
| no file, file in the wrong place, empty file, empty list | nothing but `terms 0` |

Refused with exit 2 and no output: broken TOML, wrong types, duplicate key, blank term, UTF-16 or Latin-1
file, dangling link. A BOM is accepted.

**5. Home paths at a sentence's end or in unusual spellings.** Unchanged: `in /home/jdoe.`, `_/home/jdoe_`,
`/home/jdoe.bak`, `%2Fhome%2Fjdoe`, `x--home-jdoe-dev`, `home-jdoe-dev`, `C--Users-jdoe-dev` (on Linux). The user name survives in all.
Half replaced (`/home/<user>`): `-I/home/jdoe`, `file://localhost/home/jdoe`, `/mnt/wsl/home/jdoe`. A checkout
path before a full stop becomes `~/dev/proj.`, showing where it sits.

**6. Other people's homes.** Unchanged: `/home/bob` with nothing after it, `C:\Users\bob`, lowercase `c:\`, another drive, `/mnt/c/Users/bob/`,
`C:\Users\Bob Doe\`, and the encoded `-home-bob-dev-acme`. Real tool output held 266 matches for my pattern of other homes, some of which may be examples in code.

**7. A header line can name another project.** A transcript without `cwd` in any project directory is reported in the header
of every one-project `show`, as `~-clients-Acme-merger/<id>.jsonl`. Seen on a constructed store only.
This machine has no such file today. `--all-projects` does not print it. No row covers a project's name in general.

## Outside its rows, by design or by omission

- Bare user name: prose, `ls -l` columns, `jdoe@<host>`, `uid=1000(jdoe)`, `chown jdoe:jdoe`, `/tmp/jdoe.log`,
  `/tmp/jdoe-cache/`. 2125 `ls` column pairs in the 15 Claude sessions.
- A person's name: `Author: Jane Doe <<email>>`. 237 such lines there.
- The hostname in another case or inside a word (4 real cases).
- Tokens, keys, IP and MAC addresses, phone numbers. The README says tokens are never replaced; the
  option's `--help` does not. The 6 token-shaped strings found were example-like. A shape scan does not prove there are none.
- Names of clients and projects: `~/dev/acme` keeps `acme`. The opt-in hides whole paths only where they open a token.
  It misses `PATH=/opt/acme`, `a:/opt/acme`, `file:///opt/acme`, `C:/work/acme`, `../acme`, `**/opt/acme**`, and prints the
  tail after a space.
- Terms: `acme-corp`, `AcmeCorp`, a no-break or double space, a line break, or a decomposed accent all miss `Acme Corp` or `Zoé`.
- Session ids, times, harness versions, tool names and MCP server names stay.
- `transcript list` and `search` have no redaction.

## Is needed text destroyed?

Rarely, and mostly by addresses. Of about 1530 real matches of the e-mail pattern in tool-rich sessions (`over.py`: 8 Claude, 1 Codex),
82 were `git@host` (the remote's host is lost, the owner's login stays), 49 systemd units such as
`x@y.service` and 12 file-like names. `icon@2x.png` and `foo@next.js` also become `<email>`. No conversation-only output I
scanned suggested a loss, but I did not read them.
A short term cuts words: `cat` gives `con<redacted>enate`, and `a` is accepted. With the opt-in, `/api/v1/users`,
`/foo/bar/` and `/dev/null` become `<outside the project>`. `/home/linuxbrew/` becomes `<home>/`. A hostname that is a common
word is replaced everywhere; this machine's is not one.

## Use, and where users are told

- 168 shell calls in 57 local transcript files run `show --redact`: 14 with `--conversation`, 2 with `--tools`.
  Many are likely trials of the option. A rough text match, not a parsed count.
- Its real purpose is the archive step of the recording method. Five archives are on origin/main. In them my
  patterns found no path, user name or host. One holds the surname 219 times and one address-shaped string, which I
  did not identify. Only one still carries the count line. I cannot tell whether the others were made with the option.
- Without it, each archiver would have to remove dozens of home and checkout paths by hand. It is worth keeping.
- The handbook command includes `--redact` and then says "inspect the result under the project's publication
  policy". It never mentions `redact.toml`, names or tokens. It does tell people to add tool lines when
  the owner answered in a dialog, which is where the leaks are. Neither the guide nor any page of the project's own
  instructions mentions redaction. The README of the CLI is the only full account.
- Users could wrongly assume that `--redact` hides who they are, that `terms 0` means the term is absent, and that
  `--tools` is as safe as the conversation.

## Tests and mutations

Base: 60 unit and 14 integration tests pass. Mutations with `mut.py`:

| mutation | result |
| --- | --- |
| print the `[L.. tool NAME ..]` title without redaction | survives |
| sort checkout roots shortest first | survives. A worktree inside the checkout would print as `<project>/<path to worktree>` |
| sort home spellings shortest first | survives. Matters only if one spelling contains the other |
| ignore the character before a piece | caught by one opt-in test |
| print the subagent title without redaction | caught |

Not covered: every defect above. Most important are a multi-line command in a tool call and two addresses in one token.
`transcript_redact_holds_the_home_nowhere_in_the_whole_output` looks like the guard, but its tool calls have an empty input.

Tests few would miss: `an_unknown_key_is_a_header_line` pins the JSON of a form declared internal, beside an integration
test of the same line. `persisted_preview` mostly tests cut notices. The comments listing mutations per
test follow the 0.12 rule, not a failure someone had. Cases that came from real trouble and deserve keeping: the macOS temporary
alias (`codex_linked_redaction`), the setup errors and the dangling link.

I found no dead code in redact.rs.

## External behaviour

- Claude Code encodes a project directory by writing every non-alphanumeric character as `-`: seen in this machine's store.
- `serde_json` escapes newlines and backslashes; the `toml` crate accepts a BOM: seen in the trials.
- Windows and macOS were not run. Windows paths were tested as text on Linux, so defects there are inferred from the same code.

## Open issue

`a-project-level-redaction-file-beside-the-user-level-one`: still accurate, no reported case. With no user-level
file even in use here, it has little value now. Nobody has recorded the defects above.

## The current design subjects (read last)

False today, or too strong:
- `email-addresses-replaced`: "Every e-mail address" is false for two in one token. "Replacing one costs nothing" is false for
  `git@host`, unit names and file names.
- `home-paths-from-tilde`: says a match opens after whitespace. In a tool call the newline is `\n`, so it does not. It also presents
  `-I/home/x` and a final full stop as cases that need no replacement, without saying so.
- `redaction-at-the-print-sites`: the reason given in code for redacting before serialising is not met for tool inputs. The whole-output
  test does not check each print site: the title mutation survives.
- `user-level-redaction-file`: "applied by every session that does not know them" holds only if the file exists, which nothing checks or reports.
- `redaction-counted-last`: "Planning guidance keeps it in the committed file". The handbook says nothing of it, and four of five archives lack it.
- `secrets-left-to-the-reading`: rests on a "whole read" by "execution guidance". The present text only says to inspect the result.

Describe nothing that exists: "planning guidance", "execution guidance" and "setup guidance" as named sources. The argument that the key's name is shorter
because a backticked key would trip the checker is about the text, not the user.

Questions left open for a contributor:
- What may someone publishing a session rely on, and what must they still look for?
- Is `--tools` output meant to be publishable?
- Why may a term lose to an earlier row? Only the address and hostname order is argued.
- Should a missing file or a term that never matched be reported?
- Why does the user name stay in `ls` output and prompts, where no owner's words are at risk?

## Limits

The scans use patterns I chose, so they undercount leaks of unknown shape, and I read no real text. They cover the most recent sessions of
this project, with one Codex session. Other projects' sessions were not scanned.
