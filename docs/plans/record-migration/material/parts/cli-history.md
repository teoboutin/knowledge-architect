# How klarch's command line came to parse, refuse and dispatch as it does

Question: how did the command line of `klarch` (crates/cli) come to parse, refuse and dispatch commands as it does, and
to be embedded in projects' own binaries? Which problems were real?

Read at `767ec17aa` (pool slot 13, nothing changed there). Left out as asked: the promise of the argument structs (Q1507) and
project creation. This builds on `docs/plans/record-migration/material/root/crates-history.md`, called "crates report" here. The report on the crates today is crates-today.md beside it.

How to check: `SESSION Lnnn` is `cargo klarch transcript show --all-projects --conversation SESSION --from-line nnn`.
`codex` is `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`. `split plan` is
`git show 00533a5ca^:docs/plans/milestones/component-split/README.md`. `history plan` is
`git show 757b316bc:docs/plans/milestones/history-commands/README.md`.

**Limit.** No transcript on this machine is older than late November 2026. Owner words before that are quotations copied by agents
into plans ("second hand"). Spelling is the owner's.

## 1. What matters for the rewrite

1. **Four problems were real, each with an observed failure.** Silent acceptance of wrong options (August), a panic on a closed pipe
   (September), a second project binary having to copy dispatch exceptions (October to December), and commands acting on
   the wrong project when repositories nest (December).
2. **Two needs are the owner's.** `history` outside adopted projects, and parsing grouped in the top crate.
3. **The owner called today's shape a "significant architectural issue" and the design page does not say so.** Parsing sits
   in `main`, and commands print, so tests must start the binary (section 3). Only issues in other components hold it.
4. **The typed forms beside `find` and `locate` have lost their reason to be public.** Dispatch is shared now. No local consumer
   uses the typed forms, and all three use `locate`. A repair agent chose them to avoid breaking builds.
5. **`general.md` never mentions `mutate`,** the third command that runs without a manifest.
6. **Exit code 2 no longer means "nothing was written",** and the page says so correctly. Keep that.

## 2. Timeline

| When | What | Source |
| --- | --- | --- |
| 31 Aug | Three rules written, then parsing moved to clap, in the owner's game project | `54646a9fa`, `6d93c217a` |
| 31 Aug | Review finds the same defect surviving clap: a filter parsed and never read | `8577fd7db` |
| 6 Sep | A closed stdout exits 2 with no panic | `989352f26` |
| 27 Sep | Commands move from the binary to a library module, `locate` and helpers public | `64ae0c4f4` |
| 21 Oct | `init` must be dispatched before a project is located, in every binary | `af1604100` |
| 6 Nov | Parsing in the top crate, logic in typed functions. Refusals tested over every command | `a2a8eb6a8`, `941a3007a`, `6a609fd15`, `f83c8cae4` |
| 11 Nov | Gates that could not start exit 2 | `374ca6ae8` |
| 12 Nov | Dates, patterns and project names checked while parsing | `4c4a28e1b`, `7173deede` |
| 5 Dec | `history` without a manifest, typed forms, nested repositories | `42b1ebdb9`, `757b316bc` |
| 6 Dec | A closed stderr no longer panics | `f92499e30`, `5efab3b5d` |
| 7 Dec | The checker's commands return values | `d83086994` |
| 19 Dec | One shared dispatch for all binaries. `mutate` without a manifest | `5b6e5dc4e`, `83cb6a8e9` |
| 23 Dec | Pool commands refuse to act on an enclosing project. MCP and its dispatch removed | `6f7516e34`, `0745352ef` |

## 3. Where the owner asked, limited or doubted

- **Tests forced through the binary (14 Dec, 79378b66 L2556).** Asked what the nested build of klarch is for, and told that
  `Cli::parse` sits in `main` and `cli::run` prints: "The fact that we can't test in process and are forced to use the real binary IMO is a significant architectural issue from the way I
  see it. I'd consider improving on that. By having Cli::parse be a function, and cli::run pure. / The binary would just be a
  shim around those functions and we would be able to either just trust it works (if its only a few simple function calls that are
  duplicated in a test case I guess we can trust it tbh), or just do a few smoke tests of the binray from the usual build from a
  separate "gate" of cargo x gate. This is more work though, not for this session. That would save a bit of test time already IMO."
  Held in `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary`. The part still to do is
  in `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`. Not begun for five crates' commands.
