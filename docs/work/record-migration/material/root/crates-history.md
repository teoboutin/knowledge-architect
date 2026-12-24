# How the workspace came to be divided, and what users were told they may rely on

Read at `dcabc64d0` (pool slot 3, nothing written there but the build).

How to check a quotation:

- `SESSION Lnnn` is a Claude Code or Codex line. Read it with
  `cargo klarch transcript show --all-projects --conversation SESSION --from-line nnn`.
  `codex` stands for `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`.
- `split plan` is `git show 00533a5ca^:docs/plans/milestones/component-split/README.md`, by thread or argument number.
  `integrated-tests spec` is `git show 00533a5ca^:docs/plans/milestones/component-split/integrated-tests.md`.
- `v0.1 plan` is `git show fdde69bec^:docs/plans/v0-1-extraction.md`.

**Limit on the sources.** The oldest transcript on this machine is from late November 2026. The decisions of
27 September to 7 November (extraction, facade, the big split) survive only as owner quotations copied into plans by
agents. I treat those as the owner's words at second hand. Each one names its round but cannot be checked.
Spelling is the owner's throughout. A slash
inside a quotation marks a line break, and [...] marks what I left out.

## 1. What matters most for the rewrite

1. **The big split has a real reason, and it is not the one the record repeats.** The owner wanted tools over the
   record that need no check, a place for planned consumers, and a binary on top. The "default component criteria"
   paragraphs (one purpose, own tests, one domain, signals) were filled in later by agents to satisfy a skill. No
   owner statement or incident stands behind them.
2. **The owner later doubted how fine the split is, and never closed the question.** 6 December: one klarch crate with
   modules, plus gates and mutate, "would be easier to manage". 20 December: fusing check and model "start to look
   more natural to me". Neither `components.md` nor `naming-and-packaging.md` says so. An open issue does.
