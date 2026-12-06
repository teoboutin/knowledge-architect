# Slice 2: this repository's conformance

The spec of the second slice of `milestone@plans@consumer-interface`. Read the milestone's
`README.md` first: its names, its additions to "How the work is done" and its decided design bind
this slice. The threads and their arguments are in the milestone's `deliberation.md`, since the
milestone document cites each of them, per `skill@knowledge-architect-planning@spec-contents`.

This slice writes this repository's record, its crate-level docs and its crates.io pages; it adds
no logic. Each head it writes or rewrites is written under
`skill@knowledge-architect-decision-recording` read whole, a reversal under its reversal check.
Where a re-argument must write what a head's argument does not hold, a missing argument or a
member its argument does not cover, it goes to `skill@knowledge-architect-design` before its text
is written, and the step waits for it, per `skill@knowledge-architect-planning@cutting-steps-and-slices`.
The defaults D3 to D7 of the milestone's "Defaults awaiting the owner" are ruled: D3, D4 and D5
take their defaults, and for D6 and D7 the owner took the tasks in; each is built as this spec
writes it.

**Line numbers.** A list of citing sites below names files, not lines: each list is taken again at
its step with `cargo klarch show <entry>` on the entry it cites, and with the grep the step names,
since line numbers drift with every commit to main.

## Builds

In this order, each step a commit or more of its own:

1. **The conforming steps**, per "The conforming step" of
   `skill@knowledge-architect-planning@cutting-steps-and-slices`, read whole, before the step that
   writes into each head. The design-record auditor's drafts, verified against each head's text at
   this slice's design audit, found these non-conformant; each edit below writes no new argument and
   changes no word of the owner, so it is the step's work, or carries a ruling of the owner the
   milestone lists as D3 to D7:
   - `design@check@the-facade-publishes-what-a-consumer-needs`: its premise "a frontend that is no
     command line" attributed as the session's assumption, where it first came from, keeping the
     hedge of "may be written"; and its choice of `staged_changes_stop_the_fix` over the staged list
     stated with the fact that defeats the rival, that `create` needs only whether the fix stops;
     step 4 then removes the frontend from the head;
   - `design@model@model-facade`: "which the owner approved" removed, and the head split in three:
     `design@model@model-facade` keeps where the public API is read, the one file of role modules,
     its delivery and its parameter; a new head, `design@model@public-for-a-dependent-across-a-crate-boundary`,
     takes which items are public, "nothing is public for this crate's own tests" with
     `principle@integrated-test-through-public-api`, its title saying "dependent", as step 4
     rewords; and a new head, `design@model@model-publishes-its-entity-table-as-is`, takes the entity table and
     the anchors public as they are over a second set of types no less nameable, "which no goal
     ranks: the session's ranking", with the pointer to
     `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`. The sites that
     cite `design@model@model-facade` for which items are public move to the second head:
     `path@model@src/tree.rs`, the two sites in components.md inside
     `design@knowledge-architect@shipped-set-tests-in-the-model`, and
     `rejected@knowledge-architect@narrowing-instead-of-documenting`; the sites that cite the
     facade's shape keep `design@model@model-facade`: the model `CLAUDE.md`, the site of components.md
     outside that head, naming-and-packaging.md and the check design subdocument
     extensions-and-api.md;
   - `design@knowledge-architect@versioning-policy`: the bullet "A patch can bring a finding", a
     skill change as a patch over a minor, "which no goal ranks: the owner's ranking", split out as
     a head of its own, `design@knowledge-architect@skill-change-is-a-patch`, its sentences moved unchanged, the bullet left as
     a pointer to it; the table's patch row keeps "skill changes";
   - `design@knowledge-architect@changelog-entries`: its sentence on which crate a Workflow entry
     goes to, "The installed skills are the text the crate agent-skills ships, so
     `[changelog.category-components]` … admits this category in that crate's changelog alone",
     moved as a member of `design@knowledge-architect@entry-owning-component`, "this category"
     becoming "the Workflow category", and that head pointing to it; the comment above
     `[changelog]` in `path@knowledge-architect@knowledge-architect.toml` gains the reference to
     `design@knowledge-architect@entry-owning-component` beside its clause on the crate;
   - `design@knowledge-architect@doc-lints-table`: its paragraph on which crates warn, this
     repository putting the lints on every crate against the lints on the crates the setup's ask
     covers alone, split out as a head of its own, `design@knowledge-architect@documentation-lints-on-every-crate`, which step
     2 argues again; and "that is the cost accepted" converted to "the session ranked documenting
     `xtask`'s public items below a second copy of every other lint of the table, which no goal
     ranks", per the deleted spec doc-gate-and-lints, whose thread on the table was argued by the
     session;
   - `design@knowledge-architect@facade-role-modules-per-kind-of-use`: "no extension is written
     against these six", over a list of seven since `history` joined it, reworded to "against any of
     them";
   - `design@agent-skills@top-level-binary-crate`: "The owner argued that grouping the parsing … is
     more convenient" kept on its merits, as the consequence the head already states, that the
     interface's decisions have one home, with no attribution. Whether it earns its head by entry
     test 2 is moot: it stands on entry test 1, since the installed text is consumer interface;
   - `design@cli@command-parsing-home`: split in three, its text moved unchanged: the head keeps
     where a command is parsed, its logic taking a domain's types with no clap type (A); a new head,
     `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`, takes the combination of arguments the
     domain refuses, a type of the domain refused while parsing and again by `cli::run` (B); a new
     head, `design@knowledge-architect@a-value-alone-is-checked-while-parsing`, takes a check that needs the value alone, made
     by the declaration, against a check that needs the project, the tool's (C). B's sentence naming
     its rival, a domain function that refuses the combination when it runs, appears in no text of
     the head today: the auditor briefed to check judges whether it is a new argument, and where it
     is, B is written without it and its rival goes in the commit message's line for B. B and C move
     to the root design subdocument components.md, beside
     `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`, as decisions shaping
     how several Components' code is written, by point 3 of
     `skill@knowledge-architect-decision-recording@owning-component`: D3, ruled to its default. Each citing
     site that `cargo klarch show design@cli@command-parsing-home` lists, the cli `CLAUDE.md` among
     them, is re-pointed to the head whose statement it cites;
   - `design@query@anchors-listing-command`: "It answers a question no other command answers" gains
     ", per `principle@one-question-one-command`", the principle it argues from;
   - `design@query@query-depends-on-no-check`: "So a program that consults a record pays for none of
     the checks, and each of them can change with no change here" becomes "So each of the checks can
     change with no change here": no program in the workspace links `query` without `check`, so the
     removed premise stood for a program outside the workspace, and the decision stands on its first
     sentence and on the clause kept;
   - `design@transcript@transcript-query-verbs`: the bounds of `show`, `--from-line`, `--to` and
     `--to-line`, split out as a head of its own, `design@transcript@show-bounds-by-the-owner-s-typed-text`, its text
     moved, "that work" becoming "a piece of work"; the head names
     `goal@tasks-a-tool-does-better-are-the-tool-s`, which its argument's "a script each session
     writes again" applies, with the take-in recorded "on the owner's word", since the owner took
     the transcript commands' tasks in, D7, ruled. The
     sites that cite `--to` or `--from-line`, among them the planning skill's source and the
     agent-skills design subdocument plan-documents.md, are re-pointed to the new head;
   - `design@query@worklist-writes-and-verifies-the-reports`: its citation of
     `goal@tasks-a-tool-does-better-are-the-tool-s` gains the take-in, "on the owner's word", since
     the owner took the record search's tasks in, D6, ruled. The issue's reading that its title joins two decisions does not hold, since the
     writer and the judge answer one question and lose to one rival;
   - `design@query@occasion-shaped-output`: its paragraph on removing the previous run's files and
     writing all-or-nothing removed, since it answers another question and passes no entry test, its
     doc comments in the query crate's src/worklist/judge.rs staying its home: D5, ruled to its
     default;
     `two-query-heads-may-each-bundle-a-second-decision` closes in the same commit, its
     first reading answered by the removal and its second judged not to hold, as the bullet above
     says;
   - `design@history@history-output-shape`: split in two, its text moved unchanged: the head keeps
     concise plain lines with no colour, its rival, "the triocfd tool's coloured, longer report,
     served a human reader", attributed "as the owner reported"; a new head,
     `design@history@history-prints-text-alone`, takes text alone with no JSON form against a JSON output,
     `rejected@history@json-output`, which step 8 then rewrites;
   - `design@knowledge-architect@cause-text-by-fragment-unless-absence`: "the owner approved it" removed and its
     ground written in the weak form with the costs the head already names, "the session ranked a
     test edit at every rewording of any of the causes above a rewording that drops a repair's
     meaning while keeping the fragment, which only the golden test fails on, which no goal ranks";
     the head moves, with its slug, to the root design subdocument build-and-tests.md, since it binds
     tests in `check`, `query` and `testing`, by point 3 of
     `skill@knowledge-architect-decision-recording@owning-component`: D4, ruled to its default. Its citing
     sites, in `path@check@src/check/references.rs` and `path@model@src/resolver.rs`, are re-pointed
     to the root's slug.
   - `design@transcript@transcript-command-reads-any-project`: its ground for providing the tool,
     "The task it takes from sessions is one the installed text asks of every project", which
     `goal@tasks-a-tool-does-better-are-the-tool-s` excludes, rewritten on the owner's take-in of the
     transcript commands' tasks, recorded "on the owner's word", D7; the workflow's ask kept only as
     the ground for placing the tool in a published crate rather than the maintenance tool, per
     `design@xtask@a-local-task-is-the-maintenance-tool-s`. The edit closes
     `the-transcript-head-grounds-the-tool-on-the-workflow-s-ask` in the same commit,
     as its closing condition says.
   - `design@query@a-function-takes-a-configured-manifest` fails on its undrafted intent, and needs
     no conforming step: step 4 argues its ground again.

   Each new head, and each head a split or a move leaves, is judged alone by the design-record
   auditor briefed to check, before the step's commit, its brief naming the text of each as the step
   writes it. Each slug above was free by `cargo klarch id` at this slice's design audit; the step
   checks it again. The commit message gives each decision a split separates its line: its
   statements, its nearest rival and the fact that defeated it. The re-entry point of
   `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, the
   next planned work whose touched head owes the split of a decision older than the branch, is met
   by this step, the third time; its shape 1 stands, as at the two earlier audits the issue records,
   since a head stands until a discussion reverses it, and the harvest adds this slice to the
   issue's instances.
2. **The root head of the consumer interface**, in the root design subdocument
   naming-and-packaging.md, `thread@consumer-interface@consumer-interface-record` and
   `thread@consumer-interface@command-output-scope`, citing the agent-skills head slice 1's harvest
   wrote, `design@agent-skills@consumer-interface-recorded-in-heads`. It lists the consumer
   interface crates and the rest of the interface as the first mapping table below gives them, each
   argued from a goal: `goal@projects-add-their-own-checks` for what an extension and its tests are
   written against, `knowledge_architect::…` and `knowledge-architect-testing`;
   `goal@generic-tools-and-procedures-are-shipped` for `knowledge-architect-gates` and
   `knowledge-architect-mutate`; for every command, option and manifest key,
   `goal@agents-get-a-complete-workflow`, whose workflow the commands carry out,
   `goal@documentation-stays-consistent`, whose conformance is established by running the checker,
   `goal@documentation-has-a-structure-and-a-model`, under which a project declares its manifest,
   and `goal@tasks-a-tool-does-better-are-the-tool-s`, for the commands that do a recurring task; and
   `goal@agents-get-a-complete-workflow` for the installed text's skill names, agent names and
   section slugs, which a project's own text cites. The library at `knowledge_architect::…` is the
   list `path@cli@tests/public_paths.rs` holds, "Every public path of the library a consumer names",
   whose build fails when a path leaves the facade: the root head and `cli`'s status line cite that
   list rather than copy it, and step 9 rewords its "consumer" where it needs the coined sense. It
   states that a re-exported item is interface at the path the consumer uses, with every method a
   consumer can call on it there, as
   `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path` says, the items that
   list holds being the case, `argument@consumer-interface@arg-50`: among them `Model`, `Manifest`,
   `Finding`, `Document` and `FindError`, defined in `model` or `check`, and `Entry` and `EntryKind`,
   which `check`'s module `extension` re-exports from `git`; and that each other crate is internal,
   argued from the goals, no goal naming an intended consumer of it, and for `check`, `model` and
   `git`, whose items `cli` and `testing` re-export, also from
   `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, a project's build naming no
   crate of the checks; what the adopting projects depend on, `argument@consumer-interface@arg-8`,
   is cited only as an observation that agrees, since `goal@serves-one-kind-of-project` rules out
   narrowing what knowledge-architect covers on what the projects that exist today need.

   **A head in the agent-skills design home says which part of `agent-skills` is in the consumer
   interface**, as `design@agent-skills@consumer-interface-recorded-in-heads` asks of a Component
   only part of which is: the installed text's skill names, agent names and section slugs, and the
   text itself, whose changes the crate's changelog enters, while its library is internal. Its slug,
   `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`, was free by `cargo klarch id` at this
   slice's design audit, and it goes in the subdocument shipped-set.md.

   Beside the root head, a head of its own, since its nearest rival differs, per
   `design@agent-skills@one-decision-per-head`, states that a printed line is internal unless a head
   names it, and names the verdict line, the exit codes, and each printed form the installed text
   instructs an agent to read and act on, argued from `goal@agents-get-a-complete-workflow`: the
   workflow that goal needs complete acts on what the installed text has agents read. The step finds
   those forms by a search of the installed sources under `path@agent-skills@content/`,
   `path@agent-skills@fragments/` and `path@agent-skills@snippets/`, and lists them in the head, each
   with the crate whose interface a consumer meets it through. On the tree of this slice's design
   audit they include:
   - the finding lines, since a finding names its repair, per `primer@checker-model`: the head names
     a finding line's shape, its location, its message and its repair as lines, not a cause's words,
     as the second mapping table words it, so that the choice of
     `design@knowledge-architect@cause-text-by-fragment-unless-absence` stands, a cause's words staying internal;
   - the lines `cargo klarch worklist --out` prints, which the record-search workflow reads, and the
     output of `worklist --check` and `worklist --verify`, which the record searcher and the workflow
     read;
   - the summary lines `checked:`, `registers:` and `references:` that
     `agent@knowledge-architect-routing-reviewer` reports;
   - the JSON `cargo klarch worktree take --json` prints, which the saved workflows of the
     design-record, tripwire and agentic-workflow axes parse;
   - the line numbers `transcript search` prints, and the output of `transcript list` and
     `transcript show`, which the review and planning skills and
     `agent@knowledge-architect-transcript-reviewer` read;
   - the exit code of a project's gates command, which the setup skill reads, a form of `gates`;
   - the exit codes of `cargo x mutate run` and its line "mutation applied to <file>, first changed
     line <n>", which the development skill reads, forms of `mutate`;
   - for the step to judge by the same test: the output of `anchors`, which the primer reads, and the
     plan, the backup ref and the undo line `history reword` prints, which the review skill reads.

   Where a crate the owner wants in has no goal, a goal is drafted under
   `skill@knowledge-architect-goal-setting`, `argument@consumer-interface@arg-31`; none is known.
   The review of this branch is the first that changes the root head, so it reads the head's list
   against `tripwire@agent-skills@consumer-interface-argued-on-thin-goals`, whose horizon this
   merge counts toward.

   Once the root head is written, the step argues the head step 1 split out of
   `design@knowledge-architect@doc-lints-table`, `design@knowledge-architect@documentation-lints-on-every-crate`, again: its
   argument against the documentation lints on the crates the setup's ask covers alone rests on the
   root holding no head that lists them. The set the ask covers is the crates of the consumer
   interface, `cli`, `testing`, `gates` and `mutate`, with each crate that defines an item a crate of
   the consumer interface re-exports, per
   `design@agent-skills@documentation-lints-asked-where-the-review-relies`: `check`, `model` and
   `git`; the uncovered crates are the seven others and `xtask`. `agent-skills` is in the consumer
   interface by its text alone, with no Rust item of it there, so no review relies on its lints, and
   the ask, whose words are "the part relied on is its items of the consumer interface", does not
   cover it. The comment above the lint table of the root `path@knowledge-architect@Cargo.toml`
   cites the head of the warn-and-deny delivery, fixed before this audit's commit, and is read here
   for its citation of `design@knowledge-architect@doc-lints-table`.