- **The same idea as a method (16 Dec, codex L3641).** "Formally I split concepts like this: Model(=data we operate on), Logic(=how we
  operate on it), Input(=what operations we want to perform, asked by a user), Render(=how to display). / Logic takes Model and Input
  and returns something to Render." Asked in the same message to "consder a shape of publishing multiple binaries", then dropped by the
  owner (crates report, section 7).
- **Refactoring to be recorded.** The owner approved that typed commands keep printing, and "asked that the refactoring be recorded"
  (`6a609fd15`, second hand). Later done for the checker only.
- **A limit on testing refusals (6 Nov, second hand).** The session proposed to extend the test over every command to two more kinds of
  refusal, "and the owner refused: the goal is probably enough, and the effort on a test of every breach stays reasonable" (`f83c8cae4`).
  The commit records a wider view: most goals cannot be met by a mechanical test, and those are probably the ones of most value.
- **The rule on refusals was demoted by the owner.** It is "more of a secondary one, aimed, the owner thought, at a better experience",
  against the main goal of bundling the crates and concentrating the parsing (`12a961a85`, second hand).
- **Refusing builds of another checkout.** "Do you think the refusal of binaries from other checkouts is truly useful ? I wonder whether it
  might be guarding an unlikely failure mode." (19 Dec, codex L61303). The agent answered from the incident in `d3197be07` and
  said it would record a narrower rule for reconsideration. That rule belongs to `check`, but `Embedding` requires its inputs from every host.
- **Too many commands (20 Dec, codex L69595).** "two commands, klarch show and klarch list." "list only shows titles, slugs and provenance in very
  compact formats, used to discover what exists." "I'd consider moving klarch anchors and klarch issues as subcommands of these two. I think we
  have accumulated two many direct subcommands of klarch, this makes the help message are to navigate. klarch id might no longer be very
  useful too." Limited by: "But TBH a redesign of the cli of klarch might be out of scope today". Held without attribution in
  `issue@cli@discover-and-read-project-knowledge`. This is the cost side of "one program lists everything under `--help`".
- **What klarch cannot refuse.** On a scratch package taken over by Cargo: "refusing would not change anything. Since in that case the cargo
  klarch command does not even get reached. Nothing that can be coded inside klarch can change that." (137579f3 L2594).

## 4. Behaviour by behaviour

### Clap instead of a hand-written parser

- **Problem, reproduced twice.** `outstanding --issues --tripwires` printed "0 open issue(s), 0 tripwire(s)" and exited 0 while 60 issues
  were open. `check --bogus`, `model zzz`, `rules show --write` and others were accepted and ignored
  (`git show 54646a9fa^:tools/knowledge/docs/open-issues.md`, rerun in `6d93c217a`).
- **Was anybody hurt?** The entry gives the risk: every session was told to run that command first, and a zero reads as "nothing
  outstanding". I found no session misled in practice.
- **The owner's part.** An agent's issue says "The owner intends every CLI-taking tool in this repository to parse through clap (or
  an equivalent crate)". No quotation survives.
- **Clap does not close it.** The same day a reviewer found `outstanding --issues <text>` printing a tripwire. The option was declared,
  parsed and never read (`8577fd7db`). `general.md` does not carry this limit. It is the lesson most useful to someone adding an option.
- **Gain not recorded.** Parsing before looking for the project made `--help` work anywhere. The README still promises it.
- **Seen since.** I scanned the Claude Code sessions for shell calls that name klarch and print a clap refusal. About 26 were for an undeclared
  argument of klarch. Many were reviewers trying it on purpose. The slips I checked by command were guesses: `partition --component` (option is `--anchor`),
  `transcript search SESSION PATTERN` three times, `transcript search --containing`, `worktree take` with bare names. Under the old parser
  `partition design --component core` would have answered for all components.
- **A usability lead.** Three separate sessions gave `transcript search` a session id. The command cannot search one session.

### Wrong combinations of options

- Refused twice, by clap and again by `cli::run`. The incident behind the second: `run` let `--fix` win in silence over `--staged` in a value
  built by hand (`a2a8eb6a8`). An agent found it while moving code. Nobody built such a value in use.