3. **Three subjects are false today.** `klarch mutate` exists since `83cb6a8e9` (19 December, owner's yes to Q572) and
   `cli` depends on `mutate`. `design@knowledge-architect@mutation-command-host` still says "`klarch` is no host either"
   and that no crate of the checker links it. `build-or-test-tools-outside-klarch` states a rule that this breaks, and
   `one-program-for-the-tools` leans on it.
4. **What users may rely on is the best supported part.** The owner opened it, gave the problem, the rule, the
   examples and the counter-example, and later corrected an agent's version of the argument.
5. **"A smaller build for readers" is nearly empty for Query.** Query pulls 38 packages, Check 39. The difference is
   `check` and `methodology`, both ours. The argument is real for the Git tools (1, 2 and 7 packages against Model's 37).
6. **Costs nobody has put in the record.** Three published crates at 0.9, fourteen at 0.12. Seven crates added on 17 to
   19 December were removed on the 23rd, and the owner said an earlier removal of crates lost knowledge.

## 2. Timeline

| When | What | Source |
| --- | --- | --- |
| 13 Aug | Checker lives in the owner's game project as `tools/knowledge`, with `documentation` and `rules` crates | `1d94f7614` |
| 27 Sep | Core separated from the game's rules, which become an extension | `96879a80c`, `baa4ebf43`, `bd3b2c4dd`, `7c73d8c40` |
| 1 Oct | Own repository. Checker library and binary merged into one crate, installed text in a second, `xtask` | `831519e8b`, v0.1 plan |
| 2 Oct | `gates` published. First public API designed. 0.1.0 | `55b23baba`, v0.1 plan 3.10 and 4.4 |
| 1 Nov | `mutate` created, first released with 0.10 | `5a53f951d` |
| 2 to 7 Nov | One crate becomes eight: `git`, `model`, `check`, `cli`, `query`, `transcript`, `create`, `testing` | `d0df54486`, `d2793f997`, `54327e979`, `941a3007a`, `3c8c6125d`, `d04705b91` |
| 26 Nov | `cargo-reader` | `2f0a83aa1` |
| 5 Dec | `worktree-pool`, `history` | `64bfa00b3`, `3cf1805cc` |
| 5 to 6 Dec | "Consumer interface" discussion and its application | b6878ddf |
| 7 Dec | Findings become an enum, checker commands return values | a3408280, `01287c0a2`, `d83086994` |
| 17 to 19 Dec | `methodology` replaces `agent-skills`. `work`, `agents`, `claude`, `codex`, `orchestration`, `local-state`, `execution`, `journal` added | `25ec38900`, `4ef7a5941`, `983da9f66` |
| 19 Dec | `work` removed. `klarch mutate` added | `5f883f650`, `83cb6a8e9` |
| 21 Dec | `knowledge` parent component, no crate | `1a9351476` |
| 23 Dec | Seven of those crates removed. `version-control` parent, no crate | `0745352ef`, `56e9dc559` |

## 3. Where the owner asked for something to be recorded, or limited a rule

- **Semver for documented items only.** An agent had written that a rival was the convention every project follows. The owner
  answered: "The important point to record is that it is normal behavior for a project to have "documented breaches" on
  semver versionning. Here we took the opposite approach of semver only for documented items, which is more natural IMO
  when the project serves a specific purpose and use case, opposed to the Rust project which need to serve many different
  users and shapes and environments, and is very large, so maintaining the documentation of what is public would be the
  harder method." (b6878ddf L2437). Just before: "And it is impossible to follow in a project split under multiple crates
  like here IMO." (L2392). **`this-repository-s-consumer-interface` does not carry this.** I found the comparison only
  in the methodology's grounding, `rust-compatibility-policy.md`.
- **Split too fine: open an issue.** "Open this as a design issue, but no need to discuss it yet. We will apply slice 2
  after this. / merging all our crates back is too large of a change right now IMO. / The reexport visibility will rely on
  reviews and design heads that correctly list what is public for now" (b6878ddf L8091). It is
  `issue@methodology@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`.
- **A second reason to change does not justify a crate** (a47600b3 L15, section 5).
- **"Give Git its own crate" is not worth a record.** "Under our current conception of useful knowledge, "Give Git its own
  crate" would not earn a record IMO. "Centralise Git access through one crate" is a principle ( though I would reword it)
  that would be nested in the subject of "how to provide flexible access to drive git from rust code in a safe and well
  tested manner" which arose because "several of our tools need to read or modify git history" and to which the answer is
  to provide a centralised wrapper and making sure future work follows it goes through declaring a principle." (codex L69463).
  This is the owner's model for every "X is a crate of its own" subject in `components.md`.
- **Drop the question of what `check` may depend on.** "actually I think this issue can be dropped. It serves little purpose
  to discuss it before any feature even exists that might need the result of this discussion." (0cd7bacd L730). The owner
  later chose to leave the content in Git history only (L2879).
- **Commands that return data:** "refactoring commands so theh return data should be recorded in issues." (split plan, D5).
- **A public "a function stays public whether or not a crate calls it" clause** "is no longer needed, since changing such a
  visibility on a need would no longer be a significant change, with no impact on API. / To consider later anyway"
  (b6878ddf L9865).
- **Limits on an intermediate component:** it groups what several components share, and never holds Rust code
  (split plan, thread `intermediate-by-shared-design`; codex L69279: "yes knowledge component would have no rust crate, I
  think this was already a key principle").
- **Argue "one program" in the record.** "Hold it now. TBH I would not call that a full design decision in itself." and "It
  reverses nothing that exists right now, just adds a head to argue something that already exists." (c2ce8874 L859; the
  arguments are in section 7).
- **Checks and history.** "I think that the more general decision that a check reads no history beyond the branch deserves its
  own design head. [...] reading past history creates an infinetely scaling cost for all future piece of work, that we have no
  way to control." (00eafce0 L90).
- **Doubt kept on purpose:** asked whether the criterion for tools outside `klarch` was settled, the owner chose "Doubt
  stays" (c2ce8874 L3491).

## 4. Boundary by boundary

"Alone" counts non-merge commits that touch the non-test source of that crate and of no other crate of ours, from
8 November to 14 December, between the big split and the redesign. Script: `cochange.py` in this directory. A commit here
can bundle several repairs, so the figures understate independence.

| Crate | Commits | Alone | Most often with |
| --- | ---: | ---: | --- |
| check | 168 | 72 | model 77 |
| model | 143 | 57 | check 77 |
| cli | 78 | 5 | query 34, check 26, model 25 |
| git | 77 | 30 | check 18, cli 17, model 16, history 14 |
| query | 70 | 23 | cli 34, check 24, model 21 |
| transcript | 55 | 25 | cli 18 |
| history | 33 | 8 | cli 16, git 14 |
| worktree-pool | 32 | 11 | cli 12 |
| xtask | 31 | 9 | gates 10 |
| gates | 28 | 13 | xtask 10 |
| create | 26 | 4 | check 20, cli 14 |
| mutate | 15 | 9 | check 4 |
| cargo-reader | 7 | 4 | check 2 |
| testing (its small library) | 4 | 0 | model 4, check 4 |

### Library and binary: joined, then separated

- **Joined at 0.1.** The agent's ground: the library already depended on clap, so a separate binary saved nobody
  anything (v0.1 plan 3.1). The owner had wanted one published package for everything. That failed on a Cargo fact: a
  package holds only files under its own directory (3.2).
- **Separated in November.** A command that depends on the checker could not live inside the checker's crate without a
  cycle. The owner: "I think it is better to have the binary as a "top level" crate, such as the cli crate you proposed, which
  pulls the logic from the others and implements the interface, potentially pulling rendering logic from another crate if
  that applies (such as a project with a gui). Though the difficulty here mostly came from our own recorded decision,
  which is quite old, made for reasons that no longer apply identically, and can be reversed." (split plan, `cli-crate`).
- **Supported:** the cycle, and the owner's own preference. **Cost since:** `cli` is almost never changed alone. That was
  accepted ("Each new command touches two crates", argument 77, an agent's).

### Model apart from check

- **Reason, the owner's.** "my argument was that render would only need the model (and the scanner which builds it from
  disk)." (argument 26). "For now, there is mostly worklist and show, as well as the planned render, which do not need the
  checker. This is already non negligible." (29). "check::foundation phases 1 to 3 are basically checking that the model is
  right and can be properly scanned, not checking the content. It probably belongs with the model and scanner, not the
  checks." (68).
- **Against it, also said then.** The owner: "the model and scanner might have limited testability as a standalone crate if
  split from checker." (27). An agent first argued that almost every change would cross the boundary, then retracted it
  after counting 44 of 99 commits touching both (45).
- **The planned consumer changed.** On 17 December the owner replaced the rendered site with "more a gui, without edition
  capability though, able to load the project model and render it and make it explorable easily", which "ultimately it would
  build on webasm to publish as an interactive static page with bundled project model". The limit: "Absolutely not something to
  design now, but this should help clarify the goal, and diferentiate it with the technical solution." (codex L27239). So a
  reader without the checker is still wanted, and still does not exist.
- **What happened.** 77 of 234 commits touching either touched both. The planned `render` was never built, nor was a
  search command. The owner on 20 December: "check might belong there too, but I'm less sure. tbh once model is
  ocnsidered as only implementation of a specification of knowledge architecture that is designed separately, fusing check
  and model in one crate start to look more natural to me. They already share a lot. / This whole reorganisation of the
  crate might not be warranted right now, but at least we need to identify where to record what." (codex L68653). The agent
  answered that Query reads without Check or Methodology and left the question open (L68675, L68700).
- **Measured now:** `cargo tree --offline --locked -e normal,build`, unique packages: model 37, query 38, check 39. So the
  separation spares Query our own check code (about 19,000 lines with tests) and no external dependency.

### Query

- **Reason, the owner's:** "I also had in mind one crate for tools that use the scanned models to provide useful
  functionalities (includes the worklist)." (31). On its purpose: "this would be the goal of query: improve efficiency of
  agents by providing power tools that query content of the scanned documents. tools that are not querying the documents go
  in a crate for the subject (such as rewrite)" (split plan, `query-crate`).
- **Name:** "I like query more than explore."
- `query-depends-on-no-check` is held by a test, `crates/testing/tests/dependency_rules.rs`. Nobody was ever hurt by its
  absence. It follows from the owner's argument 29.
- `klarch changelog` sits there although it reads no record. I found nobody weighing that placement. The discussion around it
  (c2ce8874 L859 to L1033) was about making it a command of `klarch`, not about its crate.

### Git

- **Reason.** The owner planned history rewriting, which would need "both a model of git command, and a way to read tracked
  file and commit content, as a foundation" (argument 2). The agent's deciding argument: otherwise that tool "would depend
  on the whole checker (tree-sitter, pulldown-cmark, toml_edit) just to reach a module that is `pub(crate)` today" (7).
- **Supported twice over.** The predicted users came: `history` and `worktree-pool` in December, and `gates` for its
  clean-tree check. `git` has no dependency at all, `history` has only `git`.
- The owner names it as the example of something no outsider should use (section 6).
- "The Git tools do without the checker" was never weighed as a lasting rule. That finding of the earlier part stands. The
  one real need is the owner's use of `history` in repositories with no manifest (7a1532b1 L556, L600).

### Cargo-reader

- **Trigger:** the changelog work needed facts of `Cargo.toml` in `model`, `check` and `query`. An agent proposed the crate
  by analogy with `git`, against a module of `model`.
- **The owner judged it afterwards.** Shown that it failed the owner's own reuse test, the owner said: "I do think
  cargo-reader and transcript as their own crates were correct choices. The "domain" test was the criterion I was missing,
  good idea." (a47600b3 L172). So the "own domain" ground is an agent's, adopted by the owner with that praise.
- **Name:** "knowledge-architect-cargo as a name was a bit misleading, makes it look like we would reimplement it"
  (0cd7bacd L617).
- "No other crate may parse a `Cargo.toml`" (`tools-read-cargo-through-the-crate`): an agent's rule. No incident found.

### Transcript

- An agent's proposal. The code imported nothing of the checker and follows a harness's format (arguments 9 and 10). The
  owner agreed to the table, then confirmed the choice (above).
- **Later support, the owner's:** "The only truly valuable tool we have is being able to easily discover, extract and render
  transcripts for investigation and storage in git history." (c751a0e2 L335). It was the one part kept when the
  worker manager went. It is also the clearest case of independent change among klarch's commands (25 of 55 alone).

### Worktree-pool

- **Need, the owner's:** rebuilding a heavy project for each reviewer (5cd482cf L13). The crate was the agent's proposal:
  "pool-component agreed, what would you call it ? I'd call it worktrees I think." (L537), then "hmm call it worktree-pool
  and klarch worktree as the command" (L578).
- **The naming subject invents a ranking.** It says the owner ranked "a crate's name that sets the pool apart from the
  worktree operations that stay in `git`" above sharing one word. The owner gave no reason.

### History

- **Need, the owner's:** "agents have a hard time manipulating git history because a good part of the methods are more based
  on interactive tools for humans." and a wish to use the tool elsewhere (7a1532b1 L7, L600). In the split discussion:
  "rewrite is better shaped as one crate with modules rather than one per functionality, because the subcommands it
  provides share most of the design, ideas and have one centralized purpose (rewrite history), and only differ on subject
  and application." (34).
- **In klarch:** "I'd keep it as a subcommand of klarch. However, I'd like for it to allow running in a repository that has
  not adopted klarch. There is little reason to require this for this specific command." (L556). "I already install klarch
  at user scope on my machines, because it is the only way that makes sense to use klarch init to start a new project"
  (L600).

### Create

- The agent called it "the weakest cut by the signals" when proposing it (14). It first claimed three functions of `check`
  would have to become public. The audit found more (split plan, D10). The owner accepted: "D6 to d10 accepted."
- **Experience agrees with "weakest":** 4 of 26 commits alone, 20 with `check`. Since 15 December, 3 of 40.
- I found no problem that the separation solved. The record's "cycle" argument explains why `check` cannot sit in `cli`
  while `create` is separate. It does not explain why `create` is separate.

### Gates

- **Reason, the owner's:** "I'd be inclined to publish the gates task logic as a reusable crate. Right now, thaum and
  knowledge-architect will already be sharing most of that" (v0.1 plan 3.10). Later and stronger: "if tests get all over the
  place, it can become hard for me to fing exactly how to launch all test suites. I've faced that in other projects [...] only
  the agents knew how to launch the test suite with all the correct requirements." (codex L27742). And: "the point of the
  gates library is to unify everything that must block a merge, to end up with as little deviations possible between dev
  environment, CI, and various platforms." (1e82b811 L209).
- **The first premise did not come true.** thaum still runs its own `tools/xtask/src/gates.rs` at `80693b4d`, and its issue
  says the owner deferred the move twice. Two other projects of the owner do use the library.
- **Why a library and not a command:** the first reason was that a list in TOML cannot carry a function that condenses output
  (v0.1 plan 3.10). It fell when those functions became a closed set that a list can name (`55c8dce27`). What remains is that
  a project's choice of gates is Rust code in its own `main` (an agent's argument, c2ce8874 L1028), and
  the owner's yes to keeping it a library with no configuration language (Q573, codex L43741).
- **Its dependency on `git`** came with the clean-tree check. The ground is concrete: Git's environment variables and
  ignore rules would have to be copied. It costs one package.

### Mutate, and what stays outside klarch

- **Independent use, the owner's:** "here we have a really interesting tool that no one else provides afaik, and completely
  standalone." (codex L27742).
- **Why it was outside klarch:** "my main argument for that would be that it makes sense for a project to use any of these two
  tools without using klarch itself. [...] klarch being kept free of calls to build/test commands is more of a
  correctness/reliability choice IMO, because having it build something seems prone to failure to me. Though this may not be
  a very strong argument. gates and mutate have been subject of similar issues too after all." (c2ce8874 L1033).
- **Where the criterion came from.** `12a961a85` (6 November, second hand): the first wording was that a tool stays out if it
  runs the project's build or tests, and "The owner was unsure of the criterion". The later wording, a tool whose result does
  not exist without running them, was the session's default. On 27 November an agent told the owner that the exception "stands
  argued for `gates`, and only weakly for `mutate`" (c2ce8874 L1028).
- **Reversed for mutate on 19 December.** Q572: "Would you expose mutation testing through the standard `klarch` binary
  without requiring a documentation project, while retaining its independent Rust library and existing embedding option?" The
  owner: "yes" (codex L43741). The agent's reason was that a mutation takes all its arguments from the caller, while gates
  need project configuration. Built in `83cb6a8e9`.
- So the wording "a tool whose result does not exist without running the build or its tests is no command of `klarch`" is an
  agent's criterion that the owner doubted and that the code no longer follows. What survives is gates' need for a
  project's own list.

### Testing

- **Reason, the owner's:** "our mocking tools need to be published, because we support writing extensions [...] Also,
  centralizing mock testing in one crate here might be meaningfull, to avoid duplication of mock projects in multiple crates
  that need them, or crates reaching into mock projects of others." (split plan, `testing-crate`).
- **Why its own dependency line:** "consumers should pull testing separately, I believe. It seems more natural to me." (D2).
  The agent had recommended the other shape. The review had found that the first agreed shape made a dependency cycle.
- **Why the binary's tests are there:** the owner's question led to measuring that a test can build the binary itself. The
  plan had listed the opposite as a constraint, unmeasured (retrospective 2026-11-07, P2).
- **What goes there:** the owner drew the line at what a test drives and the shared means it needs, not at where its
  project is stored (`510bdb3ab`, `e6aa587b7`, at second hand).
- **Use:** one extension, thaum's.

### Xtask

- Exists since the extraction. The owner: "My usual practice is to put in crates/ only the published crates of the
  proejct" (d7a1575b L843, said in another project). No other reason found, and none needed.
- Including the transcript reader's files with `#[path]`: when consumer interface was settled, the main ground (an export
  costs an entry and a bump) fell. The owner agreed "on rearguing them" (b6878ddf L602). The present text is that
  second argument by an agent.

