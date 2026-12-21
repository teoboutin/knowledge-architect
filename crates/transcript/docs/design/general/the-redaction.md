# The redaction

## `--redact` is an option of `show` alone, which replaces the machine's private data in every string `show` prints `subject:show-redacts-private-data`

`show --redact` replaces, in each header line, the line naming the session's file, each kept line,
each subagent's line and lines, and the `no-session` and `no-line` messages, the project's roots,
the paths outside the project under the opt-in of `design@transcript@paths-outside-the-project`, the
home directory, other users' homes, the user name, the e-mail addresses, the owner's terms and the
hostname, each by a placeholder of its own. The rows apply in that order, each over the text the
earlier rows left, so no row rewrites a placeholder an earlier row wrote, and each replacement is
counted under the row that made it, per `design@transcript@redaction-counted-last`. The roots
precede the home rows, per `design@transcript@home-paths-from-tilde`, and the e-mail addresses, the
terms and the hostname apply last, per `design@transcript@email-then-terms-then-hostname`. Apply the same replacements to errors returned by the transcript
command. The caller can capture both streams together. Load the rules
before discovery. When the rules themselves cannot be loaded, give only
the setting or file name and the reason. A TOML diagnostic can quote
the private term and a failed read can expose the configuration path.
Refuse a dangling configuration link because treating a missing target
as absent configuration would drop the intended protections. Without `--redact`, `show` prints what it prints with no redaction and reads no file of
the redaction.

One set of replacements makes exported material easier to screen consistently.
Among the transcript commands, only `show` offers redaction. Readers use
`list` and `search` for local discovery. Revisit that choice before
publishing either output, which can contain home paths, hostnames and
addresses. Journal exports apply redaction when preparing selected
material for history.

## The e-mail addresses, then the owner's terms, then the hostname are the last rows the redaction applies `subject:email-then-terms-then-hostname`

The hostname is a short word, and its row is a whole-word match, per
`design@transcript@user-and-host-names`, so it can occur inside an address's domain or inside a
term: applied before them, it cuts either before its own row can match it. The addresses precede
the terms, so an address that holds a term is written `<email>` whole, every address replaced, per
`design@transcript@email-addresses-replaced`.

The nearest rival, the hostname before the addresses and the terms, fails on the built binary, as
the adversarial review of the redaction reproduced it, reported in the message of the commit "The
redaction replaces the e-mail addresses, then the owner's terms, then the hostname, and counts them
in that order": the address `jane.doe@<hostname>.example.com` printed
`jane.doe@<host>.example.com`, counted `host 1, email 0`, the local part, a person's name, printed;
the term `<hostname>-backup` printed `<host>-backup`, counted `terms 0`. The test
`an_address_then_a_term_then_the_hostname` of `path@transcript@src/redact/tests.rs` holds both
cases, and fails where the hostname's row moves before either.

- `relies-on` `design@transcript@user-and-host-names`
- `relies-on` `design@transcript@email-addresses-replaced`

## The redaction applies at each print site of `show`, never in the writer `subject:redaction-at-the-print-sites`

`show` hands each string it prints to the redaction at the site that prints it: each header line,
the line naming the session's file, each kept line, the subagents' lines and the refusal messages.
The rival, the redaction inside
`path@transcript@src/output.rs`, would make that module more than a copy of the writer, against
`design@knowledge-architect@a-copy-of-the-writer-per-crate`. Since each print site must apply it, a
site added later can miss it: a test over the whole output of `show --redact --subagents`, in text
and in `--json`, checks that each print site applies it.

- `relies-on` `design@knowledge-architect@a-copy-of-the-writer-per-crate`

## `--from` and `--to` match a line's text before the redaction `subject:from-and-to-match-the-raw-text`

Under `--redact`, `--from` and `--to` find their line by its text as the transcript holds it, not as
`show` prints it: a session chooses their words from the transcript it read, often in a run
without `--redact`. The rival, matching the redacted text, would miss a start or an end whose words
hold a path, a name or a term the redaction replaces.

## Under `--redact`, `show` ends its output with a line counting each row's replacements, after every entry, never in the header `subject:redaction-counted-last`

Under `--redact`, the last line `show` prints is
`# redacted: project <n>, outside the project <n>, home <n>, other homes <n>, user <n>, email <n>, terms <n>, host <n>`,
the rows in the order they apply, per `design@transcript@show-redacts-private-data` and
`design@transcript@email-then-terms-then-hostname`, and under `--json` the last object is
`{"redacted": {...}}`, one key per row. It follows every entry, the subagents' included, and a
`no-session` or `no-line` message, and it is printed whenever `--redact` prints anything, its counts
zero or not, so a reader sees that the option ran. Planning guidance keeps it in the committed
file. It lets a reader notice a replacement that should not have happened, such as a hostname that
is a common word rewriting the owner's words, per `design@transcript@user-and-host-names`.

