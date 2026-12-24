# What a caller can rely on when it runs a `klarch` command today

Examined: 767ec17aa in slot 14, built in dev, on Linux with Git from the system, on 24 December 2026.

Question given: what can a person, an agent or a script rely on when it runs a `klarch` command: finding the project,
help, errors, exit codes, output? Project creation, the crates and the Rust argument structs were left out. The design page
was opened last (section 9).

Files beside this one: `setup.sh` (trial projects), `matrix.sh` and `matrix.txt` (28 commands from 9 places), `mut.py`
and `mut.txt` (13 mutations), `misuse.py` and `pipes.py` (what agents typed, from the transcripts). `matrix.sh` also needs
a project without Git, made with `klarch init ng --docs-only --vcs none` in a directory outside every repository.

## 1. Main conclusions

1. **Exit 2 is dependable as "it did not work".** Every unknown option, missing argument and refused combination I tried gave 2, on stderr, with
   nothing on stdout. The opposite does not hold. 2 can follow a completed or half-completed write if the reader of stdout left.
2. **0 and 1 do not have one meaning.** "Nothing found" is 0, 1 or 2 depending on the command (section 3). `mutate run` gives 0
   for `caught` and for `SURVIVED`. A script has to know each command.
3. **In a repository nested in a project, most commands silently act on the outer project**, writers included.
   `commits` there says `PASSED` about somebody else's commit. Only `worktree`, `history` and `mutate` tell the two apart.
4. **Agents often read the last line, not the exit code.** 409 of 1179 `cargo klarch check` runs since 10 December
   went through a pipe, which loses the code. Our design argues from callers that read only the code.
5. **An older program does not say it is too old.** The manifest is parsed before the version is compared, so a new key gives
   "unknown field". This happens on this machine now.
6. **Help is readable for `check`, `issues` and `partition`, and poor for `worktree`, `history` and `commits`.** It is never wrapped, and
   states no exit codes in general.

## 2. Finding the project

The manifest is the nearest `knowledge-architect.toml` at or above the working directory. `init` and `mutate` skip it. `history` uses it if it
belongs to the same repository.

| Run from | What happens |
| --- | --- |
| Root, subdirectory, linked worktree | Same answers. Each worktree is judged by its own files. |
| Inside `.git` | Record commands work. `history` and `mutate` refuse with 2. |
| A repository with no manifest, inside a project | See below. |
| Outside a project | 2, "no knowledge-architect.toml at or above", and a hint to run it inside one |
| A project without Git | 2 for all, with a raw `git ls-files` failure. Only `init` explains what to do (`git init`). |
| No `git` on the PATH | 2 for all, "git is not on the PATH", with two exceptions in section 6 |

**The nested repository.** In `p/inner`, with its own commits and no manifest:

- `klarch commits` printed `6803279 passed` and `PASSED: no findings`. That is the HEAD of `p`. The HEAD of `inner` was 1726b89.
- `check --fix`, `generate`, `setup --apply` and `new-component` wrote into `p`.
- No output names the project it chose. `worktree` refuses, with a clear message naming both.
- Our own advice makes this likely: scratch directories lie inside the checkout, and a trial has a repository of its own.
  A trial made with `init` is safe, since it has its own manifest.

**`cargo klarch` differs from `klarch`.** Cargo answers before our program starts, with exit 101, a fourth code no page mentions.

| Where | Message |
| --- | --- |
| Outside the checkout | ``no such command: `klarch` ``, and a suggestion to install something from crates.io |
| In a scratch directory | ``package(s) `knowledge-architect` not found in workspace`` |
| When the program does not compile | The compiler's errors |

## 3. Exit codes

| Code | Rely on | Do not assume |
| --- | --- | --- |
| 0 | It ran | That something was examined: an empty `commits` range passes. That a mutation was caught. |
| 1 | It ran, and the answer is negative, or it stopped after writing | That something is wrong |
| 2 | It refused, or it could not finish printing | That nothing was written |
| 101 | From Cargo, only through the alias | |

### "Nothing found"