### Extensions

- **Problem:** quotations of a game's rules had to be checked against a pinned text, and that code was mixed into a
  general checker. A separate tool would have repeated about 2,550 lines of reading and could have walked other files
  (`96879a80c`).
- **The refusal of a missing claimed table was not discussed**, as that commit says.
- **Cost on the consumer:** adding two inputs broke five literals in thaum before 0.1 (v0.1 plan 4.4.1). At the move to
  0.6.0, thaum's extension judged the working tree with the staged manifest's table, so `check --fix` passed a tree that
  `check` fails (thaum `76d9f0b0`).
- **The owner would rather remove them:** "TBH in the long term I'd actually prefer getting rid of the Rust extension
  capability. [...] Right now extensions only exists to accomodate thaum's enforced verbatim citations, and I can imagine
  several shapes through which we could provide such a feature." (codex L43741). Held by
  `issue@knowledge-architect@distribution-without-rust-extensions`, not by the two subjects.

### Parents without code

- `knowledge`: the owner's words above (codex L68653, L69279). `version-control`: the owner's proposal (c751a0e2 L5751).
- `harnesses`: kept after its crates went. The owner: "Get the deletions properly reviewed for any knowledge that would be
  likely to be useful on the future, notably about harness behaviours, our last deletion of crates during refactors lost a
  great deal of knowledge in the process" (L2970), then "Yes it could make sense to keep that component just to store such
  knowledge, tell me if you conclude this is worth it." (L3205).

