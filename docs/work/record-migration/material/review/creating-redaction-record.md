# Record review: creating projects and redaction

Revision d45a94987, slot 25. Commits 8d626fe7a, fd98bbb8b and d45a94987, each against its parent.
I received the owner's global instructions in my context, and no conversation about this work.

Questions: is the new text true? Was knowledge lost, or a reason invented? Is the owner credited exactly?
Do citing places still hold? Were issues closed too early? Can a newcomer find and understand the pages?

"Shown" means I ran it with the build of this revision. Trials ran under bwrap, outside every repository.
Scripts here: in.sh, w/f.sh, w/kill.sh, w/red.py, w/red2.py. The binary was removed from w/ afterwards.

## Findings

### 1. The advice after a failed `init` deletes the adopter's own text, and does not work (defect, shown)

Where: the error message in crates/cli/src/create/command.rs, creating-projects.md ("A run that breaks off is no
project"), crates/cli/README.md ("Remove what it lists as written and run it again") and the setup reference.

Case: a repository with an untracked AGENTS.md and .gitignore. I made the write of knowledge-architect.toml fail with
ENOSPC. The list of written files held `handbook-src/introduction.md`, `.gitignore` and `AGENTS.md`. The first and last
were the only copies of the project's text. I removed the listed files:

- the text of AGENTS.md was gone, and so was the project's .gitignore
- the second `init` still refused: "inspect .knowledge-architect/handbook-src and move existing material aside",
  since the empty directories remain

The loss needs a failure late in the run and files that are not committed. For AGENTS.md it has to be the last write.
Kept files are listed as `kept`, but replaced ones as `wrote`. The page promises "Keeps every line" for .gitignore.
The second problem needs only that a file under handbook-src was written, and the advice followed file by file.
The design does not say that the list mixes new files with replaced ones.

### 2. An issue closed as repaired still has a defect (defect, shown)

`init-accepts-a-destination-git-ignores` had a second part. Over a legacy `.cargo/config`, `init` passes and
`cargo klarch` then fails. The commit calls the issue repaired.

Shown: a repository with `.cargo/config` and no Cargo.toml. `init` exits 0, PASSED, and writes config.toml.
`cargo klarch check` reports no such command, with Cargo's warning that it uses `.cargo/config` (Cargo 1.99.1).
No page outside docs/plans mentions it now. The fact about Cargo is lost with it. It belongs in
`grounding-area@knowledge-architect@rust-and-cargo`. Nobody is known to have met the case.

### 3. `paths-outside-project` promises more than it does, and the old text gave the limit (false statement, shown)

README: "every path outside the project prints <outside the project>". Design: "the whole path is replaced". With the
option on, `PATH=/opt/acme`, `a:/opt/acme`, `file:///opt/acme` and `../acme` print unchanged. The old subject
said where a path may open: at the start of a token, or after a quote, a backtick or an opening bracket. The new one
names only single components and spaces. redaction-today.md lists these cases too. Someone hiding an employer's directory would rely on it.

### 4. The owner is denied an idea of theirs (attribution)

the-redaction.md, after the table: "The owner asked for paths, and for the user name and hostname 'if possible'. Agents
proposed the rest." The table has a row for listed terms. The owner proposed those on 30 November (df46c259 L642: "maybe
we need a local configuration path to add terms to redact automatically"). The next subject on the same page says so.

### 5. The owner's words on CLAUDE.md are cut before their remedy (attribution)

creating-projects.md quotes that setup should "teach about potential conflicts that could plausibly happen", "and named this
one". The sentence goes on: "such as a Claude.md existing, which should be removed and moved to agents.md"
(c751a0e2 L849). The page explains why we leave the file and gives importing as an equal way out. A reader cannot see that the owner
preferred removal. The behaviour is defensible, and the printed note does offer removal first.

### 6. The owner's first proposal on where `init` may run is missing (lost)

The page quotes the fear of a messy clean-up. The next sentence was "Maybe it can just error out if ran from a place that
is not a git repo root". They later chose the present rule ("Q5: B") and accepted D3 in a batch. The old subject
explained why that wider refusal was not taken: a project in a subdirectory passes the check. The new page says only that a project
may sit there. Someone may propose the refusal again without knowing it was the owner's idea, or why it lost.

### 7. A choice the owner had accepted is reversed (for the main session)

An unknown key in redact.toml now stops the run. The owner had accepted the warning ("d2 d3 accepted", df46c259 L1055, as redaction-history.md reports it). The
page says so and gives the cost, which is good. Neither the commit message nor the plan at this revision says that they were told.
Tell them. The new choice looks sound to me, since the warning could print the term.

### 8. Smaller points

- "In the transcripts committed up to December 2026, only the first two rows ever replaced anything." The evidence is the
  count lines that survive. Four of five archives had none (redaction-today.md).
- "Eleven of their sessions show it": the source adds that some may have provoked it on purpose.
- "setting up CI from the start is bothersome" was the owner's reason for local merges by default (codex:01a27ad6 L76153). The page uses it as a
  reason for writing no workflow. It fits, but the context should be given.
- "The reasons fall into five groups" leaves out an AGENTS.md with a line starting `%%`, which is refused (shown). No page says so now.
- A checkout or the user's home directly before a full stop is not recognised. `/home/jdoe/dev/proj.` prints `~/dev/proj.`, and a home
  outside /home or /Users prints whole. An ordinary sentence does this, and "unusual spellings" does not suggest it.
- Two issues that cite `design@cli@rust-scaffold` still say `klarch init --rust`, which is gone:
  `issue@methodology@a-one-time-technical-setup-has-no-place-a-project-gets-it-from` and
  `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries`. This is older than these commits.

## What withstood the attempt

- Creating: most rows of the `--vcs` table, `main` as first branch, --docs-only and its three ignore lines,
  the ignored directory with and without `--vcs git`, ignored files, GIT_INDEX_FILE, target/, an existing manifest,
  principles.md in the way, Cargo.toml above, a linked AGENTS.md, the CLAUDE.md note and its absence with an import,
  `link/../x`, a kill before the manifest (check and init both say it is no project), and a feature worktree in a docs-only project.
- new-component: duplicate last names, the handbook, names in another case, an ignored directory, and .claude/agents accepted.
- `cargo init` with 1.99.1: every row of the new grounding that I repeated, and the link case.
- Redaction: line breaks and nested JSON in tool calls, Windows paths, joined addresses, citations, terms with `~/`, spaces, `C++`
  and `cat`, single components, both refusals and their silence about the file's content, a refused session.
- Quotations: I opened ten owner messages at their source. Except as said above, they are exact and keep their hedges.
  The owner's name for the command (`bootstrap`) is right, although a table in creating-history.md suggests otherwise.
- Citations: no maintained page cites a removed subject. I read the argument at 14 citing places in check, worktree-pool, transcript, the root and the
  plans. All still hold.
- Closed issues: the grouping question, the `..` case and the "No entry yet" text are settled. The harness directory was
  never tried, and the page says that. The two shortened CLI issues and the redaction issue keep what is unsolved.
- Tests: 49 of `init` and 22 of redact pass. `check` gives 103 findings in all, the expected number.

## Would a newcomer find and understand it?

Yes. The titles are questions a reader would ask, and refusals and leftovers are easy to look up. "What can make a replacement miss?" is
the strongest page, since each case explains a rule in the code. Saying which refusals nobody has met is useful.

## Not examined

Windows and macOS, a real Claude Code or Codex session in a new project, `setup --handbook` in a trial, hard links, toml_edit's handling of
line endings, and the full gates of a new Rust project. I did not reopen every source the investigators cite.