| Command | Code | Printed |
| --- | ---: | --- |
| `issues`, `tripwires` | 1 | `(no entry)` |
| `transcript list`, `search` | 1 | A header alone, no sentence |
| `show register@… --tag` | 1 | a count of 0 |
| `history list-large-paths` | 1 | `0 blob(s)` |
| `history squash-scattered --fixups` | 1 | `refused: … nothing to fold` |
| `partition <register>` | 2 | `error: no entry of … to partition` |
| `migration` in a strict project | 2 | `error: legacy-records is off` |
| `show register@goal`, `show principles` | 0 | an empty collection |
| `history backups`, `worktree list`, `migration registers` | 0 | a count or a sentence |
| `commits HEAD..HEAD` | 0 | `no commit is in range`, then `PASSED` |

- `list-large-paths` is the one most likely to mislead a gate. A branch free of large files gives 1, and one with a large file gives 0.
- `issues --kind nope` and `--group nope` give the same answer as a valid filter with no match. `partition` refuses an unknown
  register or anchor. `issues` could name the kinds and groups that exist.
- `id free-id x` gives 1 because `x` is no identifier, although `free-id` is free.

### When stdout is lost

| | Reader left, or disk full | Descriptor closed (`>&-`) |
| --- | --- | --- |
| Most commands | 2, with a message for a full disk and none for a pipe | Usual code, output lost |
| `mutate run`, `mutate restore`, `--help`, `--version` | 0 | 0 |

- `klarch mutate run … >/dev/full` exits 0. The verdict exists only in that text.
- `klarch new-component crates/w --description w | true` left the component in the manifest and on disk, and AGENTS.md stale. `check` then fails.
  `generate | true` had finished its work and also gave 2. The `init` section of the README describes this. The help of `new-component` does not.

## 4. Refusals

Good: one shape (`error: `, then the reason), a repair in many messages, and stderr. The best name what exists: `partition design --anchor nope` lists
the anchors.

Places where the wording or the order misleads:

| Input | Problem |
| --- | --- |
| An older program with a newer manifest | `unknown field`, with no mention of versions |
| `help --help` | `unrecognized subcommand '--help'`, then `try '--help'` |
| `--unused-for x`, `--partitions 0` | `invalid digit found in string`, `number would be zero for non-zero type`, both from Rust |
| `transcript list` without Git, outside a repository, or with `GIT_INDEX_FILE` | `cannot verify project worktrees`. The cause is dropped in query.rs:9. |
| `commits` without Git | `HEAD names no commit … as in a repository that holds no commit yet` |
| `show nonsense` | Read only after the project is, so without Git you get the Git error. The README says arguments come first. |
| `show design@nope@x-y` | `resolves to nothing`, while `register@nope@design` says that `nope` is no anchor and lists them |
| `mutate` | Its own refusals have no `error: ` prefix. `requires a Git worktree` does. |
| `history` plan refusals | Exit 1, on stdout, `refused: …` and `--apply would refuse`. Clear to a reader, but text on stdout. |

Could a refusal pass for a result? Rarely. Refusals with 2 leave stdout empty, apart from `mutate run` when the command already fails before the mutation. So `klarch show … 2>/dev/null | head` shows
nothing, which reads as "nothing there". 1148 of 1512 `show` runs were piped. I did not count how many hid stderr.

Could a result pass for a refusal? Yes, with `list-large-paths`, `transcript list` and `issues`, where 1 is an ordinary answer.

**Paths are read from three places.** `new-component` and `--message-file` start at the working directory, `mutate --file` at the top of the repository, and
output paths at the project root. From `sub/deep`, `mutate run --file msgf` gives `cannot stat msgf`. Its help says "relative to the
project's root", while the help of `mutate` one level up says the Git worktree root, which is right.

## 5. Help, read as a newcomer

- **Never wrapped.** clap wraps only with its `wrap_help` feature, which we do not enable. Of 24 help pages, 12 have a line over 200
  characters. The longest is 677, for `worktree feature` in `worktree --help`. A terminal breaks those anywhere, across the column of names.
- **The summary list holds whole paragraphs.** In `klarch --help`, `changelog` takes 350 characters and `history` 329. They have no short
  form, because clap prints the first paragraph of the doc comment and ours have only one.
- **No exit codes** in `klarch --help`, and no pointer to where they are.
- **No starting point.** The 19 commands come in no useful order, from `check` to `history`. Nothing says which three a newcomer needs, or gives an example.
- **`REF` is not explained in `show --help`.** The grammar appears only if you type a wrong one. AGENTS.md explains it well.
- `tripwires` does not say that it serves old records. The README does.
- `migration --help` says "List legacy records", and the command refuses in a project that has none.
- `commits --base`: "A base that names no commit … refuses the run". Only if `refuse-branch-shas` is on. By default `commits --base nope` passes.
- `mutate run`: "The command whose exit code is the verdict". It means the command after `--`. The help does not say that `klarch` itself gives 0 for a
  survivor. The README does.