## 5. How to decide on a new crate, in the owner's words

- **Overkill.** An agent proposed a crate around `tempfile`. "The crate has to actually factorize something meaningful and
  reusable to be justified IMO." and "a crate, which would probably come as a "component" with all its docs and all, would be
  far overkill." (f12cd479 L771; the second sentence opens "A a crate"). The owner added that the decision could be reversed
  "if you sow me there was actually something worth factorizing".
- **Second reason to change.** "Read too widely, everything is a second reason to change. For instance, a new dependency
  nearly always can be considred as such [...] The idea that a second reason to change is ground for splitting is not wrong
  though. Instead, I think what should be weighed is whether to split in modules inside the same crate, or split in a new
  component/crate. I think what should push toward the second case is that multiple components of the project make use of the
  code, and that the components making use of this have no need for the other part of the crate holding this code." (a47600b3
  L15). The outcome was three grounds, any one enough: own domain, reuse, or a dependency that must be impossible.
- **Usable alone is a minor weight, one way only:** "It can push in the direction of splitting if the crate would be
  useable alone. It should not push in the other direction if the crate would not be." (quoted in the former
  `specs/component-rules-revision.md`).
- **What a crate is for here:** "The point of splitting in crates (that I call component here when they carry the
  knowledge-architect documents) is mostly to group common knowledge record on a domain, more than about implementation
  itself." (codex L3675).