3. **The versioning and changelog heads, rewritten to the consumer interface**,
   `thread@consumer-interface@changelog-scope-by-interface`:
   - `design@knowledge-architect@versioning-policy`: the table classes what the consumer interface
     does in a consuming project, the checks, the commands, the manifest, the library API of the
     consumer interface crates and the installed skills; a change to an internal crate's API that no
     consumer meets is outside the table, as a test is; the bullet "The library API is a surface of
     its own" names that library API, the gates', the mutation library's and `testing`'s;
   - `design@knowledge-architect@changelog-entries`: an entry exists only for a change of the
     consumer interface; its rule on a Migration entry that names a section by its title stands;
   - `design@knowledge-architect@entry-owning-component`: its rule kept, an entry goes to the crate
     whose interface the consumer meets the change through, wherever the code lands, and a change of
     the installed text to `agent-skills`, the member step 1 moves into it, though that crate's
     library is internal; its examples follow the second mapping table below;
   - `design@knowledge-architect@changelog-per-published-crate`: argued again, since its reader of
     one crate's package by hand is "a tool of its own, that depends on `git` or on `gates`", and
     `git` is internal while `gates` is not; an internal crate keeps its file, with no section for a version with no
     entry, per `design@model@absent-version-section`.
4. **The facade heads, argued again**, `thread@consumer-interface@consumer-interface-record`:
   `design@knowledge-architect@facade-role-modules-per-kind-of-use`, which leaves `testing` out
   and names `check`'s kinds of consumer; `design@check@the-facade-publishes-what-a-consumer-needs`,
   two of whose five kinds of consumer fall outside the rule: a frontend that is no command line,
   which leaves the head because no goal names one, and `create`, which is internal and leaves the
   head's kinds of intended consumer while staying among what `check` publishes for as a dependent,
   under the reading of `design@knowledge-architect@api-facade` below, so that
   `design@knowledge-architect@create-crate`'s "The cost is what `check` publishes for it" stays
   true; the head of step 1, `design@model@public-for-a-dependent-across-a-crate-boundary`, which holds, after the
   split, "an item becomes public because a consumer needs it", a consumer that names a dependent,
   or an intended consumer through `cli`'s re-export;
   `design@query@a-function-takes-a-configured-manifest`, whose ground cites "an intent of the owner
   not yet drafted as a goal" and a sentence on pending plan work, "is the work of
   `milestone@plans@consumer-interface`, whose second slice argues this ground again", both removed
   and the ground re-pointed to the root head of step 2.
   `design@knowledge-architect@api-facade` is read with them: its "what its consumers meet" holds
   for a dependent and an intended consumer alike under Rust's "public", per
   `thread@consumer-interface@interface-terms`. The same premise, a frontend that is no command
   line, is judged in each head and issue that weighs it, which C1's search for "consumer" does not
   find: `design@knowledge-architect@cli-crate` and
   `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`, in the root design
   subdocument components.md; the frontend sentence of `rejected@cli@each-crate-parses-its-commands`,
   the only part of that entry this step edits, its judgement on the recording tests staying with
   the pass `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis` schedules;
   `design@agent-skills@top-level-binary-crate`; and the "Why it matters" of
   `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`
   and the sentences of
   `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` on such a
   frontend, "A frontend that is no command line can call it" among them. Each keeps the premise where such a
   frontend is a dependent of this project, a reason of layout, and drops it where it stands for an
   intended consumer no goal names. `design@agent-skills@top-level-binary-crate` keeps it: the head
   records a decision of the installed text for every target project, whose goals may name such a
   frontend, argued from the side of a target project as the milestone's addition 1 to "How the
   work is done" asks. Found by
   `grep -rn "frontend" docs/design crates/*/docs/design* crates/*/docs/rejected.md docs/rejected.md docs/open-issues crates/*/docs/open-issues`.
   The head A of step 1's split of `design@cli@command-parsing-home` keeps its clause "so clap's
   major version stays out of those crates' interfaces" as a reason of layout, a domain crate's API
   free of the parser's types, which holds once those crates are internal; its wording is brought to
   that reason where it reads as protecting an intended consumer.
5. **The git principle's clause, the rejected design it cites, and the integrated-test principle's
   wording**: the clause of `principle@an-operation-in-git-s-terms-is-the-library-s`, "So a
   function stays public whether or not a crate of the workspace calls it", loses the ground it
   cites, `rejected@knowledge-architect@narrowing-instead-of-documenting`, as far as that entry's
   outside consumers are concerned: `git` has none as a crate, while consumers reach the items `cli`
   re-exports of it, `Entry` and `EntryKind`, so the premise of `argument@consumer-interface@arg-9`,
   "Under your proposal `git` has none", is false as stated for those items. Whether the clause
   stands on the principle's own rule, what a function says of a repository, or leaves, is argued
   again under `skill@knowledge-architect-design`, per the backstop of `primer@design-heads`, on that
   corrected premise, and the step waits for it: no argument of this plan decides it. That rejected
   design's scope is restated by item, not by crate: an item of the consumer interface stays inside
   it wherever it is defined, as a public field or method of a re-exported type that no crate of the
   workspace uses does, and an internal item falls outside it, in `git`, `check` and `model` alike.
   Once the scope is restated, the entry is cited by the head or the heads whose argument decides
   narrowing against documenting for the items in its scope, or, where none does, it leaves the
   `rejected` home in the same change, per the `rejected` row of `primer@where-knowledge-goes`; a
   lead to check, not a conclusion: the head step 1 splits out of
   `design@knowledge-architect@doc-lints-table`, since the entry's own words are "to answer a
   documentation lint". `principle@integrated-test-through-public-api`'s "uses only what a consumer
   of the project could use", and the title's "as a consumer would", are argued again under
   `skill@knowledge-architect-design`, per the same backstop, since under the one sense "consumer"
   keeps they would bar an integrated test of an internal crate, against the criterion
   `criterion@consumer-interface@public-keeps-rust-meaning`, and against
   `design@agent-skills@consumer-interface-and-internal-terms`, which says an internal crate's
   integrated tests drive it through its public API per that principle; its "benefits its consumers,
   such as those who write extensions" is the intended-consumer sense and stays. The installed copy,
   the passage of `path@agent-skills@fragments/default-code-shape.md` on the integrated test, and the
   component-creation skill's source, "project through its public API as a consumer would", which
   the principle names as defining the integrated test in the same words, change in the same change,
   to the sense the principle keeps, then `cargo klarch install-agent-skills`. That edit of the
   installed text is argued from the side of a target project, per the milestone's addition 1 to
   "How the work is done", and owes an `agent-skills` changelog entry under
   `design@knowledge-architect@changelog-entries`, which step 10 writes. The step waits for that
   discussion.
