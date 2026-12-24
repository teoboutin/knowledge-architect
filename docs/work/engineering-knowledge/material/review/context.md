# Review of the staged handbook context split

**Reviewed:** index tree `579f52bd5` against HEAD `d9997b004`. The index changed while I was reading: `crates/cli/tests/setup.rs` and `crates/knowledge/model/src/edition.rs` were staged part-way through. I read both and rechecked my findings on this tree.

## Verdict

The split does what it set out to do. Workers get the project's purpose, standards, map and catalogues without the main session's worktree and integration directions. I would fix findings 1 and 2 before committing. Finding 3 depends on what the owner meant. Findings 4 and 5 are smaller.

## Findings

### 1. A launched reviewer isn't told where its links start (demonstrated gap, moderate)

- **What the role says:** every role ends its preamble with "Follow links relative to this role file in the assigned checkout" (`crates/knowledge/methodology/src/handbook.rs`, in `assemble`). Its catalogue then uses links such as `../methods/author.md`.
- **What the worker receives:** `committed_role` (`crates/cli/src/cli/operation.rs:215`) reads the file from Git and passes on only its text. `WorkerRequest::prompt` (`crates/agents/src/lib.rs`) prints the role id, that text and the checkout path. It never gives the role file's path.
- **Where the worker starts:** in scratch, so `../methods/author.md` doesn't resolve there.
- **Who is affected:** all nine reviewer roles contain no occurrence of `.knowledge-architect/handbook`. Only `searcher.md` spells the path out. Project roles sit one level deeper and use `../../`, so a guess based on built-in roles is wrong for them.
- **Consequence:** the new "Which standards apply?" section tells reviewers to read the governing methods. A capable worker can search the checkout and find them. One that tries the link and fails may judge without the standard.
- **Suggested repair:** `assemble` knows each destination, so the generated preamble can name it, for example "This role is `.knowledge-architect/handbook/roles/correctness.md`". That covers direct readers, managed workers and project roles.
- **Test gap:** the new unit test checks that link prefixes are right for the file's location. It doesn't check that a prompt reader can learn that location.

### 2. Rules that apply to workers now reach only the main session (demonstrated, moderate)

The shared `introduction.md` still holds text a worker needs. None of it appears in the reviewer role I checked, `correctness.md`:

- "Workers raise it with the main session", the rule for conflicts between an instruction and a responsibility. It is addressed to workers.
- The precedence of essential responsibilities over guidance and local principles.
- Reading applicable methods in full, including project additions.
- Checking the returned range and truncation notices, then reading what is missing.

Nothing else delivers these. The prompt now sends workers to AGENTS.md only if the role's context is absent. The adapters also suppress automatic loading: Claude with `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1`, Codex with `project_doc_max_bytes=0`.

Reviewers are now asked to read long methods, so losing the partial-read advice matters most. Project additions come at the end of a method, where a truncated read drops them. The prompt's question marker partly covers raising a conflict.

**Suggested repair:** move the conflict rule and the reading advice into the shared `project.md`. Leave worktree, owner-involvement and integration duties where they are.

### 3. The changelog no longer announces new commands (needs the owner's intent, moderate)

The single major Workflow entry matches the request, and migration procedures remain separate. The cleanup also removed **New features** entries from `crates/cli/CHANGELOG.md`, which cover a different surface:

- `operation`, for launching and following investigations
- `journal`
- `subject` registers and the discovery table
- register listing through `show`
- `migration registers` (still mentioned in a Migration entry)

`operation` and `journal` are absent from the v0.12.0 command enum, so they are net-new for a consumer. `design@knowledge-architect@changelog-entries` calls for one line for something a consumer can start using. Smaller items such as `show --without-supplement` were kept, so the result looks uneven.

One Migration entry now warns about "a paid operation on Linux" although nothing introduces operations. That entry describes managed workers, which I also couldn't find in v0.12.0, so it reads as a new feature filed under Migration.

**Recommendation:** keep the Workflow summary and restore short CLI feature lines. If the owner meant the summary to cover commands too, record that as a departure from the changelog decision.

Dropping the entries for internal crates (`model`, `query`, `claude`) is consistent with that policy. So is dropping the `handbook::assemble` and seed-reviewer migrations, since neither affects someone upgrading from v0.12.0.

### 4. `init` doesn't say that existing prose stays hidden from workers (minor)

`setup --handbook` tells the user to review `introduction.md` and move shared context to `project.md`. `init` on a directory with an existing AGENTS.md also moves that prose into `introduction.md`, but its closing message (`crates/create/src/command.rs:342`) only asks for a description in `project.md`. A project whose standards were in AGENTS.md would launch workers that never see them.

`crates/cli/README.md` has the same gap. It says prose moves to "the project introduction source" and never mentions `project.md` or who receives which file.

### 5. Handbook authors aren't told how a role is assembled (minor)

The author guide explains the two source files well. Its role instructions say only that a role "uses the same fields as a method". They don't say that context and catalogues are appended automatically, or that the role's own text should come first and avoid repeating them. A project role author could copy the map or tell the worker to read AGENTS.md, which brings back the main-session directions. One sentence in "Add to the handbook" would cover it.

## What held up

- **Links:** all 252 relative links in the ten generated roles resolve from their file locations, with no leftover directives or comments.
- **Separation:** `correctness.md` contains no worktree or principal-checkout directions beyond the map's description of `worktree-pool`.
- **Project roles:** they take the same assembly path, and the new unit test covers their deeper links, discovery rows and exclusion of main-session text.
- **Standards:** this repository's `project.md` gives root-relative paths to the guide, Rust and release standards, so those work from the prompt.
- **Older commits and explicit briefs:** the prompt's AGENTS.md fallback covers roles without embedded context.
- **Adoption:** keeping imported prose out of worker roles until someone sorts it is a sound default, and the newly staged setup test checks it.

## Limits

I read code and generated files. I ran no tests, gates, generator or worker launch, so I haven't confirmed that the generated files match a fresh `generate`. Findings 1 and 2 show what the prompt contains, not how often a worker would fail because of it. I did not review the shortened methodology changelog entry by entry, or the plan notes beyond the passages on this change.