- **Too fine:** "it might be a larger weakness due to advocating for splitting a project into crates on a too fine grained
  way. It could be argued that our project could use a single crate for klarch binary with many multi layer modules, and
  crates for mutate and gates, and it would be easier to manage. The design would be more concentrated in a single component
  though, but I think with the recently narrowed design search procedures and other part of the workflow, this might no longer
  matter much" (b6878ddf L8011). The agent counted 14 crates and called whether each meets a ground "a fair question". Nobody
  answered it.
- **Splits happen only when planned.** "when you are only ever asked to "consider splitting", no one ever does the split."
  (codex L42615, "less certain").

## 6. What users may rely on

### The problem

"The problem in general is that agents tend to have a hard time judging what is public API which our consumers do use and
rely on, vs what is not. [...] Agents tend to build too much retrocompat, or decide against making changes to anything,
sometimes adding functions with close to duplicated behavior and implementation instead. [...] Here changelogs also tend to
get polluted by changes that no consumer should be affected by. And I think various "interfaces" are gaining design heads
that might not be warranted. Under klarch, because of the nudge to split into multiple crates, a lot of items tend to become
public API in the rust sense of the term. However, not all of this "public" api is actually intended at real external
consumers." (b6878ddf L13). Asked whether this was seen in real work here: "yes, I regularly had to prevent agents from
building shims and retrocompat for internal only interfaces." (L2342)

### The rule

- **First statement, 27 November,** in answer to a question about one function: "only klarch, gates and mutate, as well as the
  documented extension framework, are explicitly part of what we expose as public API a consumer may rely on (I might have
  forgotten some here so verify)." (c2ce8874 L2649). It said items opt in "explicitely item by item". **The owner replaced
  that part:** "indeed my newer words replace those of that time." (b6878ddf L602).
- **Settled form:** "External API by default is only what needs to be external for our goals to be covered." and "It is
  possible to rule by scope, such as "everything of this module is public api"." Goals never list the items: "1. goals must
  stand with a skeleton project and 2. goals must not need to change when such items are added or changed for various
  reasons." (L252).
- **The counter-example:** "a target consumer of our project would never be using the knowledge-architect-git crate directly.
  It exists only to fulfill the internal needs of the project [...] and it is published as a crate only as part of the "modular
  layout" of the project that our own workflow encourages."
- **`testing` was the agent's addition**, on measuring what thaum depends on, and approved with the table.
- **Independent use without the checker:** gates and mutate, "yes. TBH, this costs very little, in practice they are not tied
  to the checker." (codex L28608).

### Did it work?

Changelog entries per release, counted in each CHANGELOG.md:

| Crate | 0.10 | 0.11 | 0.12 |
| --- | ---: | ---: | ---: |
| check | 26 | 14 | 0 |
| model | 6 | 11 | 0 |
| query, transcript, create, git, cargo-reader together | 5 | 12 | 0 |
| cli | 22 | 17 | 31 |

The rule was applied before 0.12. Internal crates have entries again under "Next release" (model 6, create 3, history 3,
check 3, transcript 2, query 1). Worth a look at the release.