6. **`thread@consumer-interface@xtask-reaches-internals`**: `design@knowledge-architect@internals-included-not-exported`
   and `rejected@knowledge-architect@helper-exported-from-a-published-library` are argued again. The
   ground "An export joins the library API of a published crate" falls for `agent-skills` and
   `transcript`, both internal, `argument@consumer-interface@arg-45`. Where the remaining ground,
   that nothing becomes public for a dependent outside the facade's purpose, holds, the head is
   rewritten on it, and the rejected entry's reason, which rests on "the library API of a published
   crate", is rewritten or the entry leaves with it; where it does not, the head is reversed under
   the reversal check of `skill@knowledge-architect-decision-recording`, and the code then follows in
   this step, the includes of `path@xtask@src/skill.rs` and `path@xtask@src/main.rs` replaced by the
   exports, with its claims and gates per `skill@knowledge-architect-development`; the design that
   `rejected@knowledge-architect@helper-exported-from-a-published-library` records is then built, so
   that entry leaves the `rejected` home in the same change. A reversal goes to the owner only where
   it is a fork. The texts that change with a reversal include, beside the citing sites "What is
   already decided" lists, the sentences of `design@knowledge-architect@xtask-crate` that say it
   "depends on `cli`, `gates` and `mutate` by path alone" and "includes files of `agent-skills` and
   `transcript` with `#[path]`", and the comment on `regex` and `serde_json` in
   `path@xtask@Cargo.toml`, "What the transcript reader's own files, which `cargo x transcript-kinds`
   includes, depend on". The code-split scout found that a reversal adds a second reference to the
   facades of `agent-skills` and `transcript`: the source view and the bundling passes' file, and the
   reader's and the inventory's items `cargo x transcript-kinds` uses. A reversal exports those items
   alone and splits nothing in this slice: the split of the bundling passes into a utility of their
   own stays with `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`,
   which both the head and the issue expect to move the export again.
7. **The status lines**, `thread@consumer-interface@internal-item-marking`, done under
   `skill@knowledge-architect-development` with `skill@klarch-development`, since the lines are Rust
   source: one line in the crate-level doc of each of the fourteen crates, citing the root head of
   step 2, in the wording the installed rule gives,
   `design@agent-skills@crate-status-line-cites-the-interface-head`, which the milestone document's
   decided design illustrates: the internal wording, its exception for an item a crate in the
   consumer interface re-exports included and naming no item, in `check`, `model`, `git`,
   `cargo-reader`, `query`, `transcript`, `worktree-pool`, `create`, `history` and `agent-skills`, and
   the wording of the consumer interface in `cli`, `testing`, `gates` and `mutate`. That the
   exception names no item, and points to no list, is the owner's ruling: which re-exported items
   are interface rests on the reviews and on the heads listing the consumer interface, and
   `issue@agent-skills@re-exported-interface-items-are-hard-to-see-from-the-defining-crate` stays
   open on it. tools/xtask, never published and with no library target, carries the internal wording
   at the top of each of its two binary crate roots, `path@xtask@src/main.rs` and
   `path@xtask@src/bin/fake_cargo.rs`, its words for a binary with no changelog the step's. The step
   rewords, in the same change, the sentences of four internal crates' crate-level docs that invite
   use outside the project, "A Rust program that … depends on it directly", in
   `path@query@src/lib.rs`, `path@transcript@src/lib.rs`, `path@worktree-pool@src/lib.rs` and
   `path@history@src/lib.rs`, and the sentence of `path@query@src/lib.rs` on "a program that links
   this crate and no check". Each internal crate's crates.io page gains one sentence in words,
   citing nothing, saying what the crate is, a crate of knowledge-architect's own tools, which
   `design@knowledge-architect@crates-io-page-file` admits; that it is not intended for use outside
   those tools, and that its API may change with no changelog entry, stay in the crate-level doc
   alone. `agent-skills`'s line says the library is internal while the text it installs is part of
   the consumer interface, whose changes its own changelog enters.