The nearest rival, a header line, cannot count: `show` prints each entry as it goes, after the
header, and the header ends with the request to report what it does not recognise, per
`design@transcript@transcript-format-tolerated-and-reported` and
retrospective guidance, which a line after it would displace.

## A path under the home directory is written from `~`, under a project root from `<project>`, under another user's home from `<home>` `subject:home-paths-from-tilde`

Write each project root as `<project>`. Include the supplied root, the
principal checkout and verified live linked worktrees even under
`--all-projects`. A stale registration alone could mask an unrelated path.
Git may report a resolved checkout while the client records a temporary
directory alias. The macOS linked-checkout trial printed the private
path below /var/folders even with redaction on. Include spellings under
an absolute TMPDIR, the system temporary directory on Windows and the
Unix /var and /tmp aliases when their resolved
directories contain a known root. Reverse only those known mappings.
Trying to resolve arbitrary paths from the transcript would let recorded
text direct filesystem probes. Other aliases may still require explicit
terms.

The home directory, `HOME`, or `USERPROFILE` on Windows where `HOME` is
unset or empty, is written `~`. A path that opens `/home/<x>/`, `/Users/<x>/` or `C:\Users\<x>\`
and that neither replaced is written `<home>` with its separator. The roots apply first, so a root
under the home directory is written `<project>` and not `~`. Each root and the home directory is
matched as written and canonicalised, symbolic links resolved, with no verbatim prefix `\\?\` on
Windows, which the transcript never writes, per
`issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`; and each in its plain form
and in its encoded form.

A match is bounded on both sides. Before it, the character must not continue a path segment, as an
ASCII letter, an ASCII digit, `-`, `_` and `.` do, so a match opens a path, at the start of the
text or after a separator, whitespace, a quote, a bracket, `=` or `:`, as in `PATH=/home/bob/bin`
or `file:///home/bob/x`, and never ends a longer one, as `/mnt/backup/home/alice` or the `--root` of
an option would for a home `/home/alice` or an encoded home `-root`. This bound holds for the
roots, the home directory and another user's home, plain and encoded. After it, a plain prefix
needs a separator, the end of the text, or a character that cannot continue a path segment, so a
home `/home/alice` leaves `/home/alicex/x`; an encoded prefix needs the end of the text or no ASCII
letter or digit, the encoded home then written `~` with the `-` after it kept.

The private part of a path under a home directory is where it sits, which names the user; the
rest names the file, which the transcript reviewer and a later reader need. The nearest rival,
`<path removed>` in place of the path, drops which file was meant. Another user's home names that
user as the home directory names this one, so it is replaced whole: the rival `~<x>/` keeps the
name `<x>`.

The encoded form is the name the harness gives a project's directory under `projects`, each
character that is not an ASCII letter or digit written `-`, as the harness documents it in the rule
`design@transcript@transcript-directory-resolution` quotes, and as the directory names of the
owner's machine show, listed by `ls "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/projects"`. The encoding
writes `/` and `-` alike, so an encoded root's subdirectory `<root>/old` and its sibling
`<root>-old` are one string, each written `<project>-old`. The documentation names two exceptions.
A name the harness truncates at 200 characters is matched by the encoded root in no part, and its
start may or may not still match the encoded home, since the documentation does not say which
characters the truncation keeps. A name `CLAUDE_CODE_PROJECT_DIR_NAME` overrides is matched by
neither encoded row. Such a name can print as the harness wrote it, and the session's read catches
it; the plain rows still apply to every path the transcript writes in full.

## A path outside the project is written `<outside the project>`, under an opt-in of the user's file `subject:paths-outside-the-project`

