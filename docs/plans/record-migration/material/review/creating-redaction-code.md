# Review of 8d626fe7a, fd98bbb8b and d45a94987 (at d45a94987)

I received the owner's global instructions in my context, but no conversation that produced this work.

## Questions

1. Do `klarch init` and `new-component` do what their help, the README, the setup reference and the changelog say? Can they lose something?
2. Does a new Rust project pass its gates by following the printed steps?
3. Does `transcript show --redact` leave private data, destroy text, or misstate its limits?
4. Did a removed test protect something? Would the remaining tests notice realistic mistakes?

## Method

- Debug build of `klarch` in slot 24. Trials in a mount namespace (`box.sh`, `rbox.sh`), so that no Cargo.toml or repository lay above.
- The disk-full trial used a small tmpfs (`full.sh`, `full.out`, `full/*.log`).
- Redaction: fabricated sessions (`mk.py`, `mk2.py`) with home /home/alice, host zephyr. Then 12 recent real sessions with
  `--tools --full --subagents`, one of them Codex, examined by counts and shapes only. I deleted those outputs.

## Findings

### 1. Demonstrated defect. After a failed `init`, the advice deletes the person's own .gitignore

command.rs:322 and 833 log an existing file that was edited as `wrote`. The error (355), the README and setup.md say to remove
what is listed as written. With the disk full at AGENTS.md (tmpfs of 704 to 720 KiB), the list held `wrote    .gitignore`. That file held the
person's line `secret/` and our three. Following the advice loses it, and next `git add` can take what it hid.

By reading, not reproduced: if only the manifest write fails, the list also holds AGENTS.md and introduction.md, the only two
places with the text of an earlier AGENTS.md. A project outside Git (`--vcs none`), or one with uncommitted edits, has no other copy. In that
case `create_new` can also leave an empty manifest, so "was not written" would be false and the next run refuses.

`init` itself overwrote nothing in any trial. The window is small, but the message is what people and agents follow.
No test looks at this advice with a file that existed.

### 2. Demonstrated defect. The printed steps fail in an existing repository whose branch is not `main`

`git init -b master`, one commit, `klarch init`, commit, `cargo x gates`. Five gates pass and `commits` fails with "main..HEAD does not resolve to a
range of commits", exit 1. Neither the next steps nor the error mention the base in xtask/src/main.rs. The setup reference mentions adapting
the base only under existing Cargo workspaces. `init` knows the repository at that moment.

### 3. Demonstrated leaks in `--redact`

| Input | Printed | Remark |
| --- | --- | --- |
| `/home/bob:/home/carol/bin`, `/home/bob,/home/carol`, `-v /home/bob:/home/app/x` | `<home>/home/carol/bin` and so on | redact.rs:646. The first alternative takes `bob:` and the `/` that opens the next path. It also eats the text between, as in `-v <home>/data`. The older pattern had this too. |
| terms `["acme", "acme corp"]` on `acme corp` | `<redacted> corp` | Terms are applied in file order, not longest first. |
| `-tmp-claude-1000--home-alice-dev-acmeproj` | unchanged | The encoded home is not matched after `-`. This is how Claude Code names the directory of a session started in its scratchpad. In 12 real sessions the user name and a directory name survived this way 95 times. |
| README's own example term `~/clients/zed`, on `projects/-home-alice-clients-zed/` | `~-clients-zed` | A path term is not looked for in its encoded form. |
| `-I/home/bob/x`, `ESC[35m/home/bob/x`, `file://localhost/home/bob`, `'a\n/home/bob'` in single quotes | unchanged | Another user's home only. For the own home the user row gives `/home/<user>`, so the name does not leak. |
| `/c/Users/bob`, `/mnt/c/Users/bob`, `c:\Users\bob` | unchanged | Git Bash and WSL spellings. Tried as text on Linux only. |

What held: no path to the real home and no hostname remained in about 320 MB of output from the 12 sessions, Codex included. Line breaks
in tool calls, JSON in JSON, compact JSON addresses, linked checkouts and the project's sibling directories behaved as described.

Destroyed text is minor: `GET /home/dashboard` becomes `GET <home>`. `path@README.md` and `git@github.com` become `<email>`, the latter
documented. A quoted string that is rewritten loses its original escapes (`\u00e9` becomes `é`).

### 4. The closing line omits the commonest thing left

It names people, projects, tokens, keys and unusual spellings. It does not name the local user name outside a path. Over
7,000 lines of the 12 real outputs held it twice, as in the owner and group of `ls -l`. The README and the design say so, but the output is what a
publisher sees. IP addresses stay and are named nowhere. Otherwise what I checked of the stated limits is true.

### 5. Demonstrated gap. "Asks Git about every file" is not the case

- docs/principles.md and docs/assumptions.md are missing from the destinations. With `principles.md` ignored, `init` and `check` pass, and a
  clone fails with "the generated file is missing". This is the failure the change set out to end.
- Cargo.lock, which is often ignored, is not asked about. `init` passes, step 3 says to commit it, and `cargo --locked x gates` fails in a clone.
- The user's global excludes are not consulted, since the Git layer pins them away. With `.cargo` there, `init` and `check` pass and
  `git add -A` leaves the aliases out.

### 6. Smaller points on `init`

- `init` has no note for `.claude/CLAUDE.md`, which I believe Claude Code also reads as project instructions. Not verified against the harness.
- Any line containing `@AGENTS.md`, such as "Do not import `@AGENTS.md`", counts as an import and silences the note.
- A symlink CLAUDE.md -> AGENTS.md gives exit 1 with a finding. The note explains the repair.
- A Rust trial cannot run in a scratch directory of the pool. It holds a Cargo.toml, and the ignored-directory message with `--vcs git` is never
  reached. `--docs-only` works.
- After a kill, `init` lists nothing and can leave `.tmpXXXX` in the project. The next run stops at handbook-src and says why.

## The Rust project

It passes. `init`, `generate`, first commit and `cargo x gates` with path patches: all six gates ok, 47 seconds. A second change in a worktree
made with `cargo klarch worktree feature` passed too.

## Tests

- **CI example compared with itself**: no loss. No command writes the example. The flags test stays.
- **Unknown key of redact.toml**: replaced by a refusal, covered in unit and program tests.
- **`--command`**: the option is gone.
- Mutations caught: `init` not asking Git about its files, a `~/` term without its literal form, terms not looked for ahead of other homes.
- Mutations that survived:
  - `rust_project(checker, "main")` to `"origin/main"` in the scaffold. The three scaffold tests pass. A search found no other test of that
    file. This is the mistake that stopped Ventus. The design says that the tests do not run all gates.
  - The list in the closing note emptied: the 22 unit tests pass. The program tests, which I did not run for it, look only for the prefix and
    "redact.toml lists none".
- Nothing tests two adjacent homes, overlapping terms or a branch other than `main`.
- `cargo test --test init` (49) and the redaction unit tests (22) pass unmodified.

## Not examined

Windows and macOS, the manual steps for an existing Cargo workspace, `setup --handbook`, a real Claude Code session beside a CLAUDE.md,
the full workspace suite, and whether each closed issue lost knowledge.