8. **The four issues, and the texts that cite them**, `thread@consumer-interface@consumer-interface-rule`
   and `thread@consumer-interface@command-output-scope`. Each list of citing texts is taken with
   `cargo klarch show` on the issue:
   - `no-head-states-which-public-items-a-consumer-may-rely-on` was closed in the branch that adds
     the milestone document, by the commit "[knowledge-architect] The issue on which public items a
     consumer may rely on is closed: the milestone of the consumer interface schedules its work",
     its closing condition met by steps 2 and 3, on the owner's R5 point 1; its citing text in the
     tree, in the query design home, now cites the milestone document and is rewritten by step 4;
     its citation in the search file of `milestone@plans@history-commands` is left as it is, since a
     search file is the generated record of its discussion and the checker reads no `.txt`;
   - `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` stays
     open; the branch that adds the milestone document narrowed it, its part on whom the crate serves
     as a consumer pointing to the milestone document; this step finishes the narrowing once the
     root head exists: `git` is internal, what `cli` re-exports of it being interface at `cli`'s path,
     per the root head, and statements 1 and 2 and the workflow part stay its question, or it closes
     where nothing is left; its citing texts are read and kept where narrowing leaves them true,
     among them `design@knowledge-architect@git-crate`'s sentence "Whom the crate serves beyond these
     crates…", whose rewording touches that head;
   - `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed in the branch
     that adds the milestone document, its part on which printed output is stable pointing to the
     milestone document, is narrowed here to which data gains a machine-readable form or a library
     function, once the head of step 2 exists, or closed where nothing is left; a JSON form that
     exists and that the installed text reads, `worktree take --json`, is named by the head of step
     2, not kept by the issue. Its citing texts that say a printed output is no contract, found by
     `cargo klarch show` on the issue and by `grep -rn "no contract" docs crates`, are each
     rewritten to the head's verdict on the form it names, interface where the head names it and
     internal otherwise, never re-pointed alone where the head names the form, since the
     re-pointed sentence would then be false: `design@query@worklist-writes-and-verifies-the-reports`,
     whose `worklist --out` lines the head names; `design@query@occasion-shaped-output`;
     `design@query@anchors-listing-command`; `design@transcript@transcript-query-verbs`, its "The
     output, text and JSON alike, is for a reader and no contract"; the code comments in
     `path@query@src/anchors.rs`, `path@query@src/changelog.rs`, `path@query@src/worklist/format.rs`,
     `path@query@src/worklist.rs` and `path@transcript@src/command.rs`; the sentence of
     `design@knowledge-architect@cause-text-by-fragment-unless-absence` that a ruling that a command's printed
     words are a contract reopens its choice, which then says that a head naming a cause's words
     would reopen it and the root head names a finding line's shape and no cause's words, so the
     choice stands; `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review` and
     `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`. The head
     step 1 splits out of `design@history@history-output-shape`, `design@history@history-prints-text-alone`, whose
     "the text is declared no contract" cites neither the issue nor a head, joins the list: its
     sentence cites the root head, and its title keeps "with no JSON form" and drops "no contract";
     the texts about a JSON form keep the issue;
   - `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` stays open: its
     option of an extension depending on `knowledge-architect-model` is closed, since `model` is
     internal, and its direction, a narrow view, stands, `argument@consumer-interface@arg-32`. The
     step rewrites its three sites of that option: in "What", "`model` publishes them for the tools
     over the record, so an extension that adds that crate to its own dependencies can name them as
     they are"; in "What would close it", the owner's earlier hedged view on "recommending that an
     extension depend on `knowledge-architect-model`", which the owner's R2 ruling on the record
     thread supersedes; and the sentence on "an instance of a consumer outside this workspace needing
     an item that is private behind the facade", which cites the facade head step 4 rewrites.

   With the issues, the step updates two texts the mapping changes:
   - `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`: with `history`
     internal, `rejected@knowledge-architect@history-queries-hosted-in-query` moves from its pending
     hit onto its list, its interface now one between internal crates, and its sentence that the
     crates' statuses are "the milestone of the consumer interface's list, which slice 2 records as
     heads" points at the root head;
   - `rejected@knowledge-architect@pool-shared-with-the-history-tasks`: its clause "the published
     crate a consumer depends on", of `worktree-pool`, now internal, reworded, the entry standing on
     its purpose ground.
9. **This repository's own instructions and its other plan document**: the root `CLAUDE.md`, its
   row on what a consumer must change and its section on the branch's changelog entries;
   `agent@klarch-changelog-reviewer`, whose predicates say "For every change to a published crate"
   and "the crate whose public surface its consumer meets the change through";
   `skill@klarch-release`; the scoped `CLAUDE.md` files that say "consumer" and cite no head, found
   by `grep -n "consumer" crates/*/CLAUDE.md`, among them the check and cli `CLAUDE.md`, beside those
   that cite a head step 4 rewrites; each read under
   `skill@knowledge-architect-agent-configuration` and brought to the rewritten heads where it
   restates them, "consumer" kept where it means an intended consumer and "dependent" written where
   it means a depending crate; a "consumer" that means a check reading another's output, as in the
   check and model `CLAUDE.md`, is neither sense and stays. The passages of
   `milestone@plans@history-commands` that enter its library items in `model` and `check` and its
   `[history] base` key in `model`, in its `README.md`, and the passage of its live slice
   `spec@history-commands@replay-and-gather` that asks which changelog entry, in which crate and
   with which class, the
   change of `run` takes and says that "the new public items of `git`, the new commands and the hook
   of the history crate, `check`'s published function and `cli`'s adapter each owe one", are
   corrected in place where the file is not yet deleted, since under the rewritten heads those
   entries go to `cli`, or to `testing` for `run`, and an internal crate's own items owe none unless
   a consumer meets them. A file under that milestone's `harvested/` is frozen, and is not edited.
10. **The changelog entries.** The entries already in the `Next release` sections of the internal
    crates, counted by
    `for c in check model git query worktree-pool create cargo-reader transcript history; do printf '%s ' $c; awk '/^## /{n=($0 ~ /^## Next release/)} n && /^- /' crates/$c/CHANGELOG.md | wc -l; done`
    at the step, are each judged again under the rewritten heads:
    moved to `cli`, or to the interface crate the second mapping table names, where a consumer meets
    the change, and removed where none does. Among them, the entries of the history milestone on `FindError`
    and on the built-in table `[history]` and its key `base` go to `cli`, and the entry on `CHECKS` of
    the module `run` goes to `testing`. An entry on a type reached through a signature of a
    re-exported type with no re-export of its own, such as `model`'s `declared::Components` through
    `Manifest::components()`, goes to `cli` where a consumer meets the change through that method,
    by the decided clause "An internal change that changes what a consumer meets is entered in the
    interface crate"; whether such a type is itself interface stays with
    `issue@agent-skills@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`, on
    which this step depends and which it does not decide. Then the entries the rewritten
    `design@knowledge-architect@changelog-entries` owes for this slice's changes, the `agent-skills`
    entry of step 5's edit of the installed text among them; then `cargo klarch index`.

## Claims

- **C1. No head of this repository argues from an outside consumer of an internal crate.** Test:
  `cargo klarch show` on each head this spec lists, and a search of the design homes and the
  `rejected` homes of every Component for "consumer", "library API", "depends on `git`", "a program
  that" and "depends on it directly", matching across a line break, each hit read in its sentence
  and judged in the commit. The test of each hit: reword only where the sentence is false when
  "consumer" is read in the coined sense; so "builds into no consumer" in
  `design@model@no-check-below-the-model`, and the wording of
  `design@knowledge-architect@shipped-set-tests-in-the-model`, true in both senses, stay. A hit in a
  `rejected` entry is judged for its wording alone, its recording tests staying with the pass the
  design-record issue schedules. Shown to fail: the search on the tree this spec was written
  against returns `design@check@the-facade-publishes-what-a-consumer-needs`, whose five kinds of
  consumer of the internal `check` include a frontend that is no command line.
- **C2. Every crate carries its status line, in the wording of its status.** Test: a search of the
  `//!` lines of the fourteen crates' src/lib.rs, and of the two crate roots of tools/xtask, for the
  root head's reference, which finds it in all sixteen, with the internal wording in the ten
  internal crates and in xtask's two roots, and the wording of the consumer interface in `cli`,
  `testing`, `gates` and `mutate`, and of the ten internal crates' CRATES-IO.md for the sentence.
  Shown to fail: a crate or a root left out is missing from the search's output.
- **C3. The examples of `design@knowledge-architect@entry-owning-component` agree with the second
  mapping table.** Test: each example read against its row. Shown to fail: an example that names
  `check`, `model` or another internal crate.
- **C4. The record holds no dangling citation and passes.** Test: `cargo klarch check`. Shown to
  fail: a citation left anywhere of an issue step 8 closes, the git issue or the command-output
  issue where nothing of it is left, or of `two-query-heads-may-each-bundle-a-second-decision`
  or `the-transcript-head-grounds-the-tool-on-the-workflow-s-ask`, which step 1
  closes, is a finding.
- **C5. Each status line's citation resolves, and the changed crate-level docs build.** Test:
  `cargo klarch check`, which reads the comments of the Rust source, and the documentation gate of
  `cargo x gates`, with fmt, clippy and the test suite, which a change to Rust source owes per
  `path@knowledge-architect@CLAUDE.md`. Shown to fail: a status line citing the root head by a slug
  no head defines is a finding of `cargo klarch check`.

## Audit subjects

- The heads this spec lists, the root head's subdocument naming-and-packaging.md, and
  versions-and-releases.md.
- `design@check@changelog-bump-check` and `design@model@changelog-crates-are-listed-or-published`,
  which the record search pulled in: what the checker judges of a crate's changelog.
- `path@check@README.md` and `path@cli@README.md`, which state output contracts the command-output
  issue lists: the order of the summary, the findings and the verdict line, and a generated
  file-register index's shape; the root head names what of them is consumer interface.
- `design@agent-skills@top-level-binary-crate`, whose frontend that is no command line is a reason
  of layout, not a consumer.
- The texts that cite each decision this slice rewrites, listed below.
- The status line of a package with no library target, which slice 1's rule, in
  `skill@knowledge-architect-development`, places at the top of each binary's crate root, in the
  milestone's Names row "a crate-level doc": tools/xtask, internal, holds two binary crate roots,
  `path@xtask@src/main.rs` and `path@xtask@src/bin/fake_cargo.rs`, which step 7 and C2 name.
- The crate `history`, package `knowledge-architect-history`, which main gained after the
  milestone was written, mapped internal at this slice's design audit, the same as `query`.
- `design@cli@command-parsing-home`, which the record search of slice 1's design audit graded
  `conflicts`: its premise that clap's major version stays out of the domain crates' interfaces
  stays as a reason of layout, as step 4 says, and step 1 splits it.

## Fails alone on

- A changelog rule or example that still sends an entry to an internal crate for a change of its
  own items no consumer meets.
- A head of this repository still argued from an outside consumer of an internal crate.

## Premises that expire

- The consumer interface crates are the four the goals name an intended consumer for, as the root
  head of step 2 argues: the agent bundler's goal, when the owner drafts it, adds part of the
  bundler, and the root head gains it then, as "Later consequences" of the milestone document
  names.

## What is already decided

**The decisions this slice reverses or rewrites, with every text that cites them**, found by
`cargo klarch show` and a grep of their wording, and what judges or updates each; each list is
taken again at its step, as the opening of this spec says:

- `design@knowledge-architect@versioning-policy`, step 3. Cited at: `agent@klarch-changelog-reviewer`
  and `skill@klarch-release`, step 9; `path@knowledge-architect@CLAUDE.md`, step 9;
  `issue@check@manifest-table-exposes-the-toml-crate`, the case of a type reached through a
  signature that a consumer calls today, and
  `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number`, read at
  step 3; the model design subdocument git-and-the-walk.md, the root design subdocuments
  naming-and-packaging.md and versions-and-releases.md, and `register@knowledge-architect@rejected`,
  read at step 3; the command-output issue, step 8; the live slice
  `spec@history-commands@replay-and-gather`, step 9; the search file of
  `milestone@plans@history-commands`, left as it is, a
  generated record the checker does not read, as are its other lines named below.
- `design@knowledge-architect@changelog-entries`, step 3, and step 1 for its Workflow member. Cited
  at: `agent@klarch-changelog-reviewer`, `skill@klarch-release` and
  `path@knowledge-architect@CLAUDE.md`, step 9; the agent-skills design subdocuments
  audit-method.md and audit-record-axes.md,
  `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`, the model
  design subdocument reference-lints.md, versions-and-releases.md,
  `register@knowledge-architect@rejected` and the comment above `[changelog]` in
  `path@knowledge-architect@knowledge-architect.toml`, read at step 3, the comment also at step 1;
  `milestone@plans@history-commands`, its `README.md`, its `deliberation.md` and its slice
  `spec@history-commands@replay-and-gather`, step 9.
- `design@knowledge-architect@entry-owning-component`, step 3. Cited at:
  `agent@klarch-changelog-reviewer` and `path@knowledge-architect@CLAUDE.md`, step 9;
  naming-and-packaging.md and versions-and-releases.md, read at step 3;
  `milestone@plans@history-commands`, its `README.md` and its slice
  `spec@history-commands@replay-and-gather`, step 9.
- `design@knowledge-architect@changelog-per-published-crate`, step 3. Cited at: naming-and-packaging.md
  and versions-and-releases.md, read at step 3;
  `issue@agent-skills@the-split-scout-weighs-the-size-of-a-changelog`, which cites it for a
  changelog's fixed shape, read at step 3. Read at step 3 besides, though it cites none of the four
  heads: `issue@model@the-plans-layout-is-read-in-three-units`, whose "The first makes the reader
  public API of `model`, with a changelog entry" turns false under the rewritten heads.
- `design@knowledge-architect@facade-role-modules-per-kind-of-use`, step 4, and step 1 for its
  count. Cited at: the check `CLAUDE.md`, the check design subdocument extensions-and-api.md, the
  query design home, naming-and-packaging.md and
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, read at
  step 4. Its citation in the harvested slice write-side-and-reword of
  `milestone@plans@history-commands` is frozen, and is left as it is.
- `design@check@the-facade-publishes-what-a-consumer-needs`, step 4. Cited at: the `CLAUDE.md` of
  cargo-reader, check, create and git, read at step 4;
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`, step 8; the root
  design subdocument components.md, inside `design@knowledge-architect@create-crate`,
  naming-and-packaging.md, and `register@knowledge-architect@rejected`, read at step 4; the search
  file of `milestone@plans@history-commands`, left as it is.
- `design@model@model-facade`, steps 1 and 4. Cited at: extensions-and-api.md, the model
  `CLAUDE.md`, `path@model@src/tree.rs`, components.md and naming-and-packaging.md, and
  `register@knowledge-architect@rejected`, read at step 4, the conforming step re-pointing those
  that cite which items are public to its new head; the search file of
  `milestone@plans@history-commands`, left as it is.
- `design@query@a-function-takes-a-configured-manifest`, step 4. Cited at: `path@query@README.md`,
  `path@query@src/lib.rs`,
  `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`,
  and the doc comment at `path@testing@tests/extension_api.rs`, which `cargo klarch show` does not
  list since the manifest exempts crates/testing/tests, found by grep, read at step 4; the search
  file of `milestone@plans@history-commands`, left as it is.
- `principle@an-operation-in-git-s-terms-is-the-library-s`, step 5. Cited at: the git design home,
  `issue@git@tools-run-git-past-the-wrapper`, the git rejected home, `path@git@src/worktree.rs`, the
  model design subdocument the-crate.md, the model rejected home, the `CLAUDE.md` of worktree-pool
  and of history, the root design subdocuments build-and-tests.md, components.md and
  tools-and-workflow.md, `register@knowledge-architect@rejected`, the comment at
  `path@worktree-pool@Cargo.toml`, and `milestone@plans@history-commands`: each cites the
  principle's main rule, which stands, and is read at step 5 for the clause alone.
- `principle@integrated-test-through-public-api`, step 5, its "a consumer of the project" argued
  again. Cited at: the agent-skills design subdocuments components.md, development.md and
  what-earns-a-record.md, the last in `design@agent-skills@consumer-interface-and-internal-terms`;
  `path@agent-skills@fragments/default-code-shape.md`, the `%%` line over its installed copy,
  changed at step 5; the check design subdocument extensions-and-api.md; the model design
  subdocument the-crate.md; and the root design subdocument components.md, inside
  `design@knowledge-architect@mock-projects-in-one-crate`. Besides, the component-creation skill's
  source holds the principle's words with no citation, the principle naming it, changed at step 5.
  Each citing site is read at step 5 and kept where it cites the principle's rule on a test through
  the public API, which stands.
- `rejected@knowledge-architect@narrowing-instead-of-documenting`, step 5. Cited at:
  extensions-and-api.md and the principle, in the root principles subdocument the-tools.md, step 5;
  the search file of `milestone@plans@history-commands`, left as it is.
- `design@knowledge-architect@doc-lints-table`, step 1 for its split, and step 2 for the head split
  out of it, which step 2 may rewrite: its argument against the documentation lints on the crates
  the setup's ask covers alone rests on the root's design home holding no head that lists them,
  which step 2 writes, so step 2 argues it again. Cited at: the `%%` line of the setup skill's
  section on a Rust project, `path@agent-skills@content/skills/setup/SKILL.md`, the comment above
  the lint table of the root `path@knowledge-architect@Cargo.toml`, and
  `rejected@knowledge-architect@lint-table-per-published-crate`, each read at step 2.
- `design@knowledge-architect@internals-included-not-exported` and
  `rejected@knowledge-architect@helper-exported-from-a-published-library`, step 6. Cited at:
  `path@transcript@src/kinds.rs`, `path@transcript@src/lib.rs`, components.md, inside
  `design@knowledge-architect@xtask-crate`,
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`,
  `path@xtask@src/main.rs`, `path@xtask@src/skill.rs` and `path@xtask@src/transcript_kinds.rs`, each
  judged at step 6; besides, the sentences of `design@knowledge-architect@xtask-crate` and the
  comment of `path@xtask@Cargo.toml` that step 6 names.

**The heads this slice's work or harvest touches without reversing or rewriting them**, drawn from
`cargo klarch show` on each decision above, from the greps of the design homes the steps name, and
from the record search of this slice's design audit; each was judged by the design-record auditor
at that audit, and each one it found non-conformant has its edit in step 1:

- `design@knowledge-architect@api-facade`, read at step 4 and touched only where its "consumers"
  needs the coined sense; conforms;
- step 1 and step 4: `design@cli@command-parsing-home`, `design@agent-skills@top-level-binary-crate`
  and `design@query@query-depends-on-no-check`, each with its edit in step 1;
- step 4: `design@knowledge-architect@cli-crate`,
  `design@knowledge-architect@a-typed-command-prints-and-returns-its-code` and
  `design@knowledge-architect@create-crate`, each conforming;
- step 8: `design@knowledge-architect@git-crate` and
  `design@knowledge-architect@checker-asks-git-through-the-crate`, conforming; and
  `design@query@anchors-listing-command`, `design@query@worklist-writes-and-verifies-the-reports`,
  `design@query@occasion-shaped-output`, `design@transcript@transcript-query-verbs`,
  `design@history@history-output-shape` and `design@knowledge-architect@cause-text-by-fragment-unless-absence`,
  each with its edit in step 1; each is touched where step 8 rewrites its sentence, not where it
  only swaps a reference;
- step 6, if it reverses: `design@knowledge-architect@xtask-crate`, conforming;
- step 1 alone: `design@transcript@transcript-command-reads-any-project`, whose ground the owner's
  ruling of D7 lets step 1 rewrite, as its bullet there says.

Read and left unchanged, under C1's test: `design@model@no-check-below-the-model` and
`design@knowledge-architect@shipped-set-tests-in-the-model`, whose wording holds in both senses of
"consumer". The grep
`grep -rn "library API\|outside the workspace\|consumers outside" docs/design crates/*/docs/design*`,
re-run across line breaks over every head's body, returns
`design@knowledge-architect@versioning-policy`, rewritten at step 3, `design@knowledge-architect@api-facade`,
and two heads that say "outside the workspace" of third-party dependencies, not of a consumer:
it keeps no other head.

**The standing entries the planned work bears on**, read at this slice's design audit:

- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`: its
  re-entry point met by step 1, as step 1 says.