Under `paths-outside-project = true` in the file of `design@transcript@user-level-redaction-file`,
every path that the plain roots' row left, read as the transcript writes it, before the encoded
roots and the home rows, is written `<outside the project>`: the plain roots' row has written each
path under a root `<project>`, which opens no path, so every path left is outside the project, the
home directory's, another user's home and a system path included. A path into the transcript
directory, as `~/.claude/projects/<encoded root>/...` before the home row, is one of them, and is written `<outside the project>`
whole, since the encoded roots apply after it. A path opens at a `/`, a `~/` or a drive
`<letter>:\` at the start of a token or after a quote, a backtick or an opening bracket, and ends
at whitespace, a quote, a backtick or a bracket; it is one only where it holds at least two path
components, `~` counting as one and a drive as none, so a slash command the owner types, such as
`/clear`, and a lone `/` print unchanged, since the owner's words are kept verbatim. A path holding
a space is cut at the space, and its tail is printed: where a path ends inside free text is a
guess, and the session's read catches the tail, per execution guidance.
The path that a header's cut notice names is written so too, per
`design@transcript@cut-text-reported`.

The owner reported that whether a user wants the paths outside the project replaced depends on the
user's setup. The session observed that transcripts name the directories of other projects, and
assumed that such a directory, an employer's project for example, can be what a contributor must not
publish. One rule switched on is simpler to predict than a list of private places. The rule on by
default loses: it removes the paths most setups keep useful, which the workflow names, such as the
session's scratch directory and the directory of the retrospective files. Each is counted in one
session by `klarch transcript show <session> --full > <out>`, then
`grep -o '<directory>' <out> | wc -l`, `<directory>` the directory's absolute path; a reader takes it again over any session of theirs
that used either directory. It was taken over one session of this repository, the one whose first
message of the owner opens "Is there any issue related to the transcript command", where both counts
are above zero. An opt-in under the home directory alone loses: a path under `/opt/<employer>/` or
`/mnt/work/` can be as private, and a rule half on is harder to predict.

## The user name is replaced only as a path segment, the hostname as a whole word `subject:user-and-host-names`

The local user name, `USER`, `USERNAME` on Windows, or else the last component of the home
directory, is written `<user>` only where it is a whole path segment: after a separator, `/` or
`\`, and before a separator, the end of the text or a character that cannot continue a path
segment, so `/tmp/<user>/` and a final segment such as `/tmp/<user>` hold it, and a word of prose,
with no separator before it, never does. The hostname, as the system reports it, is written
`<host>` as a whole word, case-sensitive, bounded by the start or the end of the text or by any
character that is not an ASCII letter or digit, `_` and `.` included, so a file name such as
`compile_..._<host>.log` holds it; its full name and its first label, the part before its first
`.`, are each replaced, the full name first, since a transcript can hold either, as a shell prompt
prints the first label.

A user name is often a common word, and the owner's words stay verbatim, so replaced everywhere it
would rewrite them; it names a person, and the owner reported that a user or a contributor of a
project that adopts the workflow may write under a pseudonym. A hostname is a whole word its owner
chose, which carries less of that risk, and some: a host named `laptop` rewrites "my laptop", which
the counts line of `design@transcript@redaction-counted-last` shows.

## Every e-mail address is written `<email>`, except in a token that holds a second `@` `subject:email-addresses-replaced`

A string shaped `<local>@<domain>.<tld>`, its local part and its domain written with the letters
and digits of any script, so `renée@example.fr` is replaced whole, is written `<email>`, unless the
run of characters with no whitespace that holds it holds a second `@`: the checker's references,
such as `path@model@src/entity.rs`, are shaped like an address and hold two, and transcripts are
full of them. A reference with one `@` holds no `.` after it, as in `register@goal`,
so it never matches. Every address is replaced, the public ones included: telling a public address
from a private one is a knowledge the tool does not have, and replacing one costs nothing.

## The owner's terms and the opt-in live in a user-level file, `redact.toml`, read under `--redact` alone `subject:user-level-redaction-file`

The file is `$XDG_CONFIG_HOME/knowledge-architect/redact.toml`, where `XDG_CONFIG_HOME` is set to an
absolute path, else `~/.config/knowledge-architect/redact.toml`, on Linux and macOS; and
`%APPDATA%\knowledge-architect\redact.toml` on Windows. The location reads the XDG Base Directory
specification, as `grounding@transcript@configuration-root` quotes it: where
`XDG_CONFIG_HOME` is unset or empty, `$HOME/.config` stands in its place, and a relative value is
invalid and ignored, which also keeps a project's tree, the working directory, from supplying the
file. It is read only under `--redact`, before anything is printed, and a missing file is no terms
and no opt-in. Its keys, both optional, are `terms`, a list of strings, each written `<redacted>`
as `design@transcript@term-matched-literally` and
`design@transcript@terms-matched-whatever-their-case` say; and `paths-outside-project`, the
opt-in of `design@transcript@paths-outside-the-project`. What it refuses is
`design@transcript@redaction-refuses-before-printing`. The key is `paths-outside-project`, shorter
than the slug of the head on the opt-in, since a backticked key equal to a defined id is a finding
of the check, per `design@check@backticked-bare-id`.

The terms are facts only the owner holds, set once and applied by every session that does not know
them. The rivals: a repeated `--redact-term` argument needs terms the session building the command
does not know; an environment variable holds a list in one string, which needs a separator and
quoting rules; a project-level file kept out of git does not reach a new worktree, so a session
working in one would read no terms and its `--redact` would print them. A term that matters to one
project costs only an over-redaction in the others. Where the file sits is part of the redaction while it is
the product's only user-level file, per `design@knowledge-architect@transcript-crate`.

- `relies-on` `design@check@backticked-bare-id`

## A term of `redact.toml` matches as the literal text the owner wrote, never as a pattern `subject:term-matched-literally`

Each term is written `<redacted>` wherever its text occurs, each of its characters read as itself,
a character a regular expression gives a meaning to included, such as `.`, `+` or `(`. A term is a
name the owner wants kept out, written as the owner would see it printed, and `redact.toml` gives no
key to say that a term is a pattern. The nearest rival, a term read as a regular expression,
matches what the owner did not write: the term `a.b` rewrites `axb`, and the term `C++` rewrites the
`C` of `C++` alone and prints its `++`. The test `a_term_folds_case_and_leaves_the_placeholders` of
`path@transcript@src/redact/tests.rs` holds both terms, and with the escape of each term dropped in
`Redaction::new`, it prints `<redacted>++ and <redacted> and <redacted>` for `C++ and axb and A.B`,
where the literal match prints `<redacted> and axb and <redacted>`; the mutation and its command are
in the message of the commit "[transcript, cli, agent-skills] The order of the redaction's last rows and the literal match of a term
are heads of their own, and the refusal head argues where a refusal ends and a skip begins".

## A term of `redact.toml` matches whatever its case, by Unicode case folding `subject:terms-matched-whatever-their-case`

Each term is written `<redacted>` wherever it occurs in any case, the case of a letter outside ASCII
folded too, so `RENÉE` matches the term `renée`. A term is a name the owner wants kept out, and
prose writes a name in more than one case, at the start of a sentence or in a heading. The nearest
rival, a match of the case as the owner wrote it, leaves the other spellings printed; folding ASCII
alone leaves them for a name with a letter outside ASCII.

## Under `--redact`, a home directory or the location of `redact.toml` unset or empty, and a `redact.toml` that cannot be read or holds a value no version reads, are each a refusal with exit 2, before anything is printed `subject:redaction-refuses-before-printing`

`show --redact` refuses with exit 2, naming the problem, where the home directory is unset or empty,
`HOME` and on Windows `USERPROFILE` too; where, on Windows, `APPDATA` is unset or empty, so the file
cannot be found; and where the file, present, cannot be read, is no valid TOML, holds a value of the wrong
type, or holds a term empty or of whitespace alone, which would match at every position or every
space. Each refusal is made before anything is printed, so it follows no output on stdout. The
nearest rival, going on without the row the missing value serves: a run without the home directory
prints the home paths it was asked to replace, and finds its transcripts through
`CLAUDE_CONFIG_DIR` all the same; a run without the file prints the owner's terms.

A file that is no TOML, a value of the wrong type and a term empty or of whitespace alone are read
by no version of the binary, so each is an error of the owner's file. The nearest rival for them, a
value skipped and named in the header as an unknown key is, prints the transcript without the term
or the opt-in the owner meant, and the owner learns it only by reading the header: the refusal has
the file fixed before a transcript is printed. A key the binary does not know is skipped and named
instead, per `design@transcript@unknown-redaction-key-skipped-and-named`: a newer version reads it,
so it is no error of the file, and a refusal there would stop every project pinned to an older
version, which that head argues against under its reading of
`design@knowledge-architect@adopter-upgrades`.

## A key of `redact.toml` that the binary does not know is skipped and named in the header `subject:unknown-redaction-key-skipped-and-named`

A key of the file outside the keys this version reads is skipped, and `show --redact` prints a header
line naming it and saying this version of the binary ignores it, before the request to report what
the header does not recognise, which stays the header's last line; the run goes on. One user-level
file is read by the pinned binaries of every project on the machine, per
setup guidance, and each target project moves to a new
version when it chooses, per `design@knowledge-architect@adopter-upgrades`. The rival, a refusal with
exit 2, makes a key the owner writes for a newer binary stop `--redact`, and planning guidance's
extraction with it, in every project pinned to an older one until that project moves its pin or the
owner removes the key: warning preserves independent upgrade timing while telling the
reader which key the older binary could not apply. A
key skipped in silence loses too: the reader of the output would not know which redaction was not
applied, which the header line tells.

## The commit SHAs a transcript quotes are left as they are `subject:branch-shas-kept-in-transcripts`

`--redact` replaces no commit SHA, the branch's own included. A committed transcript is a quotation
the checker never parses, so a SHA in it is no citation, per
planning guidance; telling a branch's SHA from any other hexadecimal string needs the repository and the range, which
`show` does not take; and a SHA identifies nothing private, in a file that is no long-lived source
of knowledge.

## No pattern replaces tokens or credentials: the session's read keeps that part `subject:secrets-left-to-the-reading`

`--redact` replaces no token and no credential: the session's whole read of the transcript before
its commit removes them, per execution guidance. The nearest rival, a
short list of token shapes, reads as a coverage it does not give, so a session would trust it in
place of the read.
