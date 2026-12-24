# General review of native-delegation, 63a6d5231..f30975dda

Checkout: worktree pool slot 3 at f30975dda, clean before and after. Trials
under `trials/` here, with klarch 0.12.0 built from the slot. I started
without the authoring conversation. My context did hold the owner's personal
instructions file. I read the earlier reports and the plan after forming
the findings. Finding 9 of work-instructions.md had already noted the fact
behind finding 1.

Questions: (1) fitness for the people who use the tool, (2) whether the
moved interfaces can be changed later without understanding everything,
(3) whether code, messages, methods, roles and user documentation agree.

## Conclusion

No finding blocks the ordinary paths. The three defects the range set out to
repair in code are repaired. Repair 1, 2, 3 and 4 before integration: each is
a small text or comment edit. 5 to 7 are smaller.

## Question 1. Fitness for purpose

### 1. The README now contradicts the migration it documents (demonstrated in text, introduced by c9b07ce4b)

- crates/cli/README.md:417 now says "A CLAUDE.md keeps Claude Code from reading
  AGENTS.md. Move its content to the handbook sources and remove it". It
  replaced "If Claude loads a separate CLAUDE.md, import AGENTS.md from it".
- The same README, line 307, says that `setup --migrate` replaces the primer
  import in CLAUDE.md with `@AGENTS.md`. crates/create/src/setup.rs:231 does so.
- So the tool writes a CLAUDE.md that imports AGENTS.md, and the next section
  tells its owner that this file prevents AGENTS.md from arriving. Someone who
  followed the previous advice is told the same.
- setup.md:192 makes the same unqualified claim. That predates the range.
  work-instructions.md, finding 9, reported it false for an importing
  CLAUDE.md. The range repaired the other half of that finding and copied
  this half into the README.
- Consequence: unnecessary work and doubt for migrated projects, not a broken
  setup. Removal is harmless if the content is moved first.
- Uncertainty: I launched no harness. That Claude Code expands an import in
  CLAUDE.md is its documented behaviour as I know it and the premise of our
  own migration. native-agents.md does not record a probe of it. One would
  settle whether import remains an acceptable alternative.

### 2. The page that teaches how to write a role does not say it becomes an agent (demonstrated gap; from 573d28057, left by this range)

handbook/references/handbook.md (source bundle/authoring.md) is where the
methodology README and AGENTS.md send someone adding a role.

- Line 7: the generator owns AGENTS.md and "everything in the handbook
  directory". It omits the two agent directories. The range corrected this
  sentence in the README, the setup reference, the check README and the setup
  message, and missed this one.
- "A reference or role uses the same fields as a method." Roles also accept
  `agent`. The only user documentation of `agent` is the migration entry the
  range added to the changelog. On a clash, `generate` says "two roles name
  their agent observer" and does not name the field either.
- "The generator appends the shared project context, map and catalogues after
  the role." True of the page, not of the definition. The definition instead
  gets agent-opening.md and agent-conditions.md. Those say to write only in
  scratch unless given a pool slot, that the caller discards slot edits, and
  to deliver report.md. A project role meant to change files, such as one that
  ports importers, therefore gets an agent told not to. Nothing warns its
  author. The range tightened that condition.

### What withstood trial

| Case | Result |
| --- | --- |
| `init` with `.claude/` ignored | Refused before any write (see 4) |
| `init` over an existing CLAUDE.md, with the exception in place | Passes, CLAUDE.md untouched |
| Ignored `.claude/`, then `generate`, `check --fix`, `generate --staged` | All three refuse with exit 2. The printed exception works as written. |
| Adding `codex`, then dropping it | Definitions appear, then `check` reports them and `generate` removes them |
| A file of the project's own in our directory | Reported with the new advice to move it |
| `new-component` inside our directory | Refused, nothing written |
| Component written by hand into the manifest there | `check` and `check --fix` stop at a missing anchor, nothing deleted |
| Project role with relative inline links, title, fragment, directory link | Correct in page and definition |

## Question 2. Architecture

Mostly yes. Ownership still has one home in the model (`published`,
`DEFINITIONS`). `Harness::selected` removes a duplicated conversion.
`refuse_ignored` now serves both writers, which closes the cause of the
earlier staged defect. The new test in check/handbook.rs ties the two crates
that spell the directories, so adding a harness halfway fails a test.

### 3. A documentation comment now describes the wrong function (demonstrated, introduced by f477a5094)

crates/create/src/command.rs:497-499. `refuse_handbook_directory` was inserted
between `refuse_overlaps` and its doc comment. The comment "`Err` where two
destinations overlap ... The filesystem cannot show it before the run writes"
now documents the new function, and `refuse_overlaps` has none. The reason for
the overlap check is lost where its next editor looks. No gate can see this.
The `# Errors` list of `new_component` also omits the new refusal.