- `issue@agent-skills@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`: step 7
  makes its instance real in `check`, `model` and `git`, and the issue stays open, as step 7 says;
  step 10 depends on its open question on a type reached through a signature.
- `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`: updated at step 8.
- `tripwire@agent-skills@consumer-interface-argued-on-thin-goals`: its horizon counts the merge of
  the commit that writes the root head, step 2, and the review of this branch reads the head's list
  against its firing clause; on the planned list it does not fire, each crate's goal naming a target
  project's agents, extension authors or the generic tools as consumers.
- `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`:
  the harvest judges the losing alternatives of interface heads, as its row says.
- `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`: the
  moment it records is step 7's, which names the development skills.

The record search of this slice's design audit, its fit lines in
[the first design audit's lines](search/design-audit-1.txt).

## Decided design

### This repository's changelog follows its consumer interface

`thread@consumer-interface@changelog-scope-by-interface`, approved on the owner's word in R2, with
the corrections of `argument@consumer-interface@arg-36`, `argument@consumer-interface@arg-37`,
`argument@consumer-interface@arg-38` and `argument@consumer-interface@arg-50`.

- **An entry and a bump class come only from a change of the consumer interface.**
- **A change is entered at the path the consumer uses**, whatever crate holds its code: a change to
  an item at `knowledge_architect::…`, such as `Model`, `Manifest`, `Finding`, `Document`,
  `FindError`, `Entry` or `EntryKind`, or to any method a consumer can call on it there, in `model`,
  `check` or `git`, is entered in `cli`'s changelog.
- **An internal change that changes what a consumer meets is entered in the interface crate**, such
  as a change of `git` that alters a check's verdict: `design@knowledge-architect@entry-owning-component`'s
  rule, kept.
- **Manifest keys are entered in `cli`**, the tool's interface, not in `model`.
- **Lockstep is unchanged**: every published crate takes every version, per
  `design@knowledge-architect@version-lockstep`; an internal crate's changelog holds no section for a
  version with no entry, per `design@model@absent-version-section`.
- **The decisions it carries:** entries by the consumer interface; nearest rival, an entry for every
  change of a published crate's public items, which `design@knowledge-architect@entry-owning-component` writes today for `git`;
  defeated by `thread@consumer-interface@consumer-interface-rule`. Entry at the consumer's path;
  rival, an entry in the crate that defines the item, the session's own first example; defeated by
  `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, since no consumer's build
  names `check` or `model`. No empty section; rival, the session's first "empty sections"; defeated
  by `design@model@absent-version-section`.

### A command's printed output is internal unless the root head names it

`thread@consumer-interface@command-output-scope`, approved on the owner's word in R2.

- **A printed line is internal unless a head names it.** The head names the verdict line, the exit
  codes, and each printed form the installed text instructs an agent to read and act on, which
  step 2 finds by a search of the installed sources and lists.
- **Which data gains a machine-readable form or a library function** stays with
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed to that question,
  `argument@consumer-interface@arg-43`; a machine-readable form that exists and that the installed
  text reads is a printed form the head names.
- **The decision it carries:** printed output internal; nearest rival, the incumbent reading of the
  versioning table, under which every printed change is "a command change"; defeated because the
  installed text, which `goal@agents-get-a-complete-workflow` needs complete, has every target
  project's agents read some printed forms and act on them, the verdict line, the exit codes and
  each other form step 2 lists, while a line it names nowhere is acted on by no consumer the goals
  name. The owner's take
  the issue records, that output is no stable interface save documented exceptions, agrees, as a
  judgement of expected use attributed to the owner.

### The maintenance tool's includes are argued again

`thread@consumer-interface@xtask-reaches-internals`, approved on the owner's word in R5.

- **Step 6 argues the question again**, on the ground that remains once an export from an internal
  crate costs no entry and no bump; the head is reversed if that ground does not hold,
  `argument@consumer-interface@arg-45`.

## Mapping tables

### Each crate of this repository to its status

| crate (directory) | package | status | ground |
| --- | --- | --- | --- |
| crates/cli | `knowledge-architect` | consumer interface: every command, option and manifest key; the printed forms the printed-output head of step 2 names that `klarch` prints, the verdict line, the exit codes and each form the installed text has agents read; the library at `knowledge_architect::…`, its root and its modules `extension`, `document` and `cli` | `goal@agents-get-a-complete-workflow`, `goal@documentation-stays-consistent`, `goal@documentation-has-a-structure-and-a-model` and `goal@tasks-a-tool-does-better-are-the-tool-s`, as step 2 names them; `goal@projects-add-their-own-checks` |
| crates/testing | `knowledge-architect-testing` | consumer interface | `goal@projects-add-their-own-checks`: an extension's tests |
| crates/gates | `knowledge-architect-gates` | consumer interface, its printed forms the head names included | `goal@generic-tools-and-procedures-are-shipped` |
| crates/mutate | `knowledge-architect-mutate` | consumer interface, its printed forms the head names included | `goal@generic-tools-and-procedures-are-shipped` |
| crates/agent-skills | `knowledge-architect-agent-skills` | internal as a library; the installed text's skill names, agent names and section slugs are consumer interface, whose changes its own changelog enters, as the agent-skills head of step 2 says | no goal names an intended consumer of the library; `goal@agents-get-a-complete-workflow` for the installed text; `argument@consumer-interface@arg-35` |
| crates/check | `knowledge-architect-check` | internal; what `cli` and `testing` re-export of it is interface at their paths | no goal names an intended consumer of the crate; `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, a project's build names no crate of the checks; `argument@consumer-interface@arg-35` |
| crates/model | `knowledge-architect-model` | internal; what `cli` re-exports of it is interface at `cli`'s path | the same as `check`; `argument@consumer-interface@arg-50` |
| crates/git | `knowledge-architect-git` | internal; what `cli` re-exports of it, `Entry` and `EntryKind` through `check`'s module `extension`, is interface at `cli`'s path | no goal names an intended consumer of it; the owner's example of an internal crate, `argument@consumer-interface@arg-2`; `design@knowledge-architect@the-binary-crate-keeps-the-package-name` for what is re-exported |
| crates/cargo-reader | `knowledge-architect-cargo-reader` | internal | no goal names an intended consumer of it |
| crates/query | `knowledge-architect-query` | internal | no goal names an intended consumer of it; the owner reported none planned, `argument@consumer-interface@arg-21` |
| crates/transcript | `knowledge-architect-transcript` | internal | the same as `query` |
| crates/worktree-pool | `knowledge-architect-worktree-pool` | internal | the same as `query` |
| crates/create | `knowledge-architect-create` | internal | the same as `query` |
| crates/history | `knowledge-architect-history` | internal | no goal names an intended consumer of it, the same ground as `query`, `thread@consumer-interface@consumer-interface-rule` |
| tools/xtask | none | never published | `path@xtask@Cargo.toml`, `publish = false` |

What the adopting projects depend on, `argument@consumer-interface@arg-8`, agrees with this table and
grounds no row of it, since `goal@serves-one-kind-of-project` rules out narrowing what
knowledge-architect covers on what the projects that exist today need.

### Each kind of change to the changelog it is entered in

| kind of change | entered in |
| --- | --- |
| a finding of a check, a check made stricter or looser, wherever its code lands | `cli` |
| a manifest key | `cli` |
| a command or an option of `klarch` | `cli` |
| a printed form the printed-output head of step 2 names | the crate whose interface the consumer meets it through: `cli` for what `klarch` prints, the verdict line, an exit code, a finding line's shape, a line `worklist --out` prints, a summary line the routing reviewer reports, the JSON of `worktree take --json` and the other forms the head lists; `gates` for what the gates runner prints; `mutate` for what the hand mutation prints |
| an item at `knowledge_architect::…`, or a method a consumer can call there on a type re-exported there, per `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`, wherever its code lands, in `check`, `model` or `git` | `cli` |
| an item of `testing`'s library, `check`'s module `run` that it re-exports included | `testing` |
| an item of the gates library | `gates` |
| an item of the mutation library | `mutate` |
| the installed text, the part of the consumer interface `agent-skills` carries while its library is internal | `agent-skills`, as today, per `design@knowledge-architect@entry-owning-component`, the member step 1 moves into it: the installed skills are the text that crate ships, and the manifest admits the Workflow category in its changelog alone |
| where a consumer finds the entries it must act on | the changelogs the consumer's installed text reads, as `design@knowledge-architect@entry-owning-component` says |
| an internal change that changes what a consumer meets | the interface crate the consumer meets it through, by the rows above |
| an internal change no consumer meets | none: it sets no bump class |

## Losing alternatives

- **An entry for every change of a published crate's public items**: lost to
  `thread@consumer-interface@changelog-scope-by-interface`.
- **An entry in the crate that defines a re-exported item**, the session's first example: lost to
  the same thread, `argument@consumer-interface@arg-36`.
- **Empty sections in an internal crate's changelog**: lost to the same thread,
  `argument@consumer-interface@arg-37`.
- **Every printed line a part of the command's usage**: lost to
  `thread@consumer-interface@command-output-scope`.

## Harvest

At the end of the slice, under `skill@knowledge-architect-decision-recording`. Each new slug below
names its decision and was free by `cargo klarch id` at this slice's design audit; the harvest
checks it again; no rule ties a thread's slug to an entry's, the design not kept
`rejected@agent-skills@thread-slug-is-entry-id`.

- `thread@consumer-interface@consumer-interface-record`, this repository's part: the root head of
  step 2, citing the agent-skills head slice 1's harvest wrote, and the agent-skills head of step 2
  on which part of that crate is consumer interface.
  `#consumer-interface-record → this-repository-s-consumer-interface, installed-text-is-the-crate-s-consumer-interface`.
- `thread@consumer-interface@command-output-scope`: the head of its own step 2 writes beside the root
  head. `#command-output-scope → printed-output-internal-unless-named`. Its losing alternative,
  every printed line a part of the command's usage, is judged by the recording tests.
- `thread@consumer-interface@changelog-scope-by-interface`: the heads step 3 rewrites carry it; no
  new head unless an entry test admits one apart from them.
  `#changelog-scope-by-interface → versioning-policy, changelog-entries, entry-owning-component, changelog-per-published-crate`.
  The incumbent, an entry for every change of a published crate's public items, and the losing
  alternatives above are judged by the recording tests for a `rejected` entry.
- `thread@consumer-interface@xtask-reaches-internals`: the head step 6 rewrites or reverses;
  `#xtask-reaches-internals → internals-included-not-exported` where it is rewritten, or
  `#xtask-reaches-internals → maintenance-tool-uses-exports` where it is reversed, the reversed
  decision moving to the `rejected` home where a recording test admits it, and
  `rejected@knowledge-architect@helper-exported-from-a-published-library` leaving that home in the
  same change.
- The `deferred` issue of the manifest key with a check, opened in `register@check@issue` under
  `skill@knowledge-architect-issue-tracking`: whether a manifest key declaring a Component internal,
  with a check refusing a changelog entry in it, is built for every project; its trigger, the design
  discussion of `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`,
  whose own work decides what a shipped changelog procedure checks, and so whether such a key and
  check are part of it. The rival stays in the plan and in the issue while its question
  is open, per `design@agent-skills@losing-shape-test`.
- `model` as a consumer interface crate, a losing alternative of the milestone document, judged by
  the recording tests for a `rejected` entry.
- The losing alternatives of interface heads, every printed line as usage, `model` as an interface
  crate and the manifest key, are judged by test 1 of the recording tests, which by its letter
  admits every rival of an interface head: the harvest states, in its commit, the reading of that
  test it takes for each, and adds the instance to
  `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`,
  whose re-entry point, a change to the tests, this slice does not meet.
- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` gains
  this slice as an instance: the splits of step 1.
- The issues of step 8, closed or narrowed in the commit that carries step 8.
- The premortem's cause 1, judged as a tripwire by the standard of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`.
- The mapping above, `#<thread> → <entry slug>`, in the harvest's commit message.