**What it left open:** an editor of `model` cannot see that `Document`, `Finding`, `Manifest` and `Model` reach users through
two re-exports (section 3). Q469 later replaced the ban on internal compatibility layers with a preference for coordinated
changes, allowing temporary ones (owner "yes", codex L42786).

### The facade and its modules by use

- **Problem:** at 0.1, 155 public items, of which the one extension used 61 across 13 of 16 modules and nobody used 87
  (v0.1 plan 4.4.1, with the command). Splitting by consumer role was the agent's shape, approved.
- The owner's only reason on record there is about tests: "Publishing at least basic testing utilities is indeed important,
  for a tool that ships like an extensible framework."
- **Useful result:** `unreachable_pub` with warnings denied refuses a stray `pub`, and `tests/public_paths.rs` fails to build
  when a path leaves. A review of the Model crate found nine published items nobody called (`1c0bd0b49`).
- "Role modules over a flat facade" is described as a ranking by "the session". The owner never weighed it.

### Non-exhaustive types

- An agent's argument, approved in the v0.1 table. It rests on compiled examples and one good case: a third kind of tree must
  make every extension say how it reads it, or the run gives a wrong pass.
- **The case has not occurred.** The tree type did change, by renaming a variant (`crates/cli/CHANGELOG.md`, "Migration,
  major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`").
- It is to be looked at again before 1.0. One consumer today.

### Findings as an enum

- **The owner's design, both turns.** First: "findings are emitted by filling a vector of `Finding` objects across the checker.
  [...] The goal is to make the check pass a "pure" function with no side effects." (a3408280 L5). Then: "maybe Finding should
  be an enum, and one of its shape `Custom` that would be used for extension. Instead of the kind as a string." (L213), and "I
  can't affirm it with certainty, but I still think shape C here still wins over shape B for long term correctness, due to the
  fact that the checker only fills bricks of the Findings that the renderer can assemble per kind of Finding. This is less
  duplicated and decentralized code overall IMO, at the cost of a bit of flexibility on messages, probably." (L266).
- The enum reversed a point of the first message, that a finding carries its repair text. The agent said so (L282) and the
  owner agreed.
- **A real failure behind it:** code recognised a finding by its message text (`is_generated_finding`), and a finding that
  spans lines could not be placed.
- **Extensions build `Custom` alone:** "is the Finding enum one that extensions are expected to match on ? I see little reason
  for that right now." (L2682), "Q1 no, custom only." (L2710). The subject calls this a ranking by "the session". It
  was the owner's answer. The dedicated repairs the owner had in mind for later were not built.

### Printed output

- "TBH I think it is better to define our printed texts as being outside consumer interface, and build nothing for someone
  relying on it." and on JSON, "TBH I now think it serves little to no purpose. [...] I see little reason to ship a way to
  mechanically interface with other programming languages (this is the only purpose it would serve imo) since all of that is
  already in our public Rust interface." (a3408280 L213). The owner had raised JSON "in order to reduce the strain of our
  printed repair texts being public interface".
- Keeping the exit codes and the verdict line was the agent's default, not contested. The forms of gates and mutate too.
- **No machine-readable form "of the checker's output" is all that was settled.** The pool has `--json`.

### What a package ships, and its page

- **Include list:** approved in the v0.1 table: users get "nothing of this repository's internals". The "crates.io size limit"
  in `package-include-whitelist` has no support that I found. Nobody measured a package near it.
- **A separate page for crates.io:** the README held 33 references that show as dead code there. The owner named the lack and
  chose a separate file over rewriting the README (`specs/pre-release-fixes.md`, now deleted, thread
  `crates-io-page-file`; commits `a99b0cd15`, `2f4ca818b`). An agent proposed leaving gates out; the owner included it.
- **One changelog per crate:** the owner's, first for size ("ever growing and creates quite a few useless large files. It also
  pollutes changelogs of our lower level crates.", 00eafce0 L4), then: "a separate changelog per published crate is the only
  shape that makes sense ultimately. This is not just a size problem." (L75).

### Names

- `knowledge-architect` stays on the top crate so that no project edits its dependency or imports. An agent's reason, sound and
  cheap. `klarch` is the owner's, for typing.
- No directory named after the project: found by a run. The check stopped because the name meant two things (v0.1 plan 4.1).
- `check`: "agreed to rename, core would become misleading".

## 7. One program

- **Origin, at second hand.** On 6 November the owner said the main goal of `cli` is bundling the project's crates into the
  binary, its maintenance tooling apart, and concentrating its parsing (`12a961a85`).
- **The owner's own arguments, 27 November:** "The point here is that all subcommands of klarch are meant to be used in a
  consumer project, and having a single entry point is much more convenient to find it again, in particular since a single
  command's --help option will list everything available. / A binary per tool puts more executables on PATH, requires
  remenbering them, and increase risk of collision. prefixed binaries kinda solve that last one, but it is then pretty much the
  same as one binary with subcommands, and loses on --help IMO." (c2ce8874 L859). The owner then asked for other arguments
  either way.
- **What the agent added** (L1028): a new command reaches every project by the pin move alone, and the refusals of a wrong
  version or checkout run in one place. It also limited the owner's arguments: a Rust project already has one entry point,
  `cargo x --help`, so they "hold fully only for a project with no Rust". The owner answered "For Q3 nothing to contest."
  (L1033).
- **Reopened and closed on one evening:** "Notably I'd like to consder a shape of publishing multiple binaries rather than a
  single one." (codex L3641), then "For cli tbh I think keeping a single exec with klarch mcp is probably easier. I see little
  reason to change that now that I think more about it. / The questions on how to pin and install the executable for a project is
  harder." (L3675).
- **Supported:** the owner's four arguments, with that limit, and the pin move. The present subject carries all
  of it, the limit included. It does not say which arguments are the owner's. **Not seen in practice:** a separate binary that
  keeps answering from another version. An earlier agent's argument, that a second program needs a second pin, was withdrawn as
  "not arguable yet" (`7f18f842`, as reported at c2ce8874 L1028).

## 8. Commands, output and exit codes

- **Exit codes 0, 1, 2** (`54646a9fa`, 31 August, in the game project). The incident is recorded: hand-written parsers accepted
  invalid combinations and reported success, and a mutation tool used its one meaningful code for usage errors as well. Later
  the same defect was found and fixed in gates (`374ca6ae8`). I found no owner words.
- **A reader that closes early:** `show | head` panicked with a backtrace. Fixed in `989352f26`, which also says why the
  signal's default was not restored: it would kill the process on a write to a Git child. The present subjects keep this.
- **Parsing in the top crate:** the owner's: "grouping the parsing logic, and any meaningfull verification that can be applied at
  parsing, is more convenient, while the application logic should be mostly pulled from other crates" (35). The owner then asked
  for the counter-argument and called the opposite shape "quite a good shape too" (61). Agreed to the agent's synthesis:
  "command-parsing-home I think your synthesis is right."
- **Commands that return a value:** the owner's request (D5, above; L5 of a3408280; and the Model, Logic, Input, Render account at
  codex L3641 and L3675). Done for the checker. `query`, `transcript`, `worktree-pool`, `create` and `history` still print as they
  work.
- **Copies of the stdout writer:** an agent ranked a copy per crate over a shared crate. The owner accepted it in a batch (D9)
  and at the fourth copy. There are five now, 33 to 50 lines each. By the owner's own reuse test (section 5) it could be a crate;
  by "overkill" it should not. Returning values would remove the question.
- `a-value-alone-is-checked-while-parsing` rests on the owner's split of 6 November: an invalid invocation is the parser's and an
  invalid request the tool's (`12a961a85`, second hand). Sending dates, regexes and `init --name`'s prefix to parsing was the
  session's default, which the owner agreed to.
- `a-refused-argument-combination-is-a-domain-type`: an agent's refinement. I found neither an incident nor owner words.

## 9. Each consequential argument in the two current documents

| Subject | Argument | Support |
| --- | --- | --- |
| `checker-asks-git-through-the-crate`, `git-crate` | One place sets Git's environment | Yes. Owner's principle, several users |
| `git-crate` | Rival brings the checker's dependencies along | Yes, measured: 1 package against 37 |
| all crate subjects | "Against the default Component criteria" paragraphs | None. Written to fit a skill. An open issue already questions eight of them |
| `model-crate` | "a smaller dependency for readers" | Weak. 38 against 39 packages. Owner's reason was tools that need no check |
| `model-crate` | "Reconsider the boundary if..." | Owner's own doubt is missing |
| `check-crate` | Cycle with `create` and `cli` | True, given `create` is separate |
| `cargo-reader-crate` | Own domain | Agent's, then owner's explicit approval |
| `tools-read-cargo-through-the-crate` | Two readers would differ | Not observed |
| `query-crate` | Reads without checks | Yes, owner's |
| `transcript-crate` | Follows the harness's format | Yes, in use |
| `transcript-crate` | Redaction as a crate loses | No sign anyone proposed it |
| `pool-component`, `history-crate` | Pool and history in one component "groups a list of tasks" | Agent's. Partly overtaken by the shared parent |
| `worktree-pool-and-klarch-worktree-names` | Owner's ranking and its reason | Choice real, reason invented |
| `create-crate` | A domain check does not cover | Agent's, called weakest by its author, changes with `check` |
| `cli-crate` | Cycle | Yes |
| `one-program-for-the-tools` | One pin, one help | Yes. Owner's own arguments (c2ce8874 L859). The subject carries them and their limit, without crediting the owner |
| `build-or-test-tools-outside-klarch`, `mutation-command-host` | `klarch` hosts no such tool | Contradicted by the code and by Q572 |
| `gates-crate` | "refined across two projects" | False for thaum, which never adopted it. Two others use it |
| `gates-crate` | Owner's reasons: find how to run the tests, same checks everywhere | Missing |
| `testing-crate`, `mock-projects-in-one-crate`, `no-crate-depends-on-testing` | Separate crate, no cycle | Yes |
| `a-copy-of-the-writer-per-crate` | Cost of a crate | Batch approval |
| `internals-included-not-exported` | Outside the library's purpose | Second argument, after the first fell |
| `this-repository-s-consumer-interface` | Goals decide, others internal | Yes, owner's. Loses the problem and the semver comparison |
| `printed-output-internal-unless-named` | Text internal | Yes, owner's. The exceptions are the agent's |
| `an-extension-builds-only-custom` | "the session ranked" | Owner ruled it |
| `a-finding-is-an-enum-of-kinds` | Kind cannot disagree with text | Yes. Credit to the owner missing |
| `facade-role-modules-per-kind-of-use` | Over a flat facade | Nobody but an agent |
| `ne-minimal` | Compile error wanted | Good reasoning, never needed yet |
| `package-include-whitelist` | Size limit | None found |
| `changelog-per-published-crate` | A reader by hand | Constructed. Owner's reasons are size, pollution, adopters' own needs |
| `crates-io-page-file` | Dead references | Yes, counted |
| `binary-bundles-workflow` | Plugin rival | A real design, in the v0.1 plan. Now history |

## 10. What nobody weighed

- Whether each of today's crates earns its place. Asked on 6 December, never answered.
- Whether Model and Check should be one crate. Left open on 20 December.
- Whether `create` should be a crate, beyond "accepted".
- What fourteen published packages cost at each release. The owner accepted "the costs" of the crates once (D1). The owner's own
  concern later was courtesy: "my worry tbh was about flooding crates.io." (03354013 L176).
- What an extension author, as opposed to thaum, would need.
- Whether the harness, the five writers and `cargo-reader`'s exclusivity rule are worth keeping if extensions go.

## 11. Costs seen since

- **Lists of crates kept by hand.** Four sessions met a list that missed a new crate
  (`issue@knowledge-architect@the-publish-order-is-spelled-by-hand`; retrospectives of 2026-11-01, 11-02, 11-06, 11-07).
- **A placeholder published by hand for each new crate.** The owner keeps a directory and a script for them. It still holds eight for
  crates that no longer exist (agents, claude, codex, execution, journal, local-state, orchestration, work). Which of those
  were published I did not check.
- **Seven crates built and removed within a week.** The owner's verdict: "the orchestration goal was an excessive commitment
  compared to the means I have to maintain this project" and "Even the journal crate is kind of overengineering I believe."
  (c751a0e2 L270). Four days earlier the owner had agreed to the proposed boundaries, `local-state` included (Q598, codex
  L44340: "q598 yes"). Agreement to a boundary did not show that the thing was needed.

## 12. What was learned about Rust, Cargo and crates.io

| Finding | How we know |
| --- | --- |
| A test in another package has no `CARGO_BIN_EXE_<name>`, and a dev-dependency does not build the binary. Run the `cargo` in `CARGO` and read the path from its JSON output. A path worked out by hand ran a stale binary | integrated-tests spec, arguments 119 and 120; retrospective 2026-11-07 (workflow) |
| A dev-dependency by path alone is dropped at publish, so tests may depend upwards. A cycle through one links two copies of the library, and their types do not match | methodology grounding, `crate-boundaries.md`, measured with cargo 1.99.1 |
| A package cannot include a file above its directory. Licences must be copied | v0.1 plan 3.2 and 4.1 |
| An inherited `readme` or `license-file` is read from the workspace root, and can ship the wrong changelog | model grounding, `cargo-packages.md` |
| crates.io shows no link for a backticked reference. `readme` in Cargo.toml can name another file | `2f4ca818b` |
| Trusted publishing cannot make a crate's first version. New crates: 5 at once, then one every 10 minutes, per account. Publishes through trusted publishing count for no account | `docs/grounding/crates-io-publishing.md`, read in crates.io's source on 12 November |
| The address of a version answers 404 for any missing version, also of a known crate. Ask for the crate itself | retrospective 2026-11-12, new-crate-placeholder, P1 |
| `cargo publish --dry-run` fails when a crate pins a sibling's version that is not published yet | `858e45fa4` |
| Documentation lints fire where an item is defined, never where it is re-exported | `f6f8c8b34`, tried with cargo 1.99.1 |
| `#[non_exhaustive]` makes the user write a wildcard. The lint that would reveal a new variant behind it is unstable | v0.1 plan 4.4.1, Rust 1.98 |
| `unreachable_pub` with warnings denied keeps a facade honest. A public method on a re-exported type is reachable too | `1c0bd0b49`; split plan, D4 |
| Rust ignores SIGPIPE, so `print!` panics on a closed pipe and exits 101 | `989352f26` |
| After a rebuild, `current_exe()` names a deleted file. `/proc/self/exe` still starts the old program | codex L43783, Linux, Rust 1.98 |
| A package created in scratch under the repository is taken by the root workspace | 137579f3 L2053 |

## 13. What I examined, and gaps

- Every owner message on crates, interfaces, publishing, output and extensions, by search over 127 sessions rendered in full.
  I did not read all sessions end to end. My rendering cut owner messages at about 2,000 characters. I reread whole the
  long ones I rely on most, and one of those rereadings changed section 7. Others may hold more.
- The deleted plans in full where quoted: the split plan, the v0.1 plan's decision tables and API section. Others by search:
  changelogs, slots, history, consumer interface, gates merge mode, pre-release fixes.
- Retrospectives about the split, releases and new crates. Of the old review reports I only searched for words on crate
  boundaries and used none as evidence.
- The two current documents, after everything else.
- thaum at `80693b4d` and two more projects of the owner, for which packages they depend on.
- **Not established:** the owner's exact words before late November; which placeholders are on crates.io; whether any stranger uses
  these crates; compile times with and without the split.
- `naming-and-packaging.md` and `components.md` cite reasons in other files, `versions-and-releases.md` above all. I did not
  trace those.