- "A type of the domain" is an agent's refinement. It has an issue saying nobody compared it with a plain refusal
  (`issue@knowledge-architect@the-head-on-a-refused-argument-combination-names-no-nearest-rival`).
- **In ordinary use I found one such refusal,** `worklist --titles --since` (f4329053 L3244), a command since removed. The other eight were trials.
- **Cost:** two spellings of each rule. A binary test cannot tell which one refused, so a unit test of the declaration was added
  (`a37dafa73`). The report on the crates today found eight tests for the second refusal. This follows Q1507.

### Values checked while parsing

- Rests on the owner's sentence, second hand: "grouping the parsing logic, and any meaningfull verification that can be applied at
  parsing, is more convenient, while the application logic should be mostly pulled from other crates (or assembled from high level logic
  that is provided by other crates)" (split plan, arg-35), and on the split "an invalid invocation is the parser's and an invalid request the tool's"
  (`12a961a85`).
- **One real defect:** `--since 2026-13-45` was accepted and answered with exit 1, "nothing found" (`4c4a28e1b`).
- **A trap, met once:** once clap refuses a value, no binary test reaches the tool's own check. Its removal passed every test, and two reviewers noticed
  (retrospective 2026-11-12, value-checks-while-parsing, P1). `general.md` keeps this under clap, without the incident.

### Where parsing belongs

- The owner proposed it, asked for a challenge, said of the opposite "I think this is quite a good shape too", then
  "command-parsing-home I think your synthesis is right." (split plan, arg-61, arg-100). So: an owner preference for convenience,
  plus an agent's synthesis. Not a ranking against a defeated rival.
- The agent's arguments were clap out of other crates' interfaces, one home for shared conventions, and a frontend that is no command line. The
  accepted cost was that "Each new command touches two crates" (arg-77).
- **What changed since:** other crates are internal, so clap in their interface would harm no user. No other frontend exists. MCP, the one
  that did, was removed on 23 December. The convenience remains.
- `gates` and `mutate` declare their own arguments because each project's binary offered them. `mutate` is now in klarch as well, and `cli` simply
  nests its enum. That is a working example of the other shape inside `cli`.

### Commands as a library module, embedded by projects

- **Origin.** On 27 September the game's rules became an extension, and its binary needed the same commands (`64ae0c4f4`). A binary crate cannot be a
  dependency, so the commands had to move to a library. Supported by that fact and by thaum, which still does this.
- **Second use.** Any Rust project pins the checker by compiling it into its maintenance binary, with no extension. The owner confirmed it as
  the recommended installation, with a hedge: "q569 I think yes. At least I see no clearly better shape right now" (codex L43741).
- **The owner would like to end the first use.** "TBH in the long term I'd actually prefer getting rid of the Rust extension capability."
  (same line). Open in `issue@knowledge-architect@distribution-without-rust-extensions`. The library module would then serve pinning only.
- "The copies would drift" was a prediction in September. Dispatch code, which was copied, did vary (next).

### One shared dispatch

- **Problem.** Each binary spelled the exceptions itself. `init` (0.9) and `history` (0.12) each needed a changelog entry telling projects
  to add an arm. Without it "the binary still compiles, and its `init` refuses inside a project and cannot run outside one".
- **What happened to consumers:**

| Project | Pin | `init` arm | `history` arm |
| --- | --- | --- | --- |
| rootpoint | 0.8.0, before both | no | no |
| ventus | 0.11.0, before `history` | yes | no |
| thaum | 0.12.0 | yes | no, left out knowingly: its manifest is at the root (retrospective 2026-12-14, thaum-pin-move-0-12, "The `history` arm") |

- So the copies differ, one by choice, and I found nobody who met a failure. The cost was one manual step per exception and per project.
- **Trigger.** An agent proposed it when internal worker modes would have added more exceptions (codex L43732). The owner: "q570 yes."
  Those modes are gone. The older reason stands.
- **Not released yet.** 0.12.0 has no `Embedding`, and no consumer uses it.
- **What it does not cover.** thaum has commands of its own, `rules`, that need the project found and both refusals applied. `Embedding` has no
  call for that, so thaum must keep `locate`, `refuse_a_foreign_build` and `refuse_another_version`. Do not hide these three with the others.

### `init` before a project is located

- Follows from what `init` does. Nothing else to argue. The owner runs it "from a global user scope install of the klarch binary that I did myself"
  (init spec, arg-19, second hand).

