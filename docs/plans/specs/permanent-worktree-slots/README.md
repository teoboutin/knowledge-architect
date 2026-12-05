# Permanent worktree slots: `klarch worktree` keeps a pool of detached worktrees per clone, and the installed text takes one wherever an agent works in a worktree

## Status and audience

This spec is the plan of the work that adds the command `klarch worktree`, which keeps a pool of
permanent detached worktrees, "slots", under git's common directory, leases one to each agent that
needs a worktree, and keeps each slot's build output between leases, so a reused slot builds
incrementally. The installed text then names the command wherever it tells a session or an agent
to make a worktree. It leaves the repository in a commit of its own, after its harvest and the
review before the merge, cited as `spec@plans@permanent-worktree-slots`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. The owner ruled the defaults D1 to D6 of the section "Defaults awaiting the owner", and
  Q3 of `thread@permanent-worktree-slots@slot-as-scratch-worktree`, after the review of this spec;
  no word of the owner is awaited.
- It was assembled from the transcript of one session. The discussion begins at the owner's pasted
  message that opens "I've got a proposal to improve the workflow on the review aspect", and ends
  at the owner's word on the last checkpoint table, "agreed on this table". Find the session by that
  opening message. It holds seven messages of the owner, the rounds below, each named by its
  opening words; "the reply to round n" is every message of the session between round n and round
  n+1.

| round | the owner's message opens with |
| --- | --- |
| 1 | "I've got a proposal to improve the workflow on the review aspect" (pasted) |
| 2 | "slot-persistence agreed" |
| 3 | "target-dir-sentence agreed to keep" |
| 4 | "slot-naming agreed on --kind" |
| 5 | "hmm call it worktree-pool" |
| 6 | "agreed on the change to scratch-in-command" |
| 7 | "agreed on this table" |

The threads and the arguments are in [deliberation](deliberation.md). The generated lines of the
discussion's record search are [the discussion's search](search/discussion-1.txt).

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, the work of a spec.

## Names

| name | what it is |
| --- | --- |
| the pool | the set of slots of one clone, under `<common>/klarch/` |
| slot | one permanent linked worktree of the pool, `<common>/klarch/worktrees/<n>`, `<n>` a number from 1 |
| `<common>` | git's common directory of the clone, what `git rev-parse --path-format=absolute --git-common-dir` prints; in a clone whose `.git` is a directory, that directory |
| lease | a slot's state between a `take` and its `release`: the file `<common>/worktrees/<id>/locked` exists, `<id>` the name git gave the slot's worktree record |
| take | `klarch worktree take`: leases one slot per agent named, at one commit, and prints the paths |
| release | `klarch worktree release`: ends the leases of one take, and leaves the slots and the scratch directories of that take as they are |
| kind | a word an agent's entry of a `take` may carry, such as `full`, which prefers a free slot whose last take had that word |
| take id | the name `take` gives one take, one batch of agents such as one review, under which its scratch directories sit (D2) |
| slot state | `<common>/klarch/slots/<n>`, the pool's own file per slot: its last take id, last kind, and the times of its last take and its last release (D3) |
| the closed issue | `the-review-s-worktrees-and-scratch-directories-are-made-by-hand`, which the commit that adds this spec deletes; it reads in the history as `path@elsewhere@docs/open-issues/the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md` at that commit's parent, which `git log --diff-filter=D -- <that path>` finds |
| scratch directory | `<common>/klarch/scratch/<take id>/<agent>/`, one per agent of a take |
| the pin | `-c core.excludesFile=/dev/null`, which `Invocation::run` in `path@git@src/invocation.rs` gives every git invocation of the library, per `design@git@per-user-ignore-file-pinned` |
| the review invariant | the bullet of `skill@knowledge-architect-review@review-invariants` that gives a subagent its own worktree, in `path@agent-skills@content/skills/review/SKILL.md` |
| the writer | the code that writes to stdout and ends a run with exit 2 on a closed stdout: `path@check@src/commands/output.rs`, its copies `path@query@src/output.rs` and `path@transcript@src/output.rs`, and the macro over `check`'s in `path@create@src/output.rs`, per `design@knowledge-architect@a-copy-of-the-writer-per-crate` |
| the scout | `agent@knowledge-architect-code-split-scout`, dispatched in the reply to round 3 |
| the probe | one agent dispatched in the reply to round 2 to try its tools in a probe slot under this repository's `.git/` |
| the search | the record search of the discussion, the saved workflow `knowledge-architect-record-search`, run on the draft in the reply to round 3, its verdicts answered in the reply to round 5 |
| P1 to P8 | the causes of the premortem, section Premortem |

## What the work is

**What exists today, at each site the work touches:**

- **The review invariant** gives every subagent that judges a commit and runs tests, a mutation,
  the checker or a built program its own worktree, made by the dispatcher as
  `git worktree add --detach <path> <commit>`, "at a path outside the project, or under a path its
  ignore rules cover", and removed with `git worktree remove <path>` once the subagent's findings
  have their outcomes; a scratch directory distinct for each subagent; and, in a Rust project,
  `CARGO_TARGET_DIR` set by the subagent to a directory inside its worktree that the project's
  ignore rules cover. No command makes either. Each such worktree builds from an empty target
  directory: one cold build per subagent per review.
- **Other installed texts that tell a session or an agent to use a worktree**, found with
  `grep -rn worktree crates/agent-skills/content`: the skills
  `path@agent-skills@content/skills/development/SKILL.md` (the adversarial reviewers' briefs, "its
  own worktree"), `path@agent-skills@content/skills/planning/SKILL.md` (the design-record auditor
  "a worktree of its own detached at it", in its section on cutting steps) and
  `path@agent-skills@content/skills/project-audit/SKILL.md` (the argument `worktrees` of each audit
  workflow, "the directory under which the run creates the worktrees", in its three argument
  tables, and the sentence that removes the run's worktrees once the pass's findings have their
  outcomes); the eight agents `adversarial-reviewer.md`, `code-claims-reviewer.md`,
  `routing-reviewer.md`, `standing-state-reviewer.md`, `spec-first-reviewer.md`,
  `design-record-auditor.md`, `tripwire-auditor.md` and `workflow-auditor.md` under
  `path@agent-skills@content/agents/`; and the three saved workflows `design-record-audit.js`,
  `tripwire-audit.js` and `agentic-workflow-audit.js` under `path@agent-skills@content/workflows/`,
  whose agents run `git worktree add --detach` under `args.worktrees`.
- **This repository's root CLAUDE.md**, `instructions@git-workflow` point 2: "To test a previous
  state of the project, create a worktree in a place where it pollutes nothing, such as the
  worktrees directory under .claude, which is ignored. Remove the worktree and its branch once
  done."
- **The `git` library**: `path@elsewhere@crates/git/src/git.rs` is the crate's one module, 2300 lines (`wc -l`),
  past one read: a Read of it is refused by the Read tool's cap on tokens, the size signal for a split of
  `design@agent-skills@module-split-guidelines`. The issue that recorded it,
  `git-rs-is-past-one-read`, of kind `design`, closes on this spec's branch, since the spec decides
  and schedules the split. What it held: three earlier works changed the file's code and made no
  split, each argued in its commit: the pass that documented every public item, "[git] Every public
  function that returns a `Result` states its errors", which changed no code; the work that held
  each test's scratch directory in a guard of `tempfile`, whose commit "[clippy] A test or a tool
  that calls `std::env::temp_dir` fails the clippy gate, which names the guard to hold instead"
  argues no split; and the work that ran the gates on Windows and macOS, which replaced one call of
  `named_to_git` per site, argued in "[model, check, query, create, xtask] A project-relative path
  is printed with slashes on every system, by one function of the model". Its signal against a
  split: `git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation`, makes one module the owner of git, so a split
  that spread git over two modules would leave it with no owner, and a split that keeps one owner
  is not excluded. `Invocation` (the struct and its
  builder methods, `git`, `REPOSITORY_VARIABLES` and the private `run`) is where the environment of
  every invocation is set: the pin, and the removal of the repository variables. `Invocation::code`,
  `env`, `stdin` and `paths` are `pub(crate)`, so a tool outside the crate cannot read git's exit
  code as an answer. `main_worktree_path` asks `--git-common-dir`, and answers `None` where git
  cannot say. `ignores` answers whether one path is ignored, by `git check-ignore -q` under the pin,
  so by the project's ignore files and the clone's `.git/info/exclude`, and returns git's reason as
  an `Err` on a failure. `gitignore_files_cover` answers whether the `.gitignore` files alone cover
  a path, the same on every clone, so it counts no rule of `.git/info/exclude`: it is not the
  question of the refusal of `thread@permanent-worktree-slots@clean-under-the-pin`, whose rules
  include that file. No function adds, detaches, cleans, locks, unlocks, removes or prunes a
  worktree.
  `index_differs_from_head` answers for the index, with `diff --cached --quiet`, not for the work
  tree. The library keeps `GIT_INDEX_FILE` for every invocation, per
  `design@git@index-file-variable-kept`; `init`, in `path@create@src/command.rs`, refuses to run
  with it set.
- **The binary**: `path@cli@src/cli/mod.rs` declares `transcript`'s arguments in the submodule
  `path@cli@src/cli/transcript.rs` (`mod transcript;`); `path@cli@src/main.rs` lists by hand every
  library the binary links, in three lists (the component directories, the `Library` entries and
  the package names), per `issue@cli@the-linked-libraries-are-listed-by-hand`;
  `path@cli@tests/public_paths.rs` holds every public path of the facade; the test
  `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` in
  `path@testing@tests/binary.rs` asserts the `cargo clean -p …` line that names every linked
  package; the crate comment of `path@cli@src/lib.rs` and the opening of `path@cli@README.md` name
  by hand the crates that hold a command's logic, `check`, `query`, `transcript` and `create`, and
  the README's table of exit codes lists each command's outcomes, per `principle@exit-code-ladder`.
  `cli::run` hands every command but `init` the located project, per
  `design@cli@init-is-handed-over-before-a-project-is-located`.
- **The release**: `path@knowledge-architect@.github/workflows/release.yml` spells the published crates in two `for c in`
  lists, and the comment above the publish loop states the order, the sites
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` names; `path@xtask@tests/workflows.rs`
  holds the same list in two places.
- **The task, as the closed issue recorded it**, in ten sessions from 2026-10-31 to 2026-11-25:
  - six of them made the worktrees and scratch directories of a review by hand or by shell loops;
  - reviewers built cold, at 0.7 to 2.3 GB each;
  - two disk failures: twelve reviewers under /tmp met a per-user quota, on which two mutations
    read `caught` and one test run could not finish; eleven reviewers on a shared tmpfs met its
    quota, and three met build failures. The closed issue gave both two causes that are already
    handled: the location, /tmp, which the owner's user-level instructions exclude, and the
    directories the test helpers left there, which a test no longer leaves, per
    `design@knowledge-architect@scratch-removed-by-a-guard`;
  - of 15 reviewers of one session, the first met the refusal of
    `design@check@a-foreign-build-is-refused` with the release binary built in the main checkout,
    and two ran no checker: the sentence on `CARGO_TARGET_DIR` is the subagent's act, read by the
    dispatcher, so a brief that omits it leaves the reviewer without it;
  - eleven reviewers building at once, each at cargo's default job count on a machine of 30 GB of
    memory and 32 cores (`free -g`, `nproc`), while the owner's other processes ran, ran it out of
    memory and it restarted; after the restart, with those processes stopped and
    `CARGO_BUILD_JOBS=3` per reviewer, the eleven finished;
  - the builds left in one session's scratch directory came to 32 GB.

  The closed issue also ruled out one target directory shared by every worktree: where every
  target is tied to its checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`,
  a shared directory costs a rebuild at each switch between checkouts and a wait on the build lock.
  The owner took the task in at an intake. This spec schedules it, and the commit that adds it
  closes that issue.

**Outside the work:**

- The saved workflow that runs the review before a merge,
  `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge`: the owner plans to design
  it, and it will call `take`, or take its output as `args`, per
  `thread@permanent-worktree-slots@dispatch-shape`.
- The harness's own `isolation: "worktree"`, which makes its worktrees itself under
  `path@agent-config@worktrees/`: the harness, not this project, chooses that path.
- Durable branch work, where commits are made: a slot is detached and `take` resets it, per
  `thread@permanent-worktree-slots@slot-users`.
- A project that is not a Rust project: `goal@serves-one-kind-of-project` serves Rust projects, so
  `take` prints Cargo's variables, per `argument@permanent-worktree-slots@arg-38`.
- A split of `path@testing@tests/binary.rs`: one line of it changes, and a move beside it would
  hide that line, since step 4 puts its tests of `klarch worktree` in a file of their own; the weighing passes to the next work that changes the file, which step 4 records
  in `issue@testing@binary-rs-is-past-one-read`.
- A split of `path@agent-skills@content/skills/planning/SKILL.md`, past one read: this work edits
  one clause of it, and a move beside the clause would hide it;
  `issue@agent-skills@the-planning-skill-source-is-past-one-read` records it.
- Lead 4 of `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges`,
  narrowing `design@knowledge-architect@checker-asks-git-through-the-crate` to the questions a
  verdict depends on: the pool asks git through the crate under either rule, so nothing in this
  work rests on it.