- Jargon with no explanation: "four phases", "observation", "the walk", "a merge replay", "the blobs … alive or dead", "leases".

The README is complete, but no released program points to it. It says "Every command needs Git 2.43", while the text of a refusal names no version. The
heading "Exit codes" there gives the general rule and none of the exceptions of section 3.

## 6. Defects, most consequential first

1. **A nested repository is ignored** (section 2). Reproduce with `setup.sh`, then `klarch commits` in `t/p/inner`.
2. **Version compared too late.** The `klarch` in this user's Cargo directory is 0.10.0. In this repository it says ``unknown field `description` ``.
   Today's program does the same with a manifest that pins 0.13.0 and has a new key. The advice about changing the pin appears only if
   the manifest happens to parse.
3. **`mutate run` gives 0 when its output is lost**, and 0 for a survivor.
4. **`list-large-paths` gives 1 for a clean branch.** Nobody seems to run it in a gate.
5. **`new-component` stops half way when its reader leaves.**
6. **Causes dropped** by `transcript` and by `commits` without Git (section 4).
7. **`worktree list` names the wrong place**: "0 slots and 0 takes, under …/.git/klarch". The slots are in .knowledge-architect/worktrees/. Only the leases are there.
8. **`help --help` contradicts itself.**
9. **Help of `commits --base` and `mutate run --file` is wrong** (sections 4 and 5).

Also noticed: every `check` prints `checker source:`, one line of about a dozen absolute paths. Agents receive it each time.

## 7. What agents typed

From this project's Claude Code transcripts. Codex sessions were not read. Many refusals are trials by reviewers who gave wrong input on
purpose, so I read each call before calling it a mistake. I give no rates.

| Genuine mistake | Seen | What it suggests |
| --- | --- | --- |
| `transcript search <session> "text"` | 4 occasions, 2, 6, 7 and 23 December | They want to search in one session. No option does that. |
| `cargo klarch` from a scratch directory or outside | About 6 | Exit 101, with a message about Cargo |
| An installed older `klarch` instead of `cargo klarch` | 2, on 23 December (`unrecognized subcommand 'history'`) | Defect 2 |
| Agent names given without `--agent` to `worktree take` | 1 | |
| A guessed command: `create`, `handbook` | 1 each | |
| A reference pasted with the line number of `grep -n` | 1 call, 6 references | The refusal is clear |

"Built from another checkout" appears 60 times. Those I opened were agents running a saved binary in another checkout, which is what the
refusal is for. Most of the rest come from test output.

| Command, since 10 December | Runs | Piped | Piped, then `&&` |
| --- | ---: | ---: | ---: |
| `show` | 1512 | 1148 | 1 |
| `check` | 1179 | 409 | 25 |
| `transcript` | 949 | 568 | 0 |
| `commits` | 574 | 194 | 28 |
| `worktree` | 439 | 292 | 0 |
| `history` | 278 | 90 | 8 |
| `issues` | 258 | 99 | 0 |

In 25 and 28 cases a commit or a push could follow a failed check. I did not look whether one did. `cargo x gates` refuses a pipe for that
reason, and `check` and `commits` do not. In 255 results the text held `FAILED:` and the harness saw no error.

Lost if it went away: `model`, `tripwires` and `id` are the least used. `id` answers something no other command does. `model` had no
use among the 45 most frequent. I did not establish who would miss it.

## 8. Tests

13 mutations of the dispatch, over the tests of `cli` and `testing` (90 s a run). `mut.txt` has the results.

| Not noticed | Does it matter? |
| --- | --- |
| `mutate` no longer refuses a build from another checkout | Yes. It is the only line that protects it. |
| `arg_required_else_help` turned off | Little. `klarch` alone then prints an error with a list, still 2. |

The others were caught: the code 2 (83 tests), version check, enclosing project for `worktree`, `history` in a nested repository, extensions, `--bodies`, `--branch`.

**Matters and has no test I could find**: which project a record command picks in a nested repository, a newer manifest with an unknown key, `mutate` with its output lost, and the
code for "nothing found" as a rule across commands.

**Tests nobody would miss**