### 5. Smaller points (risks)

- `refuse_handbook_directory` compares exact case. `new-component
  .Claude/Agents/Knowledge-Architect/x` was accepted on Linux. The model
  already has `shadows_published` for file systems that ignore case, and
  `apply` uses that idea. I could not test macOS or Windows. The same gap
  existed in `init` before the range.
- `rebase` recognises links by hand and `navigation` in the model by a
  Markdown parser. Its comment says an unusual form is refused, and that held
  for every unusual form I tried. Inline code is the exception: a role that
  shows `` `[x](../y.md)` `` as an example gets
  `` `[x](.knowledge-architect/handbook/roles/y.md)` `` in its definition.
  Indented code blocks change too. Rare, and silent.
- `HARNESSES` became public, and `Harness::path` too, for one test. Both
  `HARNESSES` and `DEFINITIONS` are public arrays of length two, so adding a
  harness changes their type for outside callers. A slice would avoid it.

## Question 3. How the parts fit together

### 4. Two messages send the reader the wrong way (demonstrated)

**The message for a link in a definition** (model/src/edition.rs, added by
f477a5094): "Links in a definition start at the project root. Repair the link
in the source of the role." The code now does the opposite of what this
suggests. The source must be relative to the handbook page, and generation
rewrites it. In `trials/p1` a role with

    See [goals][g].
    [g]: ../../../../docs/goals.md

is right on its page, and `generate` exits 2 with that message. Writing
`docs/goals.md` as it suggests exits 2 again, now for the page. The same
happens with `[goals](<../../../../docs/goals.md>)` and with a link whose
target is on the next line. The way out is an inline link on one line,
relative to the page, and no text says so. The commit message and
delivering-instructions.md say rewriting keeps "a link that works today" from
stopping an upgrade. That holds for inline links only.

**The first message most adopters meet** still lacks the explanation the range
added elsewhere. With `.claude/` ignored, `init` answers only "make
.claude/agents/knowledge-architect/... visible to Git before setup"
(create/src/setup/adopt.rs, `visible`, which `setup --handbook` shares). The
obvious repair, an exception for that directory after `.claude/`, has no effect
in Git. `generate` and the changelog now explain this. The setup reference
only says to keep both directories out of the ignore rules.

### 6. The table for a missing role omits one cause for Claude Code (gap in the text, introduced by c9b07ce4b)

review.md, "What if the role cannot be launched". The Codex row names an
`[agents] harness` that leaves Codex out. The Claude Code row does not name
the same cause. In a project with `harness = ["codex"]`, which the README
offers, a Claude session is told to ask for "a session started in a checkout
that has them". No checkout has them.

### 7. Authority to launch an investigator is unclear (ambiguity, introduced by c9b07ce4b and f30975dda)

AGENTS.md now says "You may launch your harness's own agents for a mandatory
review without asking. Other paid workers still need permission."
investigate.md tells the session to launch the native investigator and says
nothing of permission. Read literally, each investigator now needs the
owner's leave. If that is intended, investigate.md should say so. This is for
the owner, whose ruling (Q1470) covered the mandatory round.

### Paths followed end to end

- **Ignored definitions.** Changelog, check finding, `generate`, printed rule,
  passing check. They agree, except `init` and `setup` (4).
- **A review, up to the launch.** review.md's table, `worktree take --at HEAD
  --agent correctness --agent observer` in a trial project, definitions present
  in each slot, a report in scratch, `worktree list`, `worktree release`. The
  report survived the release and a second take got another scratch directory,
  as review.md now says. A documentation-only project first has to ignore
  `target/`. The refusal explains it and setup.md mentions it.
- **My own launch.** The role told me to build before trusting a slot. The
  slot held klarch 0.11.0. My first build named a package that does not exist,
  and a pipe hid the failure. Checking the version caught it, and I discarded
  that output. The advice is worth keeping. My harness also discouraged
  writing this file, and the role settled that.
- The mandatory rule reads the same in AGENTS.md, review.md, contribute.md,
  plan.md and this repository's integration text. The exemption for a typo and
  the check of how parts fit are in the places the earlier review asked for.

## Coverage

- **Closely:** the whole code diff in create, check, model and methodology,
  the README, changelog and bundle diffs, the generated review.md, setup.md
  and handbook.md, and `goal@independent-review` as a criterion.
- **In part:** design and grounding changes, investigate.md, contribute.md,
  the plan (its status and review outcome) and the earlier reports. I read
  general and instructions in full, and did not read foundations, record or
  transcript beyond their openings.
- **Not done:** no agent was launched from a definition in either harness. No
  upgrade from an actual older binary, no `setup --migrate` run, no macOS or
  Windows. I ran no mutations and did not repeat the gates. Of the generated
  roles I read the general and investigator texts only.

Trials remain in `trials/p1` and `trials/p2`. No process of mine is running.