- A mutant's build that a slot keeps across leases,
  `issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run`: a slot keeps its
  `target/`, so a binary a mutation run built stays the mutant's until the next build, now in the
  next lease's slot too. The restore writes the source fresh, so the next cargo build recompiles;
  only a binary called without cargo runs the mutant, which the issue's closing shapes answer
  whatever worktree holds the target. Step 3 adds the slot case to the issue's details.
- Whom the `git` library serves beyond its callers, and that no tool needs a wrapper of git of its
  own: `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`. The
  pool adds a caller under `principle@an-operation-in-git-s-terms-is-the-library-s`, which admits a
  function by what it says of a repository, never by which tool calls it.

## What is already decided

**The decisions this work rests on and does not argue again:**

- `goal@tasks-a-tool-does-better-are-the-tool-s` and `goal@generic-tools-and-procedures-are-shipped`:
  the task follows from a commit and a list of agents with no judgement, and the owner took it in.
- `goal@serves-one-kind-of-project`: Rust projects alone, so Cargo's terms are in scope.
- `skill@knowledge-architect-review@review-invariants`: one detached worktree per subagent, never
  the live tree; distinct paths and scratch directories; build output inside the worktree.
- `design@knowledge-architect@a-build-is-tied-to-its-checkout`: a fixed slot path keeps the tie's
  value constant, so a reused slot builds incrementally.
- `design@agent-skills@a-scratch-directory-per-subagent`, `design@agent-skills@report-written-through-the-shell`,
  `design@agent-skills@agents-write-in-scratch`.
- `design@agent-skills@workflow-runs-the-worklist`: a saved workflow's script runs no command and
  touches no file; a step that runs one is an agent.
- `design@agent-skills@one-run-pass`: an audit run creates the worktrees of its agents itself, by a
  setup agent where the agents follow from the preflight.
- `principle@an-operation-in-git-s-terms-is-the-library-s`, `principle@exit-code-ladder`,
  `principle@printed-paths-with-slashes`.
- `design@git@per-user-ignore-file-pinned`, `design@git@repository-variables-dropped`,
  `design@git@failed-git-is-an-error`.
- `design@knowledge-architect@one-program-for-the-tools`, `design@knowledge-architect@cli-crate`,
  `design@cli@command-parsing-home`, `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`,
  `design@knowledge-architect@api-facade`, `design@knowledge-architect@version-lockstep`.
- `design@knowledge-architect@no-operation-loses-content`, which binds a checkout that holds work.
- `rejected@mutate@worktree-holds-the-mutation`: this work proposes no mutation in a worktree. Its
  exclusion of a reviewer's worktree is rewritten at the harvest, in the table below.
- `goal@the-owner-decides`: the owner decides every action that cannot be undone. `prune` deletes
  take directories that may hold a report's only copy, and `release --force` ends another take's
  lease, after which the next `take` resets that slot under a holder that may still run. So the
  installed text never instructs a session to run either: each is run by the owner, or on the
  owner's word.
- `principle@ask-by-reliance` and `design@agent-skills@asks-stated-in-installed-text`: the
  refusal of `thread@permanent-worktree-slots@clean-under-the-pin` relies on a property of the
  target project, and ships no other mode, so its head states the ask and the setup skill lists it.
- `design@mutate@record-lives-in-the-git-directory`: a mutation run's record lies in the git
  directory of the worktree it ran in, which `git worktree remove` deletes with the slot.
- `design@knowledge-architect@post-merge-platform-read`: Windows and macOS do not block the merge,
  and their run is read after it.

**The decisions this work reverses or rewrites, with every text the change repairs.** The texts
are those `cargo klarch show` lists as referencing each decision, and those a grep of its wording
returns (`one module`, `three sites`, `copy of the writer`, `removed once the test`,
`temporary testing`, `scratch worktree`, `for the checker's tools`, `wraps git for`, `three kinds`,
`the project wrote`, `loses nothing`), run at the commit this spec is written on, outside
docs/plans/. A referencing text the table does not name was read and stays true after the change.