### `history` and `mutate` without a manifest

- **`history`: the owner's request.** "I'd keep it as a subcommand of klarch. However, I'd like for it to allow running in a repository
  that has not adopted klarch. There is little reason to require this for this specific command. It can be required for the others."
  (7a1532b1 L556). The agent objected that a goal excluded it. The owner changed the goal: "So I'd like to also be
  able to use the history part elsewhere through the same command." (L600).
- **`mutate`:** the owner's "q572 yes" to an agent's proposal (codex L43741).
- **Used that way?** Not that I can see. I found no `klarch history` run in another project of the owner that has not adopted klarch, and the klarch installed at user scope here is
  0.10.0, which has no `history`. The need is stated, not yet exercised on this machine.

### A manifest above the work tree

- **Found by an adversarial reviewer, decided by the session** (`757b316bc`, "as the session decided it"). In a repository nested in a project,
  `history` read the outer project's base and met its version refusal. I found no sign that the owner was asked.
- **The same cause did real harm elsewhere.** `worktree prune` typed in a trial repository inside scratch deleted the outer project's reports, in an
  investigator's trial (`loss-today.md` D3, repaired in `6f7516e34`). Scratch directories lie inside the checkout, so nested
  repositories are ordinary here.
- **The two answers differ for a reason.** `history` works on the inner repository, which needs no manifest. The pool refuses. `history` compares top levels, the pool compares Git's common directories,
  because all worktrees share one pool. The code comment says this. `general.md` tells only the first half.

### Typed forms beside `find` and `locate`

- A repair agent added them during a plan review (7a1532b1 L2520, "no extension binary breaks"). The owner received that report and replied
  about other matters (L2553).
- **The break was real but small.** thaum, rootpoint and ventus each call `cli::locate()` in a closure with a `String` error.
- **Their reason is gone.** They were public so that each project's `main` could tell "no manifest" from "unreadable". Only
  `Embedding::dispatch` does that now. In this repository the only callers are `dispatch.rs`, `locate` and tests. No consumer names them.
- So the open issue asks whether to replace the `String` forms. A better question now is whether `locate_typed`, `history_without_manifest`
  and `history` should stay public at all. They shipped in 0.12.0.

### How refusals are tested

- One test walks the declaration and gives every command an unknown argument, future commands included. The owner had asked that future commands be covered
  without a list (`f83c8cae4`).
- **What it can catch:** a command that accepts free text beginning with a dash. Recorded mutation: `allow_hyphen_values` on `id`. A second mutation
  survived and showed nothing (`6a609fd15`). Mostly it tests clap.
- **What it cannot:** an option parsed and never read, and a write outside the work tree, since it compares `git status`.
- `cli_declaration_is_consistent` has a better reason: clap reports a malformed declaration only when a command reaches it.

### Exit codes

- **Two incidents.** Usage errors of `mutate` shared exit 1 with "the mutation is still in the tree" (`54646a9fa`). Gates that never
  started exited 1 like a failed gate (`374ca6ae8`). No owner words on either.
- **The first repair introduced a defect.** Codes were moved in bulk from 1 to 2, and `mutate restore` then exited 2 with the mutant
  still in the file (`8577fd7db`).
- **Exit 2 and "nothing written".** The session proposed, and the owner agreed, that the promise holds for a refusal by arguments alone, and
  that a failed write may use 2 (`f83c8cae4`).
- **Closed stdout:** `show ... | head` panicked. Real, and part of normal use (`989352f26`).
- **Closed stderr:** measured by an agent with a script (`964bc94fc`). No user report. The repair touched nine components and asked consumers to edit
  their `main`. thaum did.

## 5. The arguments in `general.md`