| Test | Why |
| --- | --- |
| `an_unknown_argument_is_refused` in main.rs | binary.rs:2499 does it for every command, in the real program |
| `id_requires_an_id_while_parsing` | Repeats the declaration `required = true` |
| `discarding_commands_warn_in_their_help` | Checks three fragments of help. The warning matters. The test fixes the wording and does not show that anyone sees it. |

Keep `closed_stderr`: cheap, and Rust's `eprintln!` does panic there. Keep `cli_declaration_is_consistent`: clap finds such a mistake only when it runs.
I did not look up in history why the three were added. The other agent has that part.

## 9. The design page, read last

### False today

| Subject | Statement | What holds |
| --- | --- | --- |
| `exit-code-ladder` | "This binds every command of `cli::Command`" | `mutate` gives 0 for a survivor and 0 when stdout fails |
| `exit-code-ladder` | 0 means the "subject is in order", 1 a "negative answer" | `list-large-paths` is the other way round for the person who wants no large file |
| `exit-code-ladder` | A project "reads the exit code without reading the output" | True of gates. A third of agents' `check` runs cannot see the code. |
| `arguments-parse-through-clap` | "These binaries run blind … the caller reads the exit code and not the output" | Same |
| `command-parsing-home` | `gates` and `mutate` parse their own commands "since the binary that offers them is each project's own maintenance binary" | `klarch` offers `mutate` |
| `the-commands-are-a-library-module` | How `init` and `history` reach the dispatch, as the only exceptions | `mutate` is the first case of the dispatch |

### Describes nothing that exists, or cannot be checked

- "per development guidance", twice in `command-parsing-home`. No page is named.
- "the setup snippet", in the subject on `history`. The dispatch lives in one function now, and that argument is about copies of it.
- "the owner ranking the effort such a test costs above what it would detect, which no goal ranks". I found no support here. The history report may.
- `principle@incomplete-verification` is cited for a retry after a refusal. I did not judge that link.

### Holds

A binary that adds an extension offers the same commands. An undeclared argument is refused by every command before a write. A manifest above the
work tree is ignored by `history`. The argument given there, that the outer project's base and pin do not concern the
inner repository, applies as well to `commits`, and the page does not say why `commits` differs.

### Questions a contributor still has

1. Which code does my command give when it finds nothing?
2. Which project does a command act on in a nested repository, and why do four commands differ?
3. What may a script read besides the code? Only `check` and its last line have an answer, in another component.
4. From where are the paths I take and print read?
5. How long may a line of help be, and what belongs in the README instead?
6. When does a refusal go to stdout with 1, as in `history`, rather than to stderr with 2?
7. What does an older program say about a newer manifest?

## 10. Open issues

| Issue | Today | Worth keeping? |
| --- | --- | --- |
| `discover-and-read-project-knowledge` | Still true. `show` lists or prints, by kind of reference. | Yes, as a question for the owner |
| `the-exit-code-after-a-partial-write-has-its-home-in-one-component` | Mostly overtaken. `worklist` is gone, `worktree release` now has a 1, and the README states the rule for every command. | Close it when the exit-code subject is rewritten |
| `a-typed-command-prints-and-exits-rather-than-returning-data` | Still true, with old names | Its cost is internal. No user of a command meets it. |
| `an-unreadable-store-leaves-a-success-exit` (transcript) | Read, not tried | Yes, one more case of question 1 |
| `the-typed-forms-head-defeats-its-rival-by-a-migration-alone` | Concerns the wording of a design argument | Drop it with that argument |

The other issues of the component concern project creation.

## 11. External behaviour relied on

| Behaviour | Seen? |
| --- | --- |
| clap 4 exits 2 for a parse error and prints it on stderr | Yes |
| clap does not wrap help without `wrap_help` | Yes, in a terminal set to 60 columns |
| `cargo run -q` passes on the program's exit code, and Cargo's own failures give 101 | 101 yes. Passing on was not tried apart. |
| Rust reopens a closed stdout on /dev/null | Inferred from exit 0 with `>&-` |
| A pipe returns the code of its last command | Yes |

## 12. Limits

- Windows and macOS were not tried. The dev build was used, not the release one.
- Successful use of `changelog` was not tried, since the trial had no Cargo project. Its refusals were.
- `worktree take`, `feature` and `list` ran once each in a trial. The pool has its own report.
- The counts match command text, so a command quoted in a message can be counted.