| decision | change | texts repaired, and where |
| --- | --- | --- |
| `git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation` | rewritten, its slug renamed: every git invocation goes through `Invocation`, the one owner of the process, in a module of its own; the operations sit in modules by domain (`thread@permanent-worktree-slots@git-rs-split`) | step 1: the module comment of `path@elsewhere@crates/git/src/git.rs`, "Every git invocation of the library, in one module", moved with `Invocation`; the sentence of `path@git@CLAUDE.md` that names `Invocation` in that file; `register@create@design`, "is asked through `path@elsewhere@crates/git/src/git.rs`", re-pointed with the other spellings of the file's name; `issue@git@the-git-library-s-failure-contracts-on-one-branch`, "how one module of the `git` crate builds an invocation or reads its answer", re-pointed to the modules that do each. Harvest: the head itself; `design@knowledge-architect@checker-asks-git-through-the-crate` (its body and its `**Relies on:**` item, argued again against the successor); `design@agent-skills@module-split-guidelines` in `path@agent-skills@docs/design/development.md` and the `%%` comment of `path@agent-skills@fragments/module-split.md`, which cite it as the shape of one module owning one external effect, true of the successor, re-pointed |
| `design@knowledge-architect@git-crate` | rewritten: the crate serves the checker's tools and `worktree-pool`; its own tests sit beside its modules, not "its one module" | step 2: `path@git@README.md`, "the checker of a project's documents asks git through it today", and its section on what the library asks, `path@git@CRATES-IO.md` and the `description` of `path@git@Cargo.toml`, each naming the worktree operations and `worktree-pool`. Harvest: the head; `principle@an-operation-in-git-s-terms-is-the-library-s` (cites it as its premise; read again, its argument unchanged); `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`, whose count of the crates that ask git through it, its quotation "for the checker's tools" and its statements on `transcript` are brought to the new list; `issue@git@arguments-reach-git-unchecked`, read again, true; the rows of the git crate in the root `README.md` and `CLAUDE.md` say "for the tools of knowledge-architect", true after the change |
| `design@knowledge-architect@checker-asks-git-through-the-crate` | a member added, which its argument covers as it covers `transcript`'s question that moves no verdict: `worktree-pool` asks git through the crate alone | harvest: the head; `issue@git@tools-run-git-past-the-wrapper`, "binds the library code of the checker's tools alone", brought to the new member, and told that `git_path` offers the `rev-parse --git-path` that `path@mutate@src/harness.rs` runs itself; `path@git@CLAUDE.md` names the head and stays true |
| `design@knowledge-architect@scratch-worktree-outside-git-rules` | restated (`thread@permanent-worktree-slots@slot-as-scratch-worktree`): a scratch worktree is "removed, or reset by the next `take`, once the test is done", so a slot is one; the scope stays the owner's, and the owner ruled the slot into it in round 6 | step 5, in one commit: the head itself, and the root `CLAUDE.md` sentence of `instructions@git-workflow` that restates it, and its point 2 sentence on testing a previous state, so the restatement never says more than its home. Harvest: `path@knowledge-architect@docs/design/reaching-main.md`, the two heads that cite it (a scratch worktree holds no work), read again and true; `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` (a worktree holding durable work is no scratch worktree), read again and true |
| `design@knowledge-architect@a-copy-of-the-writer-per-crate` | rewritten (`thread@permanent-worktree-slots@writer-copy-count`): `worktree-pool` holds a fourth copy, and the cost is one reason at four sites | step 3: the new copy's module comment cites the head, and the module comment of `path@check@src/commands/output.rs`, "`query` and `transcript` each hold a copy of this writer", names the fourth. Harvest: the head; the module comments of the copies of `query` and `transcript`, "A copy of the writer of `check`", and `path@query@CLAUDE.md` and `path@transcript@CLAUDE.md` stay true |
| `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | rewritten in place, its slug kept (`thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q3): what the project wrote is every byte of its tree but four kinds, the fourth the bytes of a pool slot outside the commit it was taken at, written under an earlier lease of the pool; its list of what the rule admits gains `take`'s clean, and its argument gains the argument for the fourth kind | step 3, in the commit that builds `take`'s clean: the principle in `path@knowledge-architect@docs/principles/the-tools.md`, its sentence "every byte of its tree but three kinds", its list "What the rule admits today", and its argument. Read and true after the change, since each concerns a kind of byte the amendment leaves as it is: `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently` (its reading of what the project wrote, a file of the installer's namespace), `rejected@create@init-refused-outside-a-repository-root`, the two heads of `path@model@docs/design/changelogs.md` that rely on it, a hand-written changelog and a file at the assembled path, with the comments of `path@model@src/changelogs/refusal.rs` and `foreign_root_homes` in `path@model@src/tree.rs`, the two heads of `register@mutate@design` that cite it, a restore and a recovery record, and `issue@mutate@a-repeated-text-cannot-be-replaced-at-one-of-its-occurrences`. Harvest: the incumbent's reading, a slot's untracked bytes counted as the project's, judged for `register@knowledge-architect@rejected` by the reversal check, as Q3 (B) |
| `design@agent-skills@local-file-one-per-main-checkout` | rewritten to the measured result of the claim of step 4: its sentence on a slot, which the session assumed, states what a `claude` session started in a slot loads; a miss reopens the head under `skill@knowledge-architect-design` | harvest: the head; the agent-configuration skill's bullet on worktrees in `path@agent-skills@content/skills/agent-configuration/SKILL.md` and the workflow auditor's corpus, read again against the result |
| `rejected@mutate@worktree-holds-the-mutation` | its exclusion rewritten, the entry kept `live`: "The worktrees an isolated reviewer runs in ... discard their mutations with the worktree" is false of a slot, which persists | harvest: the sentence states that a slot holds committed work, and that `take` and `prune` skip a slot with tracked changes or a mutation record, so no mutation's only copy is lost (`thread@permanent-worktree-slots@take-resets-slot`); whether the pool removes the build cost the entry rests on, which "reopens the entry", is the later proposal's, per "Later consequences" |

**The heads this work or its harvest touches without reversing or rewriting them**, drawn from the
references `cargo klarch show` lists for each decision above and from a search of the design homes
and the principles home for every entry that enumerates the crates, the commands or the Components
that this work adds to, and for "`init` alone refuses":

- `design@knowledge-architect@api-facade`: names the crates that are facades, and
  `design@knowledge-architect@facade-role-modules-per-kind-of-use` names `query`, `transcript`,
  `create`, `git` and `cargo-reader` as crates no extension is written against; `worktree-pool`
  joins both lists.
- `design@check@checker-directories-are-compiled-in`: names the Components whose string literals
  the binary reads as data; `worktree-pool` joins them.
- `design@cli@the-commands-are-a-library-module`: lists the commands; `worktree` joins them.
- `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`: names the crates
  `query`, `transcript` and `create`; `worktree-pool` joins them.
- `design@knowledge-architect@partial-publish-rerun`: the publish order; `git` before
  `worktree-pool`, and every crate before `cli`.
- `design@git@index-file-variable-kept`: "`init` alone refuses it"; the worktree functions of the
  library refuse it too, on the argument that already admits `init`: neither belongs to a commit.
- `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`: "Two other crates
  print a path", `transcript` and `mutate`; `worktree-pool` joins them, its paths absolute, under
  `<common>`, and printed as the system writes them, per `principle@printed-paths-with-slashes`.
- `design@agent-skills@component-cut-grounds` in `path@agent-skills@docs/design/components.md`:
  names the writer's copy "in `check`, `query` and `transcript`"; `worktree-pool` joins them.
- `principle@exit-code-ladder` and `principle@an-operation-in-git-s-terms-is-the-library-s`: each
  `**Constrains:**` list gains `worktree-pool`, a member each argument covers.
- `principle@a-refusal-by-arguments-writes-nothing` and `principle@one-question-one-command`: each
  `**Constrains:**` list names the crates that hold a command's logic, `query`, `transcript` and
  `create` among them, and gains `worktree-pool`, whose four verbs are commands of
  `cli::Command`, as `query`'s are.
- `principle@nothing-of-a-project-is-compiled-in`: its `**Constrains:**` list names every shipped
  crate, and gains `worktree-pool`, which compiles in its own directory and package name as every
  linked library does.

The design-record auditor judged the heads of the first six bullets, and the two principles of
the ninth, against the rules on design heads, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says; step 6 brings to the rules the
five it found non-conformant, and names the three it found conformant. The review of this spec
added `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`,
`design@agent-skills@component-cut-grounds`, `principle@a-refusal-by-arguments-writes-nothing`,
`principle@one-question-one-command` and `principle@nothing-of-a-project-is-compiled-in`, which
step 6 has the auditor judge as it judged the others, before its other work.

**The verdicts of the discussion's search whose outcome changed something.** The search graded the
entries of a selection of 281 of the record's 1388 entries and gave 12 act verdicts, the verdict
files' count, every verdict but `constrains` or `touches` with the action `respect` or `none`; 182
of the 281 entries got a verdict other than `unrelated`, each a line of
[the discussion's search](search/discussion-1.txt).

| entry | verdict | outcome |
| --- | --- | --- |
| `the-review-s-worktrees-and-scratch-directories-are-made-by-hand` | closes | closed by the commit that adds this spec; its closing shape, worktrees removed after each review, is a losing alternative, `thread@permanent-worktree-slots@slot-persistence` |
| `git-rs-is-past-one-read` | trigger met | answered by `thread@permanent-worktree-slots@git-rs-split`, which decides the split and schedules it at step 1; the issue closes on this spec's branch, and what it held is in "What the work is" |
| `git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation` | conflicts | rewritten at the harvest, above |
| `design@knowledge-architect@git-crate` | conflicts | rewritten at the harvest, above |
| `design@knowledge-architect@checker-asks-git-through-the-crate` | conflicts (widens) | a member its argument covers, recorded directly at the harvest |
| `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | constrains, respect | the checkpoint of the reply to round 6 marked it met by `thread@permanent-worktree-slots@slot-as-scratch-worktree`, which was false as the principle stood, since `take`'s clean deletes untracked files written in a slot under an earlier lease; the review of this spec held it, the session put it to the owner as Q3, and the owner chose (A), the session's recommendation: the principle gains a fourth kind, amended at step 3 |
| `design@knowledge-architect@scratch-worktree-outside-git-rules` | conflicts | opened `thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q1, put to the owner since the head's scope is the owner's; the owner ruled (a), the session's default, in round 6 |
| `design@knowledge-architect@a-copy-of-the-writer-per-crate` | conflicts | opened `thread@permanent-worktree-slots@writer-copy-count`, Q2, a fork; the owner approved the session's default, a fourth copy, in round 6 |
| `design@agent-skills@one-run-pass` | conflicts | `thread@permanent-worktree-slots@dispatch-shape` refined: in an audit workflow the run's own setup agent runs `take`, which keeps the head |
| `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` | trigger met | lead 4 stays open; nothing in this work rests on it |
| `issue@testing@binary-rs-is-past-one-read` | trigger met | no split, per "What the work is"; step 4 records the instance in the issue |
| `issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript` | worsens | a material finding against `thread@permanent-worktree-slots@scratch-in-command`, reopened in the reply to round 5 and answered there: `take` deletes no scratch directory, so the scratch file, a workflow's only copy of its reports, stays until `prune` |
| `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | worsens | the pool's four commands print and return their code, and the fourth copy of the writer is one more site the issue's fix removes; step 3 adds `worktree-pool` to the sites the issue names. The rival the verdict names, the pool's functions returning data from the start for another crate to print, contradicts `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`, which this work rests on and does not reverse |
| `design@git@index-file-variable-kept` | constrains, with a searcher's point | the worktree functions refuse `GIT_INDEX_FILE`, `argument@permanent-worktree-slots@arg-42` |
| `design@git@per-user-ignore-file-pinned` | constrains, with a searcher's point | the ignore rules that count for `take` are the project's and the clone's `.git/info/exclude`, `argument@permanent-worktree-slots@arg-43` |
| `principle@ask-by-reliance` | constrains, respect | the head of `thread@permanent-worktree-slots@clean-under-the-pin` states the ask, and step 5 adds it to the setup skill's list |
| `goal@the-owner-decides` | constrains, respect | `prune` and `release --force` are the owner's, or run on the owner's word, as above |
| `design@mutate@record-lives-in-the-git-directory` | constrains, respect | `take` and `prune` skip a slot with tracked changes or a mutation record, and report it |

**The `touches` verdicts where the work adds a site of the entry's subject**, each `respect`:

| entry | outcome |
| --- | --- |
| `issue@check@a-declared-command-with-a-quote-breaks-the-installed-workflows` | step 5 adds `{{command}}` inside the quoted literals of the three audit workflows, sites of the issue's form; step 5 names them in the issue |
| `issue@agent-skills@the-installed-shell-commands-assume-a-posix-shell` | the `export` of `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS` a brief gives is one more site; step 5 names it in the issue |
| `issue@git@arguments-reach-git-unchecked` | `take --at` hands a caller's revision to `commit_of`, which reads a revision that starts with `-` as a revision, never as an option; step 3 names the caller in the issue; the worktree functions receive the SHA `take` resolved and the pool's own paths |
| `issue@git@rev-parse-answers-none-for-every-git-failure` | `take` resolves `--at` once, before any write, with `commit_of`, which fails with git's reason, never with `rev_parse` |
| `issue@git@paths-are-decoded-outside-the-listings` | `common_dir`, `git_path` and the directory `lock_worktree` asks of `git rev-parse --git-dir` decode git's answer from bytes, as a path, through the decoder the listings share, and add no site |
| `issue@git@the-ignore-match-follows-the-case-of-the-disk` | the refusal asks through `ignores`, an existing site, and adds none |
| `issue@knowledge-architect@command-output-is-not-declared-a-contract` | `take --json` is read by briefs and a workflow's `args`; step 3 names it in the issue as an output the installed text reads (D4) |
| `issue@knowledge-architect@no-head-states-which-public-items-a-consumer-may-rely-on` | the new crate's items and the `git` library's new functions are public items of the issue's question; nothing in this work rests on its answer |
| `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` | step 3's `README.md` of the new crate states the ask its refusal relies on, and step 5 adds it to the setup skill's list |
| `issue@check@the-tests-read-the-machine-s-git-configuration` | the tests of steps 2 and 3 over scratch repositories are sites of the issue; each step names its helper in the issue |
| `issue@agent-skills@a-dispatched-agent-can-hand-back-while-its-own-agents-run` | the dispatch runs `release` once every finding has its outcome, after every agent of the take returned; nothing more |

## Criteria

### A tool does the task, which the owner took in `##tool-does-the-task`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`, and the owner's take-in recorded
in the closed issue. Satisfied by `thread@permanent-worktree-slots@dispatch-shape` and
`thread@permanent-worktree-slots@pool-component`.

### One detached worktree per subagent, never the live tree, distinct paths, build output inside the worktree `##review-invariant-kept`

Binding. Source: `skill@knowledge-architect-review@review-invariants`. Satisfied by
`thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@take-resets-slot`
and `thread@permanent-worktree-slots@target-dir-sentence`.

### A tool's writes lose nothing the project wrote `##writes-lose-nothing`

Binding. Source: `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, as this work amends
it, per `thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q3. Satisfied by the amended
principle, whose fourth kind is the only kind of byte `take`'s clean deletes: the bytes of a slot
outside the commit it was taken at, written under an earlier lease; by
`thread@permanent-worktree-slots@take-resets-slot`, which skips a slot with tracked changes or a
mutation record; and by `thread@permanent-worktree-slots@scratch-in-command`, under which `take`
deletes no scratch directory.

### The build tie holds a constant value per slot `##build-tie-constant`

Binding. Source: `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A cargo started in
the slot also reads the Cargo configuration files of its parent directories, the nearer file
winning for one key. Satisfied by the fixed slot paths of `thread@permanent-worktree-slots@pool-location`.

### It works on Linux, Windows and macOS `##three-systems`

Binding. Source: the CI that runs the gates on the three systems, per
`design@knowledge-architect@other-systems-on-each-pull-request`. Satisfied subject to P5: the
tests of steps 2 and 3 run in the gates on the three systems. Windows and macOS run in a
workflow that does not block the merge, so the merge does not wait for them: the session that
merges reads their run on the last head after the merge, and a failure gets a fix branch or an
issue entry, per `design@knowledge-architect@post-merge-platform-read`.

### Disk use stays bounded and visible `##disk-bounded-and-visible`

Weighed. Source: the closed issue's instances, the cold build of 0.7 to 2.3 GB per reviewer and
the 32 GB of builds left in one scratch directory; its two disk failures had causes already
handled, per "What the work is". Satisfied by
`thread@permanent-worktree-slots@slot-pruning` and P2's clause in
`thread@permanent-worktree-slots@slot-lease`.

## New names, in one place

The names of functions and types below are illustrations of the shape, which the implementer may
change; the paths on disk, the command's verbs and the package name are decided, and the flags,
the take id and the output are the ruled defaults D1, D2 and D4.

```text
# The pool, on disk
<common>/klarch/worktrees/<n>/            a slot, <n> = 1, 2, ...; git's record of it is <common>/worktrees/<id>/
<common>/worktrees/<id>/locked            the lease: git's own lock file, created exclusively, in the
                                          directory `git rev-parse --git-dir` names in the slot
<common>/klarch/slots/<n>                 the slot state (D3)
<common>/klarch/takes/<take id>           the take record: its time, its agents and slots, its release time (D3)
<common>/klarch/scratch/<take id>/<agent>/   one scratch directory per agent of a take
<slot>/target/                            the target directory `take` prints for CARGO_TARGET_DIR

# The command, declared in crates/cli/src/cli/worktree.rs (new); the flags are D1
klarch worktree take --agent <name>[=<kind>]... [--at <commit>] [--json]
                          one slot per agent, at one commit, HEAD of the worktree it runs in by default
klarch worktree release <take id> [<slot>...]
                          every lease of that take, or the named slots of it
klarch worktree release --force <slot>...
                          the named slots' leases, whatever take holds them; the owner's, as the decided design says
klarch worktree list [--json]
                          each slot: lease holder and age, last take, last kind, last use, target size;
                          each take directory and its age
klarch worktree prune --unused-for <days>
                          free slots and take directories unused for that long; the owner's
WorktreeArgs, WorktreeVerb, WorktreeTakeArgs, WorktreeReleaseArgs, WorktreeListArgs,
WorktreePruneArgs        cli, crates/cli/src/cli/worktree.rs, re-exported from cli::

# The Component worktree-pool, crates/worktree-pool/ (new), package knowledge-architect-worktree-pool
take, release, list, prune     the typed functions of the commands, crates/worktree-pool/src/
output.rs                      the fourth copy of the writer
MUTATE_RECORD                  "knowledge-architect-mutate", the record's name in the git directory
component_dir, CRATE_DIR, PACKAGE   as every linked library holds them (existing pattern: crates/git/src/lib.rs)

# The git library, after the split of crates/git/src/git.rs (modules: the mapping table "The items of git.rs and their modules")
src/invocation.rs   Invocation, git, REPOSITORY_VARIABLES, run, shown, and the decoders and the path
                    spellings the modules share (moved, no change)
src/repository.rs, src/listing.rs, src/history.rs, src/snapshot.rs
                    the existing operations by domain, each with its tests (moved, no change)
src/worktree.rs     the worktree operations (new), each refusing GIT_INDEX_FILE:
  common_dir(root) -> io::Result<PathBuf>               fails loudly, unlike main_worktree_path
  add_detached_worktree(root, path, commit)             commit: the SHA take resolved
  detach_at(slot, commit)                               git checkout --detach <commit>
  tracked_differs_from_head(slot) -> io::Result<bool>   work tree and index against HEAD
  clean_untracked(slot)                                 git clean -fd under the pin
  git_path(slot, name) -> io::Result<PathBuf>           git rev-parse --git-path <name> in the slot
  lock_worktree(slot, holder) -> io::Result<bool>       exclusive create of `locked`; false if it exists
  unlock_worktree(slot)
  remove_worktree(root, path), prune_worktrees(root)

# Existing names the work uses
Invocation::code, main_worktree_path, index_differs_from_head, init_repository   crates/git/src/{invocation,repository,snapshot}.rs
ignores(root, path)    whether one path is ignored, under the pin: the question of the refusal
commit_of(root, revision)   resolves `--at` to one commit, failing with git's reason
```

## Decided design

Every condition below is decided; the shapes in fenced blocks are illustrations, not interfaces.
A condition marked with a label `D<n>` is a default of the session, which the owner approved after
the review of this spec: the session's choice, listed and marked as ruled in the section "Defaults
awaiting the owner".

### Slots persist between takes

From `thread@permanent-worktree-slots@slot-persistence`. A slot is never removed at the end of a
review: `release` ends the lease and leaves the slot, its `target/` and its scratch directories.
Argument: the rival costs one cold build per agent per review, 0.7 to 2.3 GB each in the closed
issue's instances, and the disk a slot holds is spent during a review in any case, so persistence
adds no disk the rival does not use at the peak; it removes the build time.

- Slots persist between takes. Rival: a worktree made and removed at each review, the closed
  issue's shape. Defeating fact: the rival rebuilds cold every time, and spends the same disk at
  the peak of a review.

### The pool sits under git's common directory

From `thread@permanent-worktree-slots@pool-location`. Slots are `<common>/klarch/worktrees/<n>`,
the scratch directories `<common>/klarch/scratch/`, and the pool's own state
`<common>/klarch/slots/` and `<common>/klarch/takes/` (D3). `take` finds `<common>` from any
worktree of the clone with the `git` library's `common_dir`, which fails loudly where git cannot
say, per `design@git@failed-git-is-an-error`, since a slot made elsewhere is a write in the wrong
place. No ignore rule and no checker rule are needed: git walks no file of its common directory,
so the checker's walk never meets a slot. `cargo clean` does not reach the pool. Measured in the
reply to round 2: git treats such a slot as an ordinary worktree; `gc`, `worktree prune` and
`fsck` leave it; cargo builds in it; the main checkout's `git status` stays empty; a dispatched
agent's Bash, Edit and Read are allowed there. Windows and macOS were not measured: P5's tests
settle them.

- Slots under `<common>/klarch/`. Rival: `.klarch/worktrees/` with an ignore rule and a checker
  rule requiring it. Defeating fact: git never walks its common directory, so the location needs
  neither rule.
- Rival: `target/klarch-worktrees/`. Defeating fact: `cargo clean` deletes it and leaves stale
  worktree records until `git worktree prune`.
- Rival: a user cache directory outside the project. Defeating fact: it is outside the harness's
  working directory, where the harness may ask for permission at each action of an agent.

### Slots are anonymous, and a kind is a preference

From `thread@permanent-worktree-slots@slot-naming`. Slots are numbered. An agent's entry of a
`take` may carry a kind word; `take` then prefers a free slot whose last take had that word, read
from its slot state, and otherwise takes any free slot. The pool grows only when no slot is free,
so its size is the peak number of agents leased at once.

- Anonymous slots. Rival: slots named by axis, such as `adversarial-1`. Defeating fact: two
  sessions compete for one name, and every name ever used keeps a warm `target/` of its own.
- A kind is a preference. Rival: fixed classes of slot, such as whole and partial builds.
  Defeating fact: the class words are each project's own, so the installed text cannot name them,
  and a partition makes a cold slot while slots of the other class are free; cargo shares the
  dependencies' artifacts between a partial and a full build, so a slot used for both stays warm
  for both. Cost: a partial slot that ran one full build uses a full slot's disk.

### A lease is git's own lock file, created exclusively

From `thread@permanent-worktree-slots@slot-lease`. `take` leases a slot by creating its `locked`
file with an exclusive create, holding the take id, the agent's name and the time, in the
directory `git rev-parse --git-dir` names in the slot, `<common>/worktrees/<id>/`, so the pool
never derives git's record id itself. git reads the file as the worktree's lock, so
`git worktree remove` and `prune` refuse a leased slot without `--force`. Every slot is leased so,
a slot this `take` just made included: a `take` whose create fails, because another `take` leased
the slot first, moves to the next slot.

`release <take id>` removes each lease file that holds that take id, or, given slots, those of the
named slots, and refuses a named slot whose lease holds another take id (D1). A lease left by a
session that ended without its `release` is never taken by a timeout: `take` skips it and makes or
takes another slot, `list` shows it with its holder and age, and `release --force <slot>` frees it.
`release --force` is run by the owner or on the owner's word, never on an instruction of the
installed text, per `goal@the-owner-decides`: the holder may still run, and the next `take` resets
the slot under it, which cannot be undone. **`take` prints each lease older than 24 hours, with its
holder** (P2's clause; the bound is D5).

- The lease is an exclusive create of `locked`. Rival: `git worktree lock`. Defeating fact: it
  checks and then writes, so two sessions can both pass the check; measured in the reply to round
  1, a second `lock` on a locked worktree fails with exit 128, which tells nothing of the race.
- No timeout frees a lease. Rival: a lease stolen after a timeout. Defeating fact: a slow agent's
  live lease would be taken, and the next `take` would reset the slot under it; a stale lease
  costs one slot's disk, which `list` and P2's clause show.
- Two `take`s that create the same new slot number at once: the losing `worktree add` fails, and
  `take` moves to the next number (P3).

### `take` resets a slot: skip if it has tracked changes, detach, clean under the pin

From `thread@permanent-worktree-slots@take-resets-slot`, amended by
`thread@permanent-worktree-slots@clean-under-the-pin` and
`thread@permanent-worktree-slots@slot-as-scratch-worktree`. `take` first checks its arguments and
`GIT_INDEX_FILE`, resolves `--at` to one commit with `commit_of`, and asks the ignore question of
the next section in the worktree it runs in, each before any write. Then, for each slot it takes:

```text
# illustration of the order, not code
lease the slot (exclusive create of `locked`); on failure, the next slot
if the slot's tracked files differ from its HEAD, or its git directory holds a mutation record:
    remove the lease, skip the slot, report it, take or make another
git checkout --detach <commit>
ask whether `target/` is ignored, in the slot; if not: remove this take's leases and refuse
git clean -fd          # untracked files that no ignore rule covers; every ignored file stays
```

All of it runs through the `git` library, so under the pin. A mutation record is the path
`git rev-parse --git-path knowledge-architect-mutate` names in the slot, per
`design@mutate@record-lives-in-the-git-directory`: a run killed between its mutation and its
restore leaves the only copy of the pre-image there, and `git worktree remove` deletes it. Every
ignored path stays, `target/` among them, so `take` never needs to know the target directory's
name, which `build.target-dir` can change.

The clean deletes the slot's untracked files that no ignore rule covers, and only those: bytes
outside the commit the slot was taken at, written under an earlier lease of the pool. They are the
fourth kind of byte that `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, as this work
amends it, counts as no byte the project wrote, on the argument of the decided design "A slot is a
scratch worktree" below; tracked changes and a mutation record, which the amendment does not cover,
make `take` skip the slot.

- Clean untracked and keep every ignored file. Rival: `git clean -fdx -e target`. Defeating fact:
  it wipes ignored build inputs, and must read Cargo's configuration for the target directory's
  name.

### The clean runs under the pin, and `take` refuses a slot whose target the project's rules do not ignore

From `thread@permanent-worktree-slots@clean-under-the-pin`. Under the pin, a `target/` that only
the user's global excludes file ignores counts as untracked and not ignored, so the clean would
delete it at every `take`. `take` therefore asks, with the library's `ignores`, whether `target/`, spelled with its trailing
slash, since git matches a directory rule against a spelling with no slash only where the directory
exists, `issue@model@an-ignored-path-with-no-slash-passes-by-build-state`, and a new slot holds no
`target/` yet, is ignored by the rules that count under the pin, the project's ignore files and the clone's
`.git/info/exclude`; where it is not, `take` refuses and names the rule to add: `/target/` in the
project's `.gitignore`, the line `cargo new` writes, or in the clone's `.git/info/exclude`.

It asks twice. Before any write, in the worktree it runs in, so the common refusal writes nothing;
and in each slot after the detach and before the clean, since the rules that count are those of
the commit taken, so a refusal there deletes nothing, and releases the take's leases. The review
invariant already asks for a target directory "that the project's ignore rules cover", and
`cargo new` writes `/target` into `.gitignore`.

**This is an ask of a target project**, per `principle@ask-by-reliance`: `take` relies on it and
knowledge-architect ships no other mode that serves its absence, so the head of this decision
states the ask and holds it on this argument, and the setup skill lists it, per
`design@agent-skills@asks-stated-in-installed-text`. **The ask is held by `take`'s refusal, not by a
rule of the checker**, a departure from `principle@ask-checked-where-cheaper` that the head argues:
`take` asks the question mechanically, under the rules that count, at each use and before any
write, and refuses naming the rule to add, so the one tool that relies on the ask checks it where
it relies on it, and a project that never runs `take` meets no finding. The checker does not check
it, so a Migration entry names it, per
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`.

- The clean under the pin, with the refusal. Rival: a clean past the library, which honours the
  global excludes file. Defeating fact: it is a new instance of
  `issue@git@tools-run-git-past-the-wrapper`.

### The installed text keeps the `CARGO_TARGET_DIR` sentence, and `take` prints the path

From `thread@permanent-worktree-slots@target-dir-sentence`. The review invariant's sentence that
has the subagent set `CARGO_TARGET_DIR` to a directory inside its worktree stays; `take` prints
that directory, `<slot>/target/`, so the brief tells the agent one `export` with nothing to decide.

- Kept. Rival: the sentence dropped. Defeating fact: a user-level `CARGO_TARGET_DIR` or
  `build.target-dir`, a setting Cargo documents, sends every slot's build to one directory. In a
  project whose targets are tied to their checkout, as this repository's are per
  `design@knowledge-architect@a-build-is-tied-to-its-checkout`, that costs a rebuild at each switch
  between checkouts and a wait on the build lock, and gives up the reuse a slot exists for. In a
  project whose targets are not tied, the live checkout then runs a reviewer's build, a wrong
  verdict that no check of an adopting project reports: `design@check@a-foreign-build-is-refused`
  refuses a binary of the checker built from another checkout, which guards the checker's own
  build, not a project's tests.

### One scratch directory per agent of a take, which `take` never deletes

From `thread@permanent-worktree-slots@scratch-in-command`, as reopened in the reply to round 5 and
refined in the reply to round 6. One `take` is one batch, such as one review. It makes its take id
(D2), creates `<common>/klarch/scratch/<take id>/<agent>/` for each agent it names, empty, and
prints it beside the slot. It refuses an agent name given twice in one take. It deletes no scratch
directory. The scratch directories sit outside every slot, so `git clean -fd` in a slot never
reaches them. `prune` removes take directories unused for its `--unused-for`, by the age rule of
D3, and never one whose take still holds a lease.

```sh
# illustration of a shape, not an interface
klarch worktree take --at <commit> --agent code-claims --agent adversarial-1=full --agent transcript
# slot 3  <common>/klarch/worktrees/3  target .../3/target  scratch <common>/klarch/scratch/<take id>/code-claims/
# slot 5  <common>/klarch/worktrees/5  target .../5/target  scratch <common>/klarch/scratch/<take id>/adversarial-1/
```

- Scratch named per agent within a take. Rival: slots named per reviewer, to know whose scratch a
  directory is. Defeating fact: naming the scratch gives that with anonymous slots, which keep the
  reuse; named slots keep their own costs, above.
- Nothing deleted at `take`. Rival: the slot's scratch emptied by its next `take`. Defeating fact:
  when a workflow runs the review, the scratch file is the reports' only copy,
  `issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript`, and the next
  `take` can come from another session at any time after `release`.
- The scratch made by `take`. Rival: `take --scratch <root>`, a root the caller names. Defeating
  fact: `take` makes the directory under the pool and prints it, so the caller chooses and passes
  no path, and every take's reports sit in one place, where the owner's reason of round 2, that
  the scratch be easier to find later, holds.

### Every agent that reads or writes in a worktree takes a slot; durable branch work does not

From `thread@permanent-worktree-slots@slot-users`, widened in round 6. Every text of the installed
workflow that tells a session or an agent to make or use a worktree names `take` and `release`:
the reviewers, the auditors and the adversarial reviewer, an agent that reads a commit other than
the live tree's, such as the design-record auditor, and throwaway work such as a test of a previous
state. In this repository the root CLAUDE.md sentence on testing a previous state names it too. An
agent that needs no worktree, since it reads the live tree and runs nothing, gets none, as the
review invariant says today. Durable branch work, where commits are made, stays out: a slot is
detached, and `take` resets it.

- Every worktree an agent needs is a slot. Rival: slots for the subagents the review invariant
  names alone. Defeating fact, `argument@permanent-worktree-slots@arg-24`: a worktree made by hand
  for any other agent builds cold, as a reviewer's did, and costs the dispatching session the
  actions and choices of making and removing it, while a slot of the pool saves both.

### `list` shows each slot, and `prune` removes free slots unused for a number of days

From `thread@permanent-worktree-slots@slot-pruning`. `klarch worktree list` shows each slot's
lease, holder and age, last take, last kind, last use and the size of its `target/`, and each take
directory with its age. `klarch worktree prune --unused-for <days>` removes, through the library,
the free slots whose last use is older, and the take directories as old by the age rule of D3. It
never removes a leased slot, nor a take directory whose take still holds a lease; it skips a free
slot whose tracked files differ from its HEAD or whose git directory holds a mutation record, as
`take` does, and reports it, so `git worktree remove` runs without `--force` and deletes no only
copy of a pre-image. Nothing runs automatically: a stale slot costs disk only, which `list` shows.
`prune` deletes take directories that can hold a report's only copy, which cannot be undone, so it
is run by the owner or on the owner's word, never on an instruction of the installed text, per
`goal@the-owner-decides`; `--unused-for` takes no default (D5).

- Pruning by command. Rival: an automatic task. Defeating fact: a stale slot costs disk alone, and
  the command needs no scheduler.

### `take` prints a build job count per slot

From `thread@permanent-worktree-slots@build-jobs-bound`. For a take of N agents, `take` prints
`CARGO_BUILD_JOBS` = the machine's available parallelism divided by N, at least 1, for each slot.
Persistence makes it less needed, not unneeded: a new slot's first build, or a change to a crate
every other crate depends on, rebuilds most of the project in all N slots at once.

- A printed job count. Rival: none printed, persistence alone. Defeating fact: the two cases above
  rebuild in every slot at once, as eleven cold builds on 32 cores did in the restart of the closed
  issue. That restart is a weaker fact than it reads: the owner's other processes ran during it,
  and were stopped with the job count set before the eleven finished, so the job count alone is not
  shown to have prevented it.

### One command, then the briefs or a workflow's `args`; the dispatching session never enters a slot

From `thread@permanent-worktree-slots@dispatch-shape`. A dispatch runs one `take` for its batch,
copies each agent's slot, target, scratch and job count into its brief, and runs
`release <take id>` once every agent's findings have their outcomes. `take` prints them as D4
says, with `--json` as one object a workflow takes as its `args`. A saved workflow cannot run a
command, per `design@agent-skills@workflow-runs-the-worklist`, so a workflow takes `take`'s
`--json` output as its `args`, or runs `take` in an agent step; **in an audit workflow, the run's
own setup agent or its preflight runs `take`**, since only the run knows its group count, which
keeps `design@agent-skills@one-run-pass`, as D6 maps for each of the three workflows. **The
installed text tells the dispatching session never to enter a slot**, by `cd` or by an edit there
(P7): the harness, once a session's shell enters a directory that holds the project's skills,
lists every skill a second time, scoped to that directory, for the rest of the session, as observed
in the reply to round 2 and the reply to round 3. Reading the reports in a scratch directory, which
sits outside every slot, does not.

- One command, then briefs or `args`. Rival: a workflow that makes the worktrees itself. Defeating
  fact: a workflow script has "No filesystem or Node.js API access", as
  `design@agent-skills@workflow-runs-the-worklist` quotes the authoring reference.

### The pool is a Component of its own, `worktree-pool`, on `git` alone; the command is `klarch worktree`

From `thread@permanent-worktree-slots@pool-component`. The pool's decisions, the slot layout, the
choice of a slot, the kind preference, the lease holder, the scratch, the job count, `list` and
`prune`, are the Component `worktree-pool`, a published crate, package
`knowledge-architect-worktree-pool`, in crates/worktree-pool, depending on `git` alone among the
workspace's crates, by path and by exact version. `cli` declares the command
`klarch worktree take|release|list|prune`, in a submodule like `path@cli@src/cli/transcript.rs`, and dispatches it
like every command but `init`, with the located project, whose root is where the pool asks git, per
`design@cli@init-is-handed-over-before-a-project-is-located`. Its purpose head, in the root's design home,
reasons over the default criteria and the signals against a split, per
`design@agent-skills@component-cut-grounds`: the domain ground holds, since no existing Component's
purpose covers the pool; the use ground does not, since `cli` is its one user; the dependency
ground does not, since no dependency of a would-be holder is one the pool must not have, and the
domain ground alone carries the cut; no signal against a split holds. The crate name and the
command name were the owner's choice in round 5, over `worktrees` for both: the crate and the
command then share no one word, unlike `transcript`, and the crate's name separates the pool from
the worktree operations that stay in `git`.

- A Component of its own. Rival: one Component shared with the `rewrite` lead of
  `issue@knowledge-architect@no-published-command-rewrites-a-branch-s-history`. Defeating fact:
  "the git tasks a session runs" is a list of tasks, not one purpose, and a history edit and a pool
  share no type, no invariant and no failure mode.
- Rival: the pool's logic in `check`, `query`, `create` or `git`. Defeating fact: each one's
  purpose head covers another domain; `git` holds no function that chooses for a tool's matter,
  per `principle@an-operation-in-git-s-terms-is-the-library-s`.
- `worktree-pool` and `klarch worktree` over `worktrees` and `klarch worktrees`: the owner's
  choice of round 5 between two shapes that both meet every criterion, which no goal ranks.

### `git.rs` is split before the work, and `Invocation` stays the one owner of the process

From `thread@permanent-worktree-slots@git-rs-split`. In moves that hold the move alone, before any
new function: `Invocation`, `git`, `REPOSITORY_VARIABLES`, `run`, and the decoders and path
spellings the operations share go to one module, `invocation`; the existing operations, each with
its tests, go to modules by domain, as the mapping table "The items of git.rs and their modules"
illustrates; the worktree operations, added after, go to a module of their own. No function leaves
`Invocation::run` as the one place that spawns git and sets its environment.
`git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation`, is rewritten to name the owner, `Invocation`, not "the
one module".

- The split, with one owner. Rival: no split, the decision of the three earlier works that weighed
  one. Defeating fact: those works mostly replaced one call per site, where a move hides the edits;
  this one adds a group of new write operations, which a new module holds without hiding an edit,
  and the file is already past one read, so "auditable in one read" holds of no module today.

### Locking a worktree is a function of the `git` library though it runs no git command

From `thread@permanent-worktree-slots@lease-file-owner`. The exclusive create of a worktree's
`locked` file, and its removal, are functions of the `git` library, which finds the file's
directory by asking git in the slot: an operation stated in git's terms, "lock this worktree", is
one function of the library however many git commands it takes, zero included, per
`principle@an-operation-in-git-s-terms-is-the-library-s`.

- In the library. Rival: `worktree-pool` writes into `<common>` itself. Defeating fact: it puts
  knowledge of git's administrative file layout outside the library that owns git.

### The worktree operations are the `git` library's, and refuse `GIT_INDEX_FILE`

From the search's points answered in the reply to round 5, under
`thread@permanent-worktree-slots@lease-file-owner` and
`thread@permanent-worktree-slots@take-resets-slot`. Each git operation the pool needs is a
function of the library, with its test over a scratch repository: add a detached worktree; detach
a worktree at a commit; clean untracked files under the pin; ask whether tracked files differ from
HEAD; name a path in a worktree's git directory; lock and unlock; remove and prune; read `<common>`
with an answer that fails. Asking whether a path is ignored is the existing `ignores`. Each new
function refuses to run while `GIT_INDEX_FILE` is set, as `init` does in
`path@create@src/command.rs`: under a commit hook the variable names another index, and `checkout`
and `clean` in a slot would run against it.

- A refusal. Rival: keep the variable, as every other function of the library does. Defeating
  fact: the variable is kept so that a hook judges the tree its commit records,
  `design@git@index-file-variable-kept`; a worktree operation belongs to no commit.

### A slot is a scratch worktree: removed, or reset by the next `take`, once the test is done, and what an earlier lease left in it is no byte the project wrote

From `thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q1 (a) and Q3 (A).
`design@knowledge-architect@scratch-worktree-outside-git-rules` is restated: a worktree made only
for temporary testing holds a copy of work committed or kept elsewhere, records nothing durable,
and is removed, or reset by the next `take`, once the test is done. Each take-to-release is one
temporary test; between takes, the slot holds committed work and leftovers. So `take` cleans a
slot's untracked files, and the rules of `instructions@git-workflow` do not bind a slot. A file an
agent wrote into its slot by mistake is deleted at the next `take`; the invariants already forbid
that write, since an agent writes only in its scratch directory.

The head's scope is the owner's, so the slot joins it on the owner's word of round 6, which ruled
(a), the session's default; its argument is `argument@permanent-worktree-slots@arg-24`: the pool
serves every worktree an agent needs, scratch and throwaway work included, which saves build time
and the dispatching session's actions.

- A slot is a scratch worktree. Rival: Q1 (b), a persistent slot is no scratch worktree, so
  `design@knowledge-architect@no-operation-loses-content` binds it, and `take` refuses a slot with
  untracked files that no rule ignores. Defeating fact: under (b) a slot a crashed agent left dirty
  stays unusable until a hand frees it, and every such slot makes a new cold one, against the reuse
  of `argument@permanent-worktree-slots@arg-24`; under (a), the cost is a file an agent wrote into
  its slot by mistake, a write the invariants already forbid, deleted at the next `take`.

**`principle@a-tool-s-writes-lose-nothing-the-project-wrote` is amended with a fourth kind** (Q3
(A)): what the project wrote is every byte of its tree but four kinds, the fourth "the bytes of a
pool slot outside the commit it was taken at, written under an earlier lease of the pool". As the
principle stood, with three kinds (installed paths, the generated list, what the run itself wrote),
`take`'s `git clean -fd` deletes bytes the project wrote: an untracked file written in the slot
under an earlier lease is none of the three. Q1 (a) was ruled on the checkpoint's premise that the
principle was met; with the premise corrected by the amendment, Q1 (a) stands.

Argument: no one keeps work in a slot. The invariants send every agent's working files to its
scratch directory, which `take` never deletes, and durable branch work takes no slot, so a slot's
untracked bytes outside its commit are throwaway work. The amendment is the one shape that serves
`argument@permanent-worktree-slots@arg-24`, that a warm slot be reused after throwaway work too.
Cost: the principle gains an exception, and a file an agent wrote into a slot by mistake is lost at
the next `take`. The amendment covers no tracked change and no mutation record: `take` and `prune`
skip such a slot, per the decided design of `take`'s reset. The session recommended (A), and the
owner approved it after the review of this spec: the session's ranking of the costs, which the
owner approved.

- The fourth kind. Rival: Q3 (B), the principle kept with three kinds, and `take` skipping a slot
  that holds untracked files no rule ignores, and reporting it, such a slot removed only by `prune`
  on the owner's word. Defeating fact: every throwaway run that leaves a file takes its slot out of
  reuse, and where no other warm slot is free the next `take` makes a new one that builds cold,
  against
  `thread@permanent-worktree-slots@slot-persistence` and the reuse of
  `argument@permanent-worktree-slots@arg-24`.

### `worktree-pool` holds a fourth copy of the writer

From `thread@permanent-worktree-slots@writer-copy-count`, Q2. The crate `worktree-pool`,
`path@knowledge-architect@crates/worktree-pool/`, depends on `git` alone among the workspace's crates, per the decided design of the Component, so
it cannot depend on `check`, and holds its own copy of the writer, with its own test, like the three others; the copies leave together when
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` is fixed.

- A fourth copy. Rival: a crate of its own for the writer. A fork: the rival holds one home at the
  fixed cost of a published crate (placeholder, changelog, lockstep version) and moves three
  copies, the fourth copy costs one reason at four sites, and no goal ranks the two costs. The
  session ranked the fourth copy first, as its default, and the owner approved that default in
  round 6: the session's ranking, in the weak form.

## Mapping tables

### The verbs and their effects

| verb | reads | writes | refuses, writing nothing |
| --- | --- | --- | --- |
| `take` | `<common>`, each slot's lease and slot state, its tracked changes and mutation record, whether `target/` is ignored, in the worktree it runs in and in each slot after the detach | creates a slot where none is free, a lease per agent, the detached checkout and the clean, the slot state, the take record, `<common>/klarch/scratch/<take id>/<agent>/` | `GIT_INDEX_FILE` set; an agent name given twice or outside D1's characters; an `--at` that `commit_of` refuses; `target/` not ignored by the rules that count in the worktree it runs in, naming the rule. In a slot after the detach, the same refusal deletes nothing and removes the take's leases |
| `release` | the leases of the take named, or of the slots named | removes each such lease file, and writes the release time into the slot state and the take record | a named slot whose lease holds another take id, unless `--force` |
| `list` | every slot, its lease and slot state, its `target/`; every take record | nothing | — |
| `prune` | every free slot's last use, tracked changes and mutation record; every take record and lease | removes, through `git worktree remove` without `--force`, each free slot unused for `--unused-for` days, then `git worktree prune`, and each take directory and take record as old whose take holds no lease | never removes a leased slot or a take directory whose take holds a lease; skips a slot with tracked changes or a mutation record, and reports it |

### The items of git.rs and their modules

An illustration of the split by domain, total over the items of `path@elsewhere@crates/git/src/git.rs`; the
implementer may cut the domains otherwise, keeping `Invocation` alone with what the modules share,
each test with the function it tests, and the public set of `path@git@src/lib.rs` unchanged.

| items of `path@elsewhere@crates/git/src/git.rs` | module |
| --- | --- |
| `Invocation` and its methods (`args`, `stdin`, `env`, `accept`, `output`, `code`, `run`, `paths`, `shown`), `git`, `REPOSITORY_VARIABLES`, and the helpers several modules share: `nul_separated`, `nul_paths`, `as_path`, `nul_strings`, `path_bytes`, `named`, `named_to_git`, with their tests | `invocation` |
| `inside_work_tree`, `init_repository`, `main_worktree_path`, `rev_parse`, `commit_of`, with their tests | `repository` |
| `EntryKind`, `Entry`, `entries`, `mode_and_path`, `tracked_and_ignored`, `ignore_query`, `ignored`, `ignores`, `gitignore_files_cover`, `covered_by_a_gitignore_file`, with their tests | `listing` |
| `last_changed`, `parse_log`, `is_date`, `rev_list`, `paths_changed_since`, `commit_message`, with their tests | `history` |
| `Source`, `SnapshotEntry`, `snapshot_entries`, `tree_line`, `overlay`, `kind_of`, `index_differs_from_head`, `unmerged`, `stage_generated`, `object_name`, `blobs`, `blob_bytes`, `read_batch`, the test module `object_naming` and their tests | `snapshot` |
| the helpers of the tests (`scratch_repository`, `write`, `link_file`) | `invocation`'s test module, `pub(crate)` under `cfg(test)`, or a test helper module beside it |

### The installed texts and what each names

The installed text spells the command with the `{{command}}` placeholder, as
`path@agent-skills@CLAUDE.md` says, so `klarch worktree take` below reads `{{command}} worktree take`
in a source.

| text | today | after |
| --- | --- | --- |
| the review invariant | `git worktree add --detach <path> <commit>` and `git worktree remove`; a scratch directory per subagent named by the dispatcher | `klarch worktree take` for the batch and `release <take id>` once the findings have their outcomes; the paths, the target and the job count `take` prints, copied into each brief; the `CARGO_TARGET_DIR` sentence kept; the session never enters a slot; `prune` and `release --force` named as the owner's |
| development skill, the adversarial reviewers' briefs | "its own worktree" | a slot of one `take` |
| planning skill, the design-record auditor's brief | "a worktree of its own detached at it" | a slot taken at that commit |
| project-audit skill, the three argument tables and the sentence that removes the run's worktrees | `worktrees`, "the directory under which the run creates the worktrees"; removed once the findings have their outcomes | as D6: no `worktrees` argument; the run's preflight or setup agent runs `take`; the session runs `release` for each take id the run reports, once the findings have their outcomes |
| the three audit workflows | `at(args.worktrees, …)` and agents that run `git worktree add --detach` | as D6 |
| the eight agents | "your worktree", "a worktree of your own" | the slot the brief names; a mention that is already true of a slot stays |
| setup skill, "What knowledge-architect asks of a project" | no ask on the target directory | the ask that the project's ignore rules, or the clone's `.git/info/exclude`, cover the target directory, which `take` relies on |
| this repository's root CLAUDE.md, point 2 | "create a worktree … under .claude … Remove the worktree and its branch once done" | `take` a slot, `release` it once done; the scratch-worktree sentence of `instructions@git-workflow` as the head is restated |

## Losing alternatives

| alternative | lost to | the fact that decided it |
| --- | --- | --- |
| worktrees made and removed at each review, the closed issue's shape | `thread@permanent-worktree-slots@slot-persistence` | one cold build per agent per review, for no less disk at the peak |
| `target/klarch-worktrees/<slot>` | `thread@permanent-worktree-slots@pool-location` | deleted by `cargo clean`, leaving stale worktree records |
| `.klarch/worktrees/` with a checker rule requiring its ignore rule | `thread@permanent-worktree-slots@pool-location` | the common directory needs neither rule |
| a user cache directory outside the project | `thread@permanent-worktree-slots@pool-location` | outside the harness's working directory |
| slots named by axis | `thread@permanent-worktree-slots@slot-naming` | names compete across sessions, and each keeps a warm `target/` |
| fixed build classes of slot | `thread@permanent-worktree-slots@slot-naming` | class words are each project's; a partition makes cold slots |
| `git worktree lock` for the lease | `thread@permanent-worktree-slots@slot-lease` | check then write, a race between sessions |
| a lease stolen after a timeout | `thread@permanent-worktree-slots@slot-lease` | a slow agent's live lease would be taken, and the next `take` would reset the slot under it; a stale lease costs one slot's disk, which `list` shows |
| `git clean -fdx -e target` | `thread@permanent-worktree-slots@take-resets-slot` | wipes ignored inputs; must read Cargo's configuration |
| dropping the `CARGO_TARGET_DIR` sentence | `thread@permanent-worktree-slots@target-dir-sentence` | a shared target directory costs a rebuild at each switch and a wait on the build lock in a tied project, and gives a silent wrong verdict in an untied one |
| one target directory shared by every worktree, in place of persistent slots | `thread@permanent-worktree-slots@slot-persistence` | where targets are tied to their checkout, a rebuild at each switch between checkouts and a wait on the build lock, as the closed issue argued |
| `take --scratch <root>` | `thread@permanent-worktree-slots@scratch-in-command` | `take` makes and prints the directory, so the caller passes no path, and every take's reports sit in one place, easier to find |
| the scratch emptied by the slot's next take | `thread@permanent-worktree-slots@scratch-in-command` | deletes a workflow's only copy of its reports |
| slots named per reviewer, for the scratch | `thread@permanent-worktree-slots@scratch-in-command` | the scratch named per agent within a take gives the same |
| slots for the invariant's subagents alone | `thread@permanent-worktree-slots@slot-users` | a worktree made by hand for any other agent builds cold and costs the dispatcher its actions, `argument@permanent-worktree-slots@arg-24` |
| one Component shared with the `rewrite` lead | `thread@permanent-worktree-slots@pool-component` | a list of tasks, not one purpose; no shared design |
| the pool's logic in `check`, `query`, `create` or `git` | `thread@permanent-worktree-slots@pool-component` | outside each one's purpose head |
| the names `worktrees` and `klarch worktrees` | `thread@permanent-worktree-slots@pool-component` | the owner's choice of round 5 |
| no split of `git.rs` | `thread@permanent-worktree-slots@git-rs-split` | this work adds a group of write operations, no edit at many sites |
| `worktree-pool` writing git's lock file itself | `thread@permanent-worktree-slots@lease-file-owner` | git's file layout outside the library |
| a clean past the library, honouring the global excludes | `thread@permanent-worktree-slots@clean-under-the-pin` | a new instance of `issue@git@tools-run-git-past-the-wrapper` |
| Q3 (B), the principle kept with three kinds, and `take` skipping a slot that holds untracked files no rule ignores, removed only by `prune` on the owner's word | `thread@permanent-worktree-slots@slot-as-scratch-worktree` | every throwaway run that leaves a file takes its slot out of reuse, and where no other warm slot is free the next `take` makes a cold one, against `thread@permanent-worktree-slots@slot-persistence` and `argument@permanent-worktree-slots@arg-24`; the session recommended (A), and the owner approved it |
| Q1 (b), a slot bound by the rule on losing content | `thread@permanent-worktree-slots@slot-as-scratch-worktree` | a slot left dirty stays unusable until a hand frees it, and makes a new cold one, against `argument@permanent-worktree-slots@arg-24`; the head's scope is the owner's, ruled in round 6 |
| a crate of its own for the writer | `thread@permanent-worktree-slots@writer-copy-count` | a fork no goal ranks: the session ranked the fourth copy first, and the owner approved that default in round 6 |

## Readings

None: the work implements no external specification. The behaviour of git and of the harness it
relies on was measured, in the reply to round 1 and the reply to round 2, and is stated in the
decided design where it is used.

## Premortem

Assume the work shipped and failed. Run in the reply to round 6. "Condition 1" and "condition 2"
are the conditions of the tripwire standard of
`skill@knowledge-architect-decision-recording@ruled-tripwires`.

| cause | thread | verdict |
| --- | --- | --- |
| P1. Reused slots build as slowly as cold ones: the tie, the mtimes after `checkout --detach`, or sccache makes cargo rebuild everything | `thread@permanent-worktree-slots@slot-persistence` | becomes an acceptance criterion, `acceptance@permanent-worktree-slots@reused-slot-builds-incrementally` |
| P2. Sessions do not release, leases pile up, and the pool grows by one slot per orphan, unseen inside `.git/` | `thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@pool-location` | converted into a clause of the design: `take` prints each lease older than 24 hours (D5), with its holder. No tripwire: the evidence is on disk alone, which condition 2 excludes |
| P3. Two sessions create the same new slot number at once | `thread@permanent-worktree-slots@slot-lease` | a claim of step 3, with a test of two racing takes |
| P4. A harness version or permission mode refuses writes under `.git/` | `thread@permanent-worktree-slots@pool-location` | named as a cause and dropped: the failure is visible, since the agent's tool is refused, which condition 1 excludes |
| P5. Windows or macOS refuse a worktree inside `.git`, or the paths get too long | `thread@permanent-worktree-slots@pool-location` | a claim of steps 2 and 3: their tests run in the gates on the three systems |
| P6. `take` wipes a warm `target/` that only a global excludes file ignores | `thread@permanent-worktree-slots@clean-under-the-pin` | survives into a named guard: `take` refuses an unignored target, a claim of step 3 |
| P7. The main session enters a slot, and its skill listing stays doubled for the rest of the session | `thread@permanent-worktree-slots@dispatch-shape` | converted into a clause of the design: the installed text says the dispatching session never enters a slot, step 5 |
| P8. A scratch report is lost before the record of the review is built | `thread@permanent-worktree-slots@scratch-in-command` | resolved by the decided shape: `take` deletes nothing, and `prune` goes by age alone |

## Acceptance criteria

### AC1: a slot taken again at a commit that changes one file of `check` recompiles no crate that does not depend on `check` `##reused-slot-builds-incrementally`

- Guards: `thread@permanent-worktree-slots@slot-persistence`, the decision that slots persist so
  that a reused slot builds incrementally.
- Judged by: step 7, on this repository.
- Observable: `take` two agents at a commit X, one with a kind word no slot has had, such as
  `ac1=ac1-probe`, the other an editor; build the checker in the first slot with
  `cargo build -p knowledge-architect` and the `CARGO_TARGET_DIR` `take` printed; in the editor's
  slot, detached, commit a change to one file of `path@knowledge-architect@crates/check/`, a commit
  Y whose parent is X; `release` the take; `take` again with the same kind word at Y, which the kind
  preference gives the first slot, as the printed slot number shows; and build again. **It fires** if the second build prints a `Compiling`
  line for a crate that does not depend on `knowledge-architect-check`, as
  `cargo tree -i knowledge-architect-check` lists the crates that do. No timing is involved.
- Admitted under conditions 1, 3 and 4: no gate times a build, so the failure is silent; it names
  what the decision says must not happen; its observable is a list of lines, with no bound.

## Implementation sequence

Steps 1 to 4 and 7 follow the project's development procedure, `skill@klarch-development` with
`skill@knowledge-architect-development`, and pass the gates they owe. Step 5 edits the installed
text and the root CLAUDE.md: it follows `skill@knowledge-architect-agent-configuration`, and for
the installed text the section "Editing an installed skill or agent" of `path@agent-skills@CLAUDE.md`,
then `cargo klarch install-agent-skills`. Each step writes its changelog entries in the
`Next release` section of each crate whose consumers meet its change, per
`instructions@git-workflow` point 1.

1. **The split of `git.rs`, moves alone.** Builds: `path@git@src/invocation.rs` and the
   modules by domain of the mapping table "The items of git.rs and their modules", such as
   `path@git@src/listing.rs`, from `path@elsewhere@crates/git/src/git.rs`, each function with its tests, and
   `path@git@src/lib.rs` re-exporting the same items; each moving commit builds and passes the
   gates before it is pushed, per `design@agent-skills@move-lands-in-move-only-commits`. Then the
   prose of the tree searched for `git.rs` and `path@elsewhere@crates/git/src/git.rs`
   (`grep -rn "path@git@src/git.rs"` returns 27 lines at the commit this spec is written on,
   besides the other spellings of the file's name), matching across a line break, and each
   re-pointed in a commit of its own, `register@create@design` and
   `issue@git@the-git-library-s-failure-contracts-on-one-branch` among them, per the table of "What
   is already decided". Claims: the public items of the crate are the same set, shown by
   `path@cli@tests/public_paths.rs` and every caller building unchanged; every test of the crate
   passes unchanged, moved with its function; no module but `invocation` spawns git, shown by a
   grep over `path@git@src/` for `Command::new` and for `process::` in each of its spellings, the
   brace form `use std::process::{Command, Stdio};` included, that a mutation spawning git in
   another module makes fail. Fails alone on: a public item lost, or a second spawn of git.
2. **The worktree operations of the `git` library.** Builds: `path@git@src/worktree.rs`, the
   functions of "The worktree operations are the `git` library's, and refuse `GIT_INDEX_FILE`",
   re-exported, each with its doc comment and its errors; the crate comment of
   `path@git@src/lib.rs`, the section of `path@git@README.md` on what the library asks and its
   sentence on whom it serves, `path@git@CRATES-IO.md` and the `description` of
   `path@git@Cargo.toml`, each naming the worktree operations; and, in
   `issue@check@the-tests-read-the-machine-s-git-configuration`, the helper these tests run git
   through. Claims, each with a test over a
   scratch repository: a detached worktree is added under `<common>/klarch/worktrees/` and the
   main checkout's `git status` stays empty; `common_dir` returns an `Err` carrying git's reason
   outside a repository, where `main_worktree_path` returns `None`; the exclusive lock returns
   false on a second create, writes the file in the directory `git rev-parse --git-dir` names in
   the slot, and `git worktree remove` without `--force` refuses a locked worktree; the clean keeps
   an ignored `target/` and deletes an untracked unignored file, and deletes a `target/` that only
   a `core.excludesFile` set in the test's own configuration ignores (the pin's effect, which a
   mutation removing the pin turns into a keep); the tracked-changes test answers true for a
   modified tracked file and false for an untracked one; `git_path` names a path in the slot's own
   git directory; every new function refuses with `GIT_INDEX_FILE` set, a test that a mutation
   deleting the refusal fails. P5: the tests run in the gates on Linux, Windows and macOS. Fails
   alone on: a git behaviour the design measured that differs on a system.
3. **The Component `worktree-pool`.** Builds: `path@knowledge-architect@crates/worktree-pool/`
   with its `Cargo.toml` (package `knowledge-architect-worktree-pool`, the fields every crate under crates/ takes from the
   workspace, as `path@git@Cargo.toml` does, `repository` among them so that `klarch changelog`
   reads the crate, per `issue@check@no-check-holds-that-the-changelog-crates-share-one-repository`,
   the lockstep version, depending on `knowledge-architect-git` by path and exact version, the package's `include`
   list), `README.md`, which states the ask the refusal of an unignored target relies on, as the other
   Components' READMEs state theirs, and is counted among them in
   `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter`,
   `CLAUDE.md`, `CRATES-IO.md`, `CHANGELOG.md`, the licence files, the homes of its four component
   registers, and `src/` with `take`, `release`, `list`, `prune` and the fourth copy of the writer;
   the module comment of `path@check@src/commands/output.rs` naming the fourth copy; the
   workspace's `members` in the root `Cargo.toml`, the `components` of
   `path@knowledge-architect@knowledge-architect.toml`, and the rows of the root `README.md` and
   `CLAUDE.md` tables of Components; the two package lists of
   `path@knowledge-architect@.github/workflows/release.yml` and the comment above its publish loop,
   with `git` before it, and the same lists in `path@xtask@tests/workflows.rs`; and, in the issue
   entries, `worktree-pool` among the sites of
   `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, its
   measurement's command extended to `path@worktree-pool@src/` and its counts taken again,
   `take --json` in `issue@knowledge-architect@command-output-is-not-declared-a-contract`, the caller of
   `commit_of` in `issue@git@arguments-reach-git-unchecked`, the pool's tests in
   `issue@check@the-tests-read-the-machine-s-git-configuration`, and the slot case in
   `issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run`; the count of
   names in each loop of `issue@knowledge-architect@the-publish-order-is-spelled-by-hand`, brought
   from twelve to thirteen; `MUTATE_RECORD` with a comment citing
   `design@mutate@record-lives-in-the-git-directory` and naming the literal of
   `path@mutate@src/harness.rs`, which gains a comment naming `MUTATE_RECORD`, since a rename at
   one site alone would blind `take`'s and `prune`'s skip; and, in the
   commit that builds `take`'s clean, `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
   amended with its fourth kind, as the table of "What is already decided" says, under
   `skill@knowledge-architect-decision-recording`, so no commit holds a clean the principle
   forbids. Where a string
   literal of the new crate fails `cargo klarch check` built from this step's own tree, which does
   not yet read the crate's literals as data, the addition of step 4 to the lists of
   `path@cli@src/main.rs` lands in this step's commit, per
   `skill@knowledge-architect-planning@cutting-steps-and-slices`. Claims, each with a test over a
   scratch repository: a take of N agents leases N distinct slots and N distinct scratch
   directories, and a second take while they are leased makes new slots; two racing takes never
   share a slot, and the loser of a slot number, or of a lease, moves to the next (P3); a slot with
   a modified tracked file, or with a mutation record, is skipped and reported; a take refuses
   when `target/` is not ignored, names the rule and writes nothing, and a take at a commit whose
   rules leave the slot's `target/` unignored deletes nothing (P6); a take into a new slot, which
   holds no `target/` yet, under a `/target/` rule of `.gitignore`, does not refuse; a take refuses a repeated agent
   name and one outside D1's characters; a take deletes no scratch directory of an earlier take; a
   kind preference picks the free slot of that last kind when one exists and any free slot
   otherwise; a lease older than D5's bound is printed with its holder on stderr (P2); `release`
   of a take ends that take's leases alone, and refuses a named slot of another take without
   `--force`; `prune` removes a free slot past its age, never a leased one, never a take directory
   whose take holds a lease, and skips a slot with tracked changes or a mutation record; a closed
   stdout ends a command with exit 2, the writer's test. P5: the tests run in the gates on Linux,
   Windows and macOS. Each test is shown to fail against a mutation of the clause it names, with
   `cargo x mutate`. Fails alone on: a slot or a scratch directory shared by two agents.
4. **The command in `cli`.** Builds: `path@cli@src/cli/worktree.rs` with the declarations of
   `klarch worktree` and its verbs, with D1's arguments, the variant of `Command` and its dispatch
   in `path@cli@src/cli/mod.rs` with the located project, like every command but `init`, the
   dependency in `path@cli@Cargo.toml`, the three lists of `path@cli@src/main.rs`, the crate comment
   of `path@cli@src/lib.rs` and the opening of `path@cli@README.md` naming `worktree-pool` among the
   crates that hold a command's logic, the README's usage of `klarch worktree` and its rows in the
   table of exit codes, per `principle@exit-code-ladder`, the new public paths in
   `path@cli@tests/public_paths.rs`, the tests through the binary in a file of their own, never
   `path@testing@tests/binary.rs`: under `path@cli@tests/` where a test runs
   `CARGO_BIN_EXE_klarch` over a scratch project it writes, as `path@cli@tests/init.rs` does, or
   under `path@testing@tests/` where it needs the shared build or a mock, per
   `design@testing@binary-tests-in-testing`, the expected `cargo clean -p …` line of
   `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` in
   `path@testing@tests/binary.rs`, and the instance of this work in
   `issue@testing@binary-rs-is-past-one-read`. Claims: `klarch worktree --help` lists the four
   verbs; one undeclared argument of each verb is refused with exit 2 and writes nothing, per
   `design@cli@a-refusal-by-arguments-is-tested-by-one-undeclared-argument`; a take and a release
   through the binary over a scratch repository print the take id, and the slot, the target, the
   scratch and the job count of each agent, with `--json` the one object of D4; the foreign-build
   refusal names the new package; a `claude` session started in a slot that a take printed, in a
   checkout whose main worktree holds a `CLAUDE.local.md`, holds that file in its context, measured
   by the command of `path@agent-skills@docs/grounding/claude-code-memory.md` run in the slot, as
   `design@agent-skills@local-file-one-per-main-checkout` assumes, and a miss reopens that head
   under `skill@knowledge-architect-design`. Fails alone on: the binary refusing or misparsing a
   verb its library accepts.
5. **The installed text and this repository's instructions.** Builds: every row of the mapping
   table "The installed texts and what each names", in their sources under
   `path@agent-skills@content/`, the setup skill's list of asks among them, a Migration entry in the `Next release` section of the
   changelog of the crate that owns the ask, per `design@knowledge-architect@entry-owning-component`,
   naming the ask that the project's ignore rules, or the clone's `.git/info/exclude`, cover the
   target directory, then
   `cargo klarch install-agent-skills` and the installed copies; in one commit,
   `design@knowledge-architect@scratch-worktree-outside-git-rules` restated and the root
   `CLAUDE.md`, `instructions@git-workflow`: the scratch-worktree sentence and point 2's sentence on
   testing a previous state; and, in the issue entries, the new sites of
   `issue@check@a-declared-command-with-a-quote-breaks-the-installed-workflows` and of
   `issue@agent-skills@the-installed-shell-commands-assume-a-posix-shell`; the Summary of
   `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge`, whose "makes each
   reviewer's worktree and scratch directory by hand" turns false, brought to one `take` per
   review; and the logic D6 adds to the three audit workflows, the prompts built from `take`'s JSON
   and its read-back on a restart, among the untested logic of
   `issue@agent-skills@no-test-runs-a-saved-workflow-s-logic`, and that read-back named in the
   trace of `issue@agent-skills@the-agentic-workflow-audit-takes-an-unknown-from-as-a-restart`. The installed text names
   no path of this repository and cites no entry, per
   `design@agent-skills@shipped-text-cites-no-entry`, spells the command `{{command}}`, and never
   instructs a session to run `prune` or `release --force`. Claims, each by reading the corpus,
   since a phrase search misses a sentence split over a line break:
   `grep -rn "worktree add\|worktree remove" crates/agent-skills/content crates/agent-skills/fragments`
   returns nothing, then every text of the mapping table read whole names `take` and `release`
   where it made or removed a worktree; the review invariant keeps the `CARGO_TARGET_DIR`
   sentence; the text says the dispatching session never enters a slot (P7); the tests of
   `path@agent-skills@src/workflow_parse.rs` parse the three edited workflows, run under
   `cargo x gates --ci`, since they skip without `node` elsewhere. Fails alone on: a text that
   still makes a worktree by hand.
6. **The touched heads brought to the rules.** The design-record auditor judged the list of "What
   is already decided" at the commit this spec is written on, one draft per head; the session that
   assembled this spec verified each draft that proposes a change against the head's text. At the design audit of this
   spec, the auditor judged the whole list again at the audit's commit, as a drafter, the five
   entries the review of this spec added among them: it found those five conformant, and confirmed
   the five drafts below, with the additions each bullet names. Builds,
   by the rules of `primer@design-heads` and
   `skill@knowledge-architect-decision-recording@head-shape`, read whole, before the harvest writes
   into each head:
   - `design@knowledge-architect@api-facade` holds two decisions: each crate's public surface is
     what its lib.rs re-exports, every other module private (rival
     `rejected@knowledge-architect@module-tree-as-public-api`); and `check` and `cli` group their
     facade in role modules, one per kind of use (rival: a flat facade at the crate root, which the
     head gives the other crates). Split, the second into a head of its own,
     `design@knowledge-architect@facade-role-modules-per-kind-of-use`, citing
     `design@check@the-facade-publishes-what-a-consumer-needs`. The second half states no fact
     that defeats its rival: the step takes it from the plan document that first wrote the head,
     in the history (`git log -G'##api-facade'`); where none is found there, the edit writes a new
     argument and goes to `skill@knowledge-architect-design` first. The design audit found none:
     the head was first written from the extraction plan document of version 0.1, whose record names
     only the module tree as a losing shape, so the new head goes to
     `skill@knowledge-architect-design` before its text is written.
   - `design@check@checker-source-literals-are-data` holds two decisions: which literals are data,
     and that the directories are compiled in, never declared (rival
     `rejected@check@exempt-directory-manifest-row`, defeated by its one `**Relies on:**` item,
     `design@check@the-regime-has-no-opt-out`). Split, the second into a head of its own,
     `design@check@checker-directories-are-compiled-in`, taking that item, the rejected entry and the
     paragraph on the failure that remains; the citation of the directories in
     `principle@nothing-of-a-project-is-compiled-in` is re-pointed to it.
   - `design@cli@the-commands-are-a-library-module` holds a second decision: `init` is handed to
     `cli::init` before a project is located, and `cli::run` refuses it inside a project (rival:
     `cli::run` dispatching `init` like any other command). Split, into
     `design@cli@init-is-handed-over-before-a-project-is-located`, on the fact that `cli::run` takes a
     located project's `Manifest` while `cli::init` runs before `locate`, in
     `path@cli@src/cli/mod.rs`, whose comment on that order is re-pointed to the new head.
   - `design@knowledge-architect@a-typed-command-prints-and-returns-its-code` cites an approval as
     a ground, "the owner approved it": rewritten in the weak form, as the session's ranking of the
     costs its record weighed, after reading its history with `git log -L`, as
     `primer@design-heads` says of a conversion of an older attribution; the rewrite also drops
     "records on the owner's word", which attributes to the owner an instruction to open an issue.
   - `design@git@index-file-variable-kept`: its title, "the index every command reads", is narrowed
     by its body's exception, "`init` alone refuses it", so it misleads. Retitled to state the
     exception, its slug kept, as "`GIT_INDEX_FILE` is the index every command reads but `init`,
     which belongs to no commit, so a pre-commit hook judges the tree its commit records", since its
     argument covers `init` alone; the harvest then adds the worktree functions to the exception,
     and moves the title to the rule's form once its argument covers them.

   Each split reads every site `cargo klarch show` lists for its head, and re-points each site
   that cites the part moved to the new head, the citation of the compiled lists in
   `issue@model@string-literals-in-code-may-not-need-reading-at-all` among them. The step meets
   the re-entry point of
   `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`: the
   design audit kept the rule, the issue's first shape, so the step stands, and adds its instance
   to the issue, three splits of heads older than the branch and one conversion of an attribution.
   It also adds to `issue@knowledge-architect@design-heads-name-the-owner-as-the-source-of-an-argument`
   the reason "the owner's ruling is that a rule cited in another crate's unit test stays checked"
   of `rejected@check@literals-as-data-in-every-crate`, met by the auditor, to be read against the
   attribution table.

   Judged conformant, nothing to build: `design@knowledge-architect@partial-publish-rerun`,
   `principle@exit-code-ladder`, `principle@an-operation-in-git-s-terms-is-the-library-s`,
   `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`,
   `design@agent-skills@component-cut-grounds`, `principle@a-refusal-by-arguments-writes-nothing`,
   `principle@one-question-one-command`, `principle@nothing-of-a-project-is-compiled-in`. Not
   taken: the auditor's draft that drops `design@check@model-then-checks` from the `**Relies on:**`
   list of `design@knowledge-architect@checker-asks-git-through-the-crate`, since its clause "never
   by a check" turns false if that head is reversed, so it reads as a premise; the harvest, which
   adds a member to that head, reads it again. Each split's new heads are judged alone by the
   auditor briefed to check, before the step's commit, as
   `skill@knowledge-architect-planning@cutting-steps-and-slices` says. A head the list missed is
   brought to the rules in the change that touches it, and named in its commit as missed. Claims:
   `cargo klarch check` passes; each new or edited head is read against the check's verdict. Fails
   alone on: a head that still fails the rule its draft named.
7. **AC1 and the harvest.** Builds: the measurement of
   `acceptance@permanent-worktree-slots@reused-slot-builds-incrementally`, reported in the landing
   commit; the rows of the section Harvest. Fails alone on: AC1 firing, which reopens
   `thread@permanent-worktree-slots@slot-persistence` under `skill@knowledge-architect-design`.

## Order rationale

- 1 before 2: the worktree operations go into the module the split makes, so the move is a commit
  of its own and no new code hides in it.
- 2 before 3: the pool composes the library's operations, which step 2 proves alone over scratch
  repositories.
- 3 before 4: the command declares and dispatches the functions step 3 proves, and the binary's
  lists name a crate that exists.
- 4 before 5: the installed text names a command that the binary offers.
- 5 before 6: the touched heads are brought to the rules once the code and the text they describe
  stand, before the harvest writes into them.
- 6 before 7: the harvest writes into heads that already conform, and AC1 measures the built
  command.

## Defaults awaiting the owner

The owner ruled Q1 and Q2 in round 6, and the last two presumed-settled threads,
`thread@permanent-worktree-slots@scratch-in-command` and `thread@permanent-worktree-slots@slot-users`,
closed on the owner's word of round 7. The review of this spec found the choices below, which no
decision of the discussion settles and which reach the installed text or the command line every
adopting project meets. Each is written into the decided design and the steps. The owner approved
the six defaults together after the review, so each is ruled as the session's choice, which the
owner approved; Q3, a contradiction the review raised, is ruled in
`thread@permanent-worktree-slots@slot-as-scratch-worktree`.

- **D1, the command line** (`thread@permanent-worktree-slots@dispatch-shape`,
  `thread@permanent-worktree-slots@slot-lease`). **Ruled**: the owner approved the default. Default:
  `take --agent <name>[=<kind>]... [--at <commit>] [--json]`, `--at` HEAD of the worktree it runs
  in by default; `release <take id> [<slot>...]`, which ends every lease of that take, or the named
  slots of it, and refuses a named
  slot whose lease holds another take id; `release --force <slot>...`, which ends the named slots'
  leases whatever take holds them; `list [--json]`; `prune --unused-for <days>`. An agent name and
  a kind are one or more ASCII letters, digits, `-` and `_`, so each is a directory name on the
  three systems and never `..`, and anything else is refused with exit 2, writing nothing.
  Weighed: `release <slot>...` alone, which leaves `release` no way to tell its
  own take's lease from another's, the refusal the decided design states, as
  `argument@permanent-worktree-slots@arg-30` sketched it; a take id passed as
  `--take`, one word longer for the one argument every release names.
- **D2, the take id** (`thread@permanent-worktree-slots@scratch-in-command`). **Ruled**: the owner approved the default. Default: `take` makes
  it, the UTC time of the take as `YYYYMMDD-HHMMSS`, and creates
  `<common>/klarch/scratch/<take id>/` with an exclusive create; where it exists, as for two takes
  in one second, it adds `-2`, `-3` and so on. It reads in order in `list` and by eye, for the
  owner's reason of round 2 that the scratch be easy to find later. Weighed: an id the caller
  passes, such as `review-<branch>`, which reads better and costs the dispatcher a choice and a
  refusal on a collision, against the actions `argument@permanent-worktree-slots@arg-24` saves; a
  counter, unique but telling nothing.
- **D3, the pool's own state and its ages** (`thread@permanent-worktree-slots@slot-naming`,
  `thread@permanent-worktree-slots@slot-pruning`). **Ruled**: the owner approved the default. Default: one file per slot,
  `<common>/klarch/slots/<n>`, that `take` writes with the take id, the kind and the time, and
  `release` updates with the time; a slot's last use is the later of its two times. One take
  record, `<common>/klarch/takes/<take id>`, with the take's time, its agents and slots, and the
  time `release` ended its last lease; a take directory's age counts from that time. Weighed: the
  directories' modification times, which every write inside a slot or a scratch directory changes
  and which differ between systems; the fields of the lease file, which `release` removes; a file
  in git's administrative directory of the slot, which puts the pool's state in git's layout,
  against `thread@permanent-worktree-slots@lease-file-owner`.
- **D4, the output** (`thread@permanent-worktree-slots@dispatch-shape`). **Ruled**: the owner approved the default. Default: `take` prints a
  line with the take id, then one line per agent with its slot number, the slot's path, the
  target, the scratch directory and the job count; with `--json`, one JSON object on stdout,
  `{"take", "commit", "slots": [{"agent", "kind", "slot", "path", "target", "scratch", "jobs"}]}`,
  which a workflow takes whole as `args`. Every warning, a stale lease or a skipped slot, goes to
  stderr in both modes, so the JSON on stdout stays one value. `list --json` is one object with a
  `slots` array and a `takes` array. Weighed: one JSON object per line, one per slot, which a
  workflow's `args` cannot take as one value without an agent joining the lines; warnings in the
  JSON, as a `warnings` field, which a brief copying stdout would carry to each agent.
- **D5, the age bounds** (`thread@permanent-worktree-slots@slot-lease`,
  `thread@permanent-worktree-slots@slot-pruning`). **Ruled**: the owner approved the default. Default: `take` prints each lease older than 24
  hours, longer than any review or audit pass the closed issue's instances describe, all held
  within one session; `prune --unused-for` takes no default, since `prune` is run by the owner or
  on the owner's word, who then states the age. Weighed: a bound of one working day, 8 hours,
  which a long audit pass can pass while its leases are live; a default age for `prune`, such as
  14 days, which lets a run without an age delete reports no one chose to delete.
- **D6, the audit workflows** (`thread@permanent-worktree-slots@dispatch-shape`). **Ruled**: the owner approved the default. Default: the
  argument `worktrees` leaves the three workflows and the three argument tables of the
  project-audit skill. Where an agent adds worktrees today, the preflight or the setup agent of
  the design-record and tripwire runs, the preflight of the agentic-workflow run, and the agent
  that sets up the agentic-workflow run's check worktrees, it runs one `take` instead, at the
  commit it adds them at today, so an application run, at `args.applied`, takes its own; its
  return schema carries `take`'s JSON, from which the script builds every later prompt, and it
  writes that JSON beside `groups.json`, where a restart with `from` reads it back with the groups;
  in the agentic-workflow run, which holds no `groups.json`, the preflight writes its take's JSON
  under `<scratch>/preflight/` and the agent that sets up the check worktrees under
  `<scratch>/repairs/`, and the run's report names both take ids.
  Agents that share a worktree today share the one slot of a single `--agent` entry: a drafter
  and then its verifier, and the agents that read the `reading` worktree. The workflows keep
  `args.scratch` as the run's scratch root, since the script names every file under it in its
  prompts, and the empty scratch directories `take` makes for them leave with `prune`. The
  session runs `release` for each take id the run's report names, once the pass's findings have
  their outcomes, where the skill removes the worktrees today. Weighed: the session runs one
  `take` before the run and passes its JSON as `args`, which cannot serve the design-record and
  tripwire runs, whose group count only their preflight knows, against
  `design@agent-skills@one-run-pass`; the take's per-agent scratch in place of `args.scratch`,
  which renames every file the scripts name and the skill documents.

## Harvest

At step 7, under `skill@knowledge-architect-decision-recording` and
`skill@knowledge-architect-issue-tracking`. The recording tests decide whether each decision and
each alternative earns an entry; an item of this row they exclude is named in the harvest's
commit, with the test it fails. The new Component's homes are
`register@worktree-pool@design` and
`register@worktree-pool@rejected`, created at step 3. Each
decision the decided design gives a line of its own takes a slug of its own, as the mappings below
state; a rejected design goes to a `rejected` home only beside a head that cites it, and otherwise
into the `%%` comment or the inline comment that states the decision, with its reason.

| item | home, and the mapping to slugs |
| --- | --- |
| `thread@permanent-worktree-slots@pool-component` | a new head in `register@knowledge-architect@design`, `path@knowledge-architect@docs/design/components.md`, arguing the Component's existence over each default criterion and the signals against a split, beside `design@knowledge-architect@transcript-crate`; the rival shared with the `rewrite` lead and the pool's logic in `check`, `query`, `create` or `git` to `register@knowledge-architect@rejected`; the names, a decision of their own, in the weak form as the owner's choice. `#pool-component → pool-component, worktree-pool-and-klarch-worktree-names`, the thread's slug kept for the decision that the pool is a Component of its own, per `design@agent-skills@thread-slug-is-entry-id`, since it names neither the rival nor a decision the head does not take |
| `thread@permanent-worktree-slots@slot-persistence` | the worktree-pool design home; the per-review worktrees and one target directory shared by every worktree to its rejected home. `#slot-persistence → slot-persistence` |
| `thread@permanent-worktree-slots@pool-location` | the worktree-pool design home; the three locations to its rejected home. `#pool-location → pool-location` |
| `thread@permanent-worktree-slots@slot-naming` | the worktree-pool design home; slots named by axis and fixed classes to its rejected home. `#slot-naming → slot-naming, kind-is-a-preference` |
| `thread@permanent-worktree-slots@slot-lease` | the worktree-pool design home, the exclusive create and the release by take id in one head, the crash recovery, P2's clause and `release --force` in another; `git worktree lock` and the timeout to its rejected home. `#slot-lease → slot-lease, no-timeout-frees-a-lease` |
| `thread@permanent-worktree-slots@take-resets-slot` | the worktree-pool design home, the skip of a slot with tracked changes or a mutation record in it; `git clean -fdx -e target` to its rejected home. `#take-resets-slot → take-resets-slot` |
| `thread@permanent-worktree-slots@clean-under-the-pin` | the worktree-pool design home, the refusal of an unignored target, the rules that count, the two questions and the ask it states, per `principle@ask-by-reliance`, and why no rule of the checker holds the ask, per `principle@ask-checked-where-cheaper`; the clean past the library to its rejected home. `#clean-under-the-pin → clean-under-the-pin` |
| `thread@permanent-worktree-slots@scratch-in-command` | the worktree-pool design home, three decisions; slots named per reviewer, the scratch emptied at the next take and `--scratch <root>` to its rejected home. `#scratch-in-command → scratch-per-agent-of-a-take, take-deletes-no-scratch, scratch-in-command`, the last the decision that `take` makes the scratch |
| `thread@permanent-worktree-slots@slot-pruning` | the worktree-pool design home, with the skips and the take directories `prune` spares. `#slot-pruning → slot-pruning` |
| `thread@permanent-worktree-slots@build-jobs-bound` | the worktree-pool design home, its defeating fact with the restart's confounder. `#build-jobs-bound → build-jobs-bound` |
| `thread@permanent-worktree-slots@target-dir-sentence` | the reason at its one text, a `%%` comment of one sentence beside the sentence in the source of the review skill, naming the rival, dropping the sentence, and why it lost, so that it passes both readings of `issue@agent-skills@a-maintainer-only-comment-of-the-source-gets-two-verdicts`, unless a second text states it; where a second text does, a head in `register@agent-skills@design`, and the rival to `register@agent-skills@rejected` beside it if a recording test admits it. `#target-dir-sentence → target-dir-sentence` where a head is written |
| `thread@permanent-worktree-slots@slot-users` | `register@agent-skills@design`, `path@agent-skills@docs/design/reviews.md`: every text that tells an agent to use a worktree names the pool, durable branch work excluded, stated by several texts; slots for the invariant's subagents alone to `register@agent-skills@rejected`. A second head beside it: the installed text never instructs a session to run `prune` or `release --force`, per `goal@the-owner-decides`. `#slot-users → slot-users, pool-deletions-are-the-owner-s` |
| `thread@permanent-worktree-slots@dispatch-shape` | `register@agent-skills@design`, beside the head of `#slot-users`: one `take`, the briefs or `args`, the setup agent in an audit run, as D6 is ruled; and, a decision of its own, the session never in a slot, argued on the harness's measured behaviour, entry test 3. `#dispatch-shape → dispatch-shape, dispatcher-never-enters-a-slot` |
| `thread@permanent-worktree-slots@git-rs-split` | `git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation`, rewritten, its slug renamed and every reference of the table in "What is already decided" repaired; the incumbent, no split, judged for `register@git@rejected` by the reversal check. `#git-rs-split → git-is-asked-through-invocation`; the thread's name names the change, a split, which misleads about the decision, the one owner |
| `thread@permanent-worktree-slots@lease-file-owner` | a new head in `register@git@design`, with the refusal of `GIT_INDEX_FILE` in `design@git@index-file-variable-kept`'s sentence "`init` alone refuses it"; the pool writing the lock file to `register@git@rejected` beside it if a recording test admits it. `#lease-file-owner → lease-file-owner` |
| `thread@permanent-worktree-slots@slot-as-scratch-worktree` | two decisions. `design@knowledge-architect@scratch-worktree-outside-git-rules` restated in place at step 5, its slug kept, the slot within the owner's scope on the owner's word and on `argument@permanent-worktree-slots@arg-24`; Q1 (b) to `register@knowledge-architect@rejected` beside it if a recording test admits it. And Q3 (A): `principle@a-tool-s-writes-lose-nothing-the-project-wrote` rewritten in place in the principles home, `register@principle`, `path@knowledge-architect@docs/principles/the-tools.md`, at step 3, its slug kept, on its argument, `argument@permanent-worktree-slots@arg-44` with `argument@permanent-worktree-slots@arg-24`, and its cost, naming no one; Q3 (B) to `register@knowledge-architect@rejected`, cited by the principle, if a recording test admits it. `#slot-as-scratch-worktree → scratch-worktree-outside-git-rules, a-tool-s-writes-lose-nothing-the-project-wrote` |
| `thread@permanent-worktree-slots@writer-copy-count` | `design@knowledge-architect@a-copy-of-the-writer-per-crate` rewritten in place, its slug kept: a fork no goal ranks, in the weak form as the session's ranking, naming no approval; its "the owner approved it" for the earlier ranking is brought to the same form. `#writer-copy-count → a-copy-of-the-writer-per-crate` |
| `design@knowledge-architect@git-crate`, `design@knowledge-architect@checker-asks-git-through-the-crate`, `rejected@mutate@worktree-holds-the-mutation` | rewritten, a member added, and an exclusion rewritten, per "What is already decided" |
| the touched heads and principles of "What is already decided" | each gains `worktree-pool` or `worktree` as its member, after step 6 |
| D1 to D6 | ruled: each lands with the head of its thread as the session's choice; the head names no one as the source of the approval, per `primer@design-heads` |
| P1 to P8 | P1 is AC1; P2 and P7 are clauses of the design; P3, P5 and P6 are claims; P4 is dropped by condition 1; P8 is resolved. None is written as a tripwire unless the harvest finds one admitted by the four conditions of `skill@knowledge-architect-decision-recording@ruled-tripwires` |
| AC1 | reported on at the landing; spent, or, if it recurs, judged as a cause by `skill@knowledge-architect-decision-recording@ruled-tripwires` |
| this spec | deleted in a commit of its own after the review before the merge, cited as `spec@plans@permanent-worktree-slots` |

## Later consequences

- The saved workflow of `issue@agent-skills@a-saved-workflow-runs-the-review-before-a-merge` calls
  `take`, or takes its `--json` output as `args`; its design starts from
  `thread@permanent-worktree-slots@dispatch-shape`.
- `rejected@mutate@worktree-holds-the-mutation` rests on the cold build of a new worktree, and
  says a shape that removes the cost reopens it; a permanent slot is such a shape. This work does
  not reopen it; a later proposal of a mutation run in a worktree can cite the pool.
- The merge of the branch adds a published crate, so the owner publishes its placeholder, as
  `skill@klarch-release@new-crate-placeholder` says.
- The split of `path@agent-skills@content/skills/planning/SKILL.md` waits for
  `issue@agent-skills@the-planning-skill-source-is-past-one-read`.