| Subject | Argument | Support |
| --- | --- | --- |
| `the-commands-are-a-library-module` | A binary cannot be depended on | Yes |
| same | Generated instructions need one spelling | Yes. The owner reasoned that installed text needs it "so as not to need many substitutions" (`6a609fd15`, second hand) |
| same | Exceptions repeated in three places | Yes |
| `init-is-handed-over...` | `run` needs a manifest | Yes, by construction. Hardly a subject alone |
| `history-is-handed-over...` | The mechanism | Yes, but the owner's reason is missing |
| same | Rival: each binary calls the history crate | An agent's. Overtaken by shared dispatch |
| `a-manifest-above...` | Base and pin belong to the outer repository | Yes, reproduced. Decided by the session |
| `typed-forms...` | Breaks extension binaries | True for three projects. The purpose has gone |
| `command-parsing-home` | Clap's version stays out of the other crates | True, but those crates are now internal |
| same | One home for shared decisions | An agent's. The owner's word was "more convenient", which is missing |
| `arguments-parse-through-clap` | Gates read codes, wrong options were ignored | Yes. The incident and clap's limit are missing |
| `a-refusal-by-arguments-is-tested...` | The owner ranks effort above detection | Supported at second hand. "which no goal ranks" is filler |
| `exit-code-ladder` | 2 separates "never ran" from "no" | Yes, two incidents, neither named |
| `a-refusal-by-arguments-writes-nothing` | A caller can retry safely | Reasonable. No incident of a refused call that had written |
| same | Rival: check while writing | Constructed. I found nobody proposing it |

At the root, `a-value-alone-is-checked-while-parsing` rests on the owner's split and omits it. `one-program-for-the-tools` still lists only `init` and `history` as running without a manifest.

## 6. Issues

| Issue | State |
| --- | --- |
| `issue@cli@the-typed-forms-head-defeats-its-rival-by-a-migration-alone` | From the 0.12 release review. Holds, and shared dispatch changes the question (section 4) |
| `issue@cli@discover-and-read-project-knowledge` | The owner's idea (section 3), which the issue does not say. Holds. It was put off for its scope, not rejected. The guessed `--component` supports it slightly |
| `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary` | The owner's. Holds. Belongs in the reader's path from `cli` |

## 7. What nobody weighed

- Whether the older entry points stay public beside `Embedding`.
- How a project's own commands should get the same refusals.
- Whether each crate should declare its own arguments now that those crates are internal and `mutate` already does.
- Whether a command parsed before the project is found should tell the user about a nested repository. `history` proceeds in silence.

## 8. Learned about external tools

| Finding | How observed |
| --- | --- |
| Clap checks a declaration only when an invocation reaches it. Call `Command::debug_assert` in a test | Existing test and its record |
| Clap prints the doc comment of a flattened command enum as the program's own description under `--help` | Comment on `Command` in `src/cli/mod.rs`, `a024fa9c1` |
| Clap cannot compare two values. An error raised in the conversion must be formatted against the subcommand, or its usage line names the program | `ChangelogArgs`. Seen as "Usage: klarch <COMMAND>" in reviews of 27 November |
| On Linux a Rust program started with stdout closed (`>&-`) finds /dev/null there, so it cannot notice and exits 0. A pipe closed during the run is noticed | `strace`, `304a590cc` |
| Rust ignores SIGPIPE, so `print!` and `eprintln!` panic and exit 101 | `989352f26`, `964bc94fc` |
| In a submodule, `git rev-parse --show-toplevel` names the submodule | Git 2.53.0, recorded in `general.md`. Not rerun |

## 9. What I examined, and gaps

- Owner messages of all projects by five word searches, then the surrounding exchanges. Search shows the start of a line, so a remark deep in a long
  message can be missed.
- Git history of `crates/cli` and its predecessors, the split plan, the init spec, the history plan, retrospectives by search and
  the ones named here. Old review reports only through commit messages.
- `main.rs` of thaum, rootpoint and ventus as they stand.
- Counts of refusals come from `scan.py` here, over Claude Code files only, not Codex. They are orders of magnitude. A call is counted when
  its text names klarch, and I separated trials from slips by reading short extracts.
- Tried today with the release build: unknown option, wrong pair, second pattern and `init` in a project each exit 2. An empty list exits 1.
- `general.md` and the issues were opened after the search, except that a listing of issues printed two of the issues earlier.

## 10. Questions for the owner

1. **Keep `cli::locate_typed`, `cli::history` and `cli::history_without_manifest` public?** Recommendation: make them internal in 0.13, and keep
   `locate` and the two refusals for thaum's own commands. No local project names the three. It changes the published interface.
2. **Is making parsing callable and `run` free of printing still wanted, and when?** Recommendation: say on the design page that you want it, keep the work
   in its issues, and do it after 0.13. Otherwise the page presents today's shape as settled.
