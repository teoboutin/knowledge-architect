# Correctness review of 63a6d5231..f30975dda

Question: does it work, and would the tests notice if it stopped?
Criteria: commit messages, CLI help and README, design@methodology@agent-definitions, design@check@agents-table.
Built and run at f30975dda in slot 1 (debug klarch). Trials in trial/, mutation script mut.sh, results mut.log.
I received the owner's global CLAUDE.md and AGENTS.md in context, and not the author's conversation.

## Verdict

The reported failures are repaired on their main paths, and the tests notice when each repair is removed.
Two repairs are incomplete (1, 2). Three smaller defects and one test gap follow. Nothing destroys work.

## Findings

### 1. Some links that work on a role page still stop generation, and the advice leads in a circle (demonstrated)

Where: `rebase` in crates/knowledge/methodology/src/handbook/definition.rs, hint in crates/knowledge/model/src/edition.rs.
Only `](target` is rewritten. Reference-style links and `](<target>)` are left alone, then refused.

Reproduce: project role `observer` whose source holds
    See [goals][g].

    [g]: ../../../../docs/goals.md
- `harness = []`: generate and check pass, so the link is right for the page.
- `harness = ["claude"]`: exit 2, ".claude/agents/knowledge-architect/observer.md:20 has an unresolved link to
  ../../../../docs/goals.md ... Links in a definition start at the project root. Repair the link in the source of the role."
- Following that advice (`[g]: docs/goals.md`): exit 2 again, now for handbook/roles/project/observer.md,
  with a hint about the discovery table.
- `[goals](<../../../../docs/goals.md>)` is refused in the same way.

Consequence: a project with such a role cannot generate. The design says "Rewrite them, or upgrading would stop at a
link that works today". The working remedy, an ordinary inline link written for the page or a `handbook:` link, is never
named. Line 20 is a line of the definition that was not written. The source line is 3.
The code comment accepts refusing unusual forms, so refusal may be a deliberate limit. The advice is wrong either way.
Range: the refusal predates it. The incomplete rewrite and the misleading hint were introduced by f477a5094.

### 2. `generate --staged` can still produce a commit in which every check stops (demonstrated)

Where: `index_staged` in crates/knowledge/check/src/commands/history/tree.rs calls `refuse_ignored`, which asks
`git check-ignore`. That reads .gitignore in the working tree, not the one in the index.

Reproduce, following the recovery message:
1. HEAD ignores `.claude/` and has no definitions. `generate --staged` refuses.
2. Edit .gitignore to `.claude/*` and `!.claude/agents/`. "Run again": `generate --staged` exits 0 and stages the definitions.
3. `check --staged` passes. Commit. `commits HEAD~1..HEAD` passes too.
4. Clone: `check` fails with 12 findings, "git tracks this file and the ignore rules also cover it".

Consequence: the commit is broken for CI and every other checkout while each local check approves it. The remaining
clue is an unstaged .gitignore. The message says to change the rule and never to stage it.
Range: the result was possible before. The new refusal, meant to prevent this state, misses it, and its message leads there.
Uncertain: reading ignore rules from the working tree is wider than this command (`check --staged` and `commits` missed it too).

### 3. A relative link in a role description is wrong or refused (demonstrated, low)

Where: `assemble` in handbook.rs passes the text to `rebase` but not the description.
f477a5094 says "A description can use the same placeholders and links as the text".
With `description = "Watch [goals](../../docs/goals.md)"`, which is right for handbook/README.md:
- claude alone: generate and check pass, and the definition carries `../../docs/goals.md`, which is wrong from the root.
  The model does not see links in the YAML header.
- with codex: exit 2, observer.toml:2 unresolved link.
- `docs/goals.md` instead: exit 2 for README.md. No relative link works with Codex. Placeholders and `handbook:` links do work.
Range: the behaviour is older. The promise is new. The page is the README here, so the base differs from the role page.

### 4. A link to the project root becomes empty (demonstrated, low)

`[all](../../../../)` becomes `[all]()` in the definition. generate and check pass, because an empty target is skipped.
Where: `from_page` returns an empty string. Range: introduced by f477a5094.

### 5. A doc comment moved to the wrong function (demonstrated, trivial)

crates/create/src/command.rs near line 497: `refuse_handbook_directory` was inserted between `refuse_overlaps` and its
comment. "`Err` where two destinations overlap ..." now documents the wrong function and `refuse_overlaps` has none.
The `# Errors` list of `new_component` also omits the new refusal. Range: introduced by f477a5094.

### 6. No test covers the recovery recipe (gap, low)

Changing the message to `!.claude/agents/` alone, which cannot work under an ignored directory, left the selected tests
passing. The recipe as shipped does work. Applying it in a test and generating would cover it.
Selection: tests init and setup of the cli, and the unit tests of methodology, check and model. I did not run the rest.
Related risk: `init` and first adoption refuse an ignored `.claude/` with only "make <path> visible to Git before setup",
so a new user does not get the recipe. That message is older than the range.

## What held

- Ignored `.claude/`: generate, generate --staged and check --fix all refuse and name the page. The staged route left
  the index as it was. The recipe then gives passing checks, once .gitignore is staged.
- Tracked and ignored files: both routes stop earlier and write nothing.
- Inline links: fragments, titles, images, several on a line, directories, sibling pages, handbook-src, fences in lists.
  An addition to a shared role, whose page has another depth, also resolves. Links in inline code are rewritten too (harmless).
- Backslashes and triple quotes reach the Codex TOML correctly escaped.
- `init` and `new-component` refuse SOURCE, OUTPUT and both definition directories, their children and `..` spellings.
  They allow `.claude/agents` and `.claude/agents/knowledge-architect-x`, which generation does not own.
- Dropping a harness retires its definitions. A stray file is reported with a warning that regeneration deletes it.

Mutations, each caught by a test: init refusal removed, definition directories left out of it, new-component refusal
removed, staged refusal removed, rebase disabled, rebase applied to generator links, raw description.
Survived: the recipe (6).

## Not established

- Case-insensitive file systems. On Linux `new-component .Claude/agents/knowledge-architect/x` is accepted.
- A component listed by hand inside an owned directory. My trials stopped at an incomplete model and deleted nothing.
- Whether a harness loads the definitions. No agent was run from the trial projects.
- The full test suite under mutation.

I searched the earlier work-*.md reports only after forming these findings. That search, by keyword, did not turn up 1, 2 or 4.
The slot is back at f30975dda with no changes, and no process of mine is running.
