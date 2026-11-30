# `transcript show` redacts the machine's private data, ends at a message, and classes six new values of the format

## Status and audience

This spec is the plan of one branch and one pull request. Its work:

- `klarch transcript show` gains `--redact`, which replaces in everything `show` prints the
  machine's private data a committed transcript must not carry, by the mapping of "Mapping tables",
  reading a user-level file, `redact.toml`, for the owner's own terms and one opt-in;
- `show` gains `--to` and `--to-line`, which end its output at a message, as `--from` and
  `--from-line` start it;
- the reader classes six values of the transcripts' format it now counts as unrecognised;
- two moves come first: the transcript tests of `path@testing@tests/binary.rs` to a file of their
  own, and `path@transcript@src/reader.rs` split;
- the installed planning skill extracts a committed transcript with one command, and its removal
  step keeps the session's whole read for what the option does not remove.

It is written for a session that did not witness the design discussion that produced it. It leaves
the repository in a commit of its own, after its harvest and the review before the merge.

- Where this spec and a design home disagree on a point that "What is already decided" does not
  list as rewritten, the design home wins, and the disagreement is a defect of this spec.
- Every name it uses is defined under Names or "New names, in one place", or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. The five defaults put to the owner, D1 to D5, under "Defaults awaiting the owner", are
  ruled: the owner agreed to each.
- It was assembled from one session's transcript, `transcripts/1.txt`. The discussion begins at the
  owner's message that opens "I want to add an option to cargo klarch transcript show" and ends at
  the owner's message "q1 q2 q3 defaults", whose second line is "table accepted". Find the session
  by that opening message, never by an identifier. It holds four messages of the owner, called
  rounds 1 to 4, each named by its opening words:
  - round 1, "I want to add an option to cargo klarch transcript show";
  - round 2, "show-redacts-private-data agreed";
  - round 3, "paths-outside-the-project agreed with default shape";
  - round 4, "q1 q2 q3 defaults".

  The session's reply after each of rounds 1 to 3 is called "the reply to round n". The session's
  replies to rounds 2 and 3 carry the headings "Round 2" and "Round 3" in the transcript. Between
  round 3 and the reply to round 3, the session sent one short correction, called "the correction
  after round 3", the message that opens "Both are running in the background".
- `transcripts/1.txt` was cleaned by hand before its commit with the placeholders the design decided,
  `~`, `<project>`, `<host>`, `<user>`, `<email>` and `<redacted>`, so that
  `acceptance@show-redacts-and-ends-at-a-message@redacted-extraction-matches-the-hand-cleaning` can
  compare it with the output of the built option.

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, the work of a spec.

## Names

- **the session**: the agent session of the discussion; **the owner**: the person whose word closes
  a fork, per `primer@question-authority`.
- **rounds 1 to 4, the reply to round n, the correction after round 3**: as "Status and audience"
  defines them.
- **the record search**: the whole-record search the discussion ran over its draft between round 3
  and the reply to round 3; its generated lines are [the discussion's search](search/discussion-1.txt).
- **the scout**: `agent@knowledge-architect-code-split-scout`, dispatched over the same draft; its
  report stays in the session's scratch space, and the reply to round 3 states its findings.
- **Q1, Q2, Q3**: the three questions the reply to round 3 put to the owner, ruled in round 4, under
  "Defaults awaiting the owner".
- **D1**: the default the review of the spec put to the owner, under "Defaults awaiting the
  owner"; **D2** and **D3**: the defaults the review before the merge put to the owner, under the
  same section.
- **the review of the spec**: the first review of this spec, before its work starts, whose answers
  the arguments from `argument@show-redacts-and-ends-at-a-message@arg-49` on record.
- **P1 to P7**: the premortem's causes, under Premortem.
- **AC1**: the acceptance criterion the reply to round 3 named,
  `acceptance@show-redacts-and-ends-at-a-message@redacted-extraction-matches-the-hand-cleaning`.
- **a kept line**: a line `show` prints: every entry of the session but a tool line without
  `--tools`, as `show` in `path@transcript@src/command.rs` filters them.
- **a line the owner typed**: an entry whose label `Label::owner_typed` accepts, in
  `path@transcript@src/reader.rs`; `start` in `path@transcript@src/command.rs` finds `--from TEXT`
  among them.
- **the encoded form** of a path: the name the harness gives a project's directory under its
  `projects` directory, the path with each character that is not an ASCII letter or digit written
  `-`, as `-home-alice-dev-proj` for a project at `/home/alice/dev/proj`; see Readings.
- **the home directory**: `HOME`, or `USERPROFILE` on Windows where `HOME` is unset; a variable
  set to the empty string counts as unset.
- **the project root**: the root the caller hands `transcript`, and, from a linked worktree, the
  main checkout's root, which `root_filter` in `path@transcript@src/command.rs` adds through
  `main_worktree_path` of the `git` crate. The redaction takes both whatever `--all-projects` says:
  under `--all-projects`, `root_filter` returns no root, so the redaction reads the two roots
  itself, the second through `main_worktree_path`.
- **a placeholder**: each of `~`, `<project>`, `<home>`, `<host>`, `<user>`, `<email>`,
  `<redacted>` and `<outside the project>`, as "Mapping tables" writes them.
- **the counts line**: the last line `show --redact` prints, under "Decided design", "The counts
  line, last".
- **a path component**: a non-empty part of a path between two separators, `/` or `\`, or after
  the last one.
- **the six values**: the top-level line types `agent-name`, `custom-title`, `data-flow-records` and
  `derived-from`, and the `attachment.type` values `plan_mode_exit` and `pdf_reference`.
- **the known sets**: the constants of `path@transcript@src/reader.rs` named `KNOWN_*`, which list
  the values of the format the reader knows.
- **a move-only step**: a step whose commits hold a move alone, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`.

## What the work is

What exists today at each site the work touches:

- **`show`** is `show` in `path@transcript@src/command.rs`, run with a `ShowOptions`, whose public
  fields are `session`, `from`, `subagents`, `tools`, `full`, `all_projects` and `json`; `from` is an
  `Option<ShowFrom>`, `ShowFrom::Text` or `ShowFrom::Line`. The struct has no `#[non_exhaustive]`
  and is re-exported by `path@transcript@src/lib.rs`. `show` prints, all through `outln!` of
  `path@transcript@src/output.rs`:
  - the header, by `header`, the lines of `Inventory::header_lines`, which name transcript files and
    the paths of the texts the harness cut;
  - without `--json` alone, the line `# session <handle>: <name>`, where `<name>` is `Corpus::name`
    of the session's file; under `--json`, no line names the session's file;
  - each kept line by `print_entry`, in text or in JSON;
  - under `--subagents`, one line per subagent, naming its file by `Corpus::name`, then its lines;
  - the refusals `no-session` and `no-line`, after the header. To resolve the handle, `show` reads
    every file of the project, so the `no-session` refusal prints the header of that whole index,
    cut notices included; once the handle resolves, it reads the session's file alone and prints
    that file's header.

  No option ends the output, and none removes private data. The documentation of `transcript` in
  `path@transcript@src/command.rs`, its `# Errors` list and its paragraph on the exit-1 cases of
  `show`, lists what makes the command refuse or exit 1; the crate documentation of
  `path@transcript@src/lib.rs` says what the crate reads, `CLAUDE_CONFIG_DIR` or `.claude` of `HOME`.
- **The declaration** is `TranscriptShowArgs` in `path@cli@src/cli/transcript.rs`, public in the
  facade, with `from` and `from_line` exclusive by `conflicts_with`, converted into `ShowOptions`
  in the same file. `cli::run`, in `path@cli@src/cli/mod.rs`, also refuses a value built without
  clap that holds both starts, with "`--from` and `--from-line` exclude each other", per
  `design@cli@command-parsing-home`; its test is `run_refuses_a_transcript_show_value_with_both_starts`
  in the same file. Struct literals of `TranscriptShowArgs` stand in the tests of
  `path@cli@src/cli/transcript.rs` and in that test. The usage is `path@cli@README.md`: its command
  listing, its section on `transcript`, and its table "Exit codes", whose exit-1 row lists the cases
  of `transcript show`.
- **The reader**, `path@transcript@src/reader.rs`, holds the known sets, the resolution of the
  transcript directory (`transcript_dir`, which reads `CLAUDE_CONFIG_DIR` then `HOME`), `Label`,
  `Inventory` with its survey `Inventory::survey`, `Corpus` with the session cut and the subagent
  attachment, the labelling, and its unit tests in `mod tests`. None of the six values is in a known
  set: a search for each quoted value in the file finds none. `KNOWN_ATTACHMENT_TYPES` says
  `queued_command` is used and the others ignored on purpose. One known set,
  `KNOWN_ORIGIN_KINDS`, is read by the labelling as well as by the survey. The unit test
  `every_known_value_is_surveyed_without_a_note` writes every known value by hand, not read from
  the constants, so a value added to a known set is covered by it only once added to its lists.
- **The maintenance tool** includes `path@transcript@src/kinds.rs` and
  `path@transcript@src/reader.rs` by `#[path]` in `path@xtask@src/main.rs`, as modules `kinds` and
  `reader` at its root, per `design@knowledge-architect@internals-included-not-exported`; `cargo x transcript-kinds`
  is the inventory a value is classed on. Two sites of xtask name `crate::reader`: the comment above
  the includes in `path@xtask@src/main.rs`, and the import of `path@xtask@src/transcript_kinds.rs`;
  `path@transcript@src/kinds.rs` imports from `crate::reader` too.
- **The transcript tests** of the binary are in `path@testing@tests/binary.rs`: the section that
  opens at the comment line naming `transcript` between dashes, near line 8649, and ends with
  `transcript_an_empty_config_dir_or_home_reads_as_unset`, plus
  `a_closed_stdout_ends_transcript_with_exit_2`, near line 3408, which calls `transcript_case` of
  that section. `run_with_env`, near line 39, is used inside that section and outside it. The test
  helper `transcript_dir`, near line 17, outside the section, is called by the section alone. The
  fixtures are under `path@testing@tests/transcripts/`; `transcript_config` and `transcript_line`
  of the section write a fixture inline, any text with `{{root}}` replaced by the copy's root.
  The link helpers `link_dir` and `link_file` are in `path@testing@tests/links/mod.rs`, which a
  test file includes by `mod links;`, as `path@testing@tests/binary.rs` does; they serve every
  system the tests run on. `path@transcript@CLAUDE.md` names `path@testing@tests/binary.rs` as
  their tests' file.
- **The installed planning skill**, source `path@agent-skills@content/skills/planning/SKILL.md`,
  section "What a spec holds": the committed transcript is the output of
  `{{command}} transcript show <session> --from "<opening words>"`; a sentence says the command has
  no option that ends its output, so the last session's output is cut by hand; the removal step
  reads the file whole and removes every path under a home directory, every e-mail address, every
  credential and token, and the pasted material the owner marks.
- **The transcript reviewer**, source `path@agent-skills@content/agents/transcript-reviewer.md`,
  extracts with `--from ... --full`. The work leaves it unchanged: its output is never committed,
  and it reads to the end of the work, so neither `--redact` nor `--to` applies (the reply to
  round 3, "Met outside the task").
- **No user-level configuration file** is read by any crate of the workspace. `toml` is declared
  `toml = "1.1.4"` under `[dependencies]` by `check`, `cargo-reader`, `model` and `create`, and under
  `[dev-dependencies]` by `cli` and `testing`; xtask declares `toml = "1"` under
  `[dev-dependencies]`; `Cargo.lock` resolves it to 1.1.6; `transcript` does not declare it. No
  crate of the workspace declares a crate that reads the hostname, and the workspace forbids
  `unsafe` code, `unsafe_code = "forbid"` in the root `Cargo.toml`.

**Outside the work**, each with what owns it:

- `--redact` on `list` and `search`: their output is never committed,
  `thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`.
- A project-level redaction file: a later spec if it is ever wanted,
  `thread@show-redacts-and-ends-at-a-message@local-redaction-config`.
- Replacing commit SHAs:
  `thread@show-redacts-and-ends-at-a-message@branch-shas-kept-in-transcripts`.
- Pattern replacement of tokens and credentials:
  `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading`.
- `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out` and
  `issue@transcript@a-claude-p-prompt-asks-for-a-finding-in-every-header`: left to their own
  discussions, Q2 and Q3.
- The split of `path@testing@tests/binary.rs` by command:
  `issue@testing@binary-rs-is-past-one-read` stays open for the other commands,
  `thread@show-redacts-and-ends-at-a-message@transcript-tests-file`.
- The reshaping of the rule on touched heads:
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, its own
  discussion, Q1.
- The transcript reviewer's extraction, as above.

## What is already decided

**The design rests on these decisions, and does not argue them again:**

- `design@transcript@transcript-labels-in-code`: a line keeps the label its fields give it. The
  redaction runs on the text of a labelled entry and changes no label, and `--to TEXT` finds a line
  the owner typed by its label, as `--from` does, never by a test of its text.
- `design@transcript@transcript-format-tolerated-and-reported` and
  `design@transcript@format-classed-on-the-inventory`: the six values are measured with
  `cargo x transcript-kinds` before they are classed, and each comment cites that measurement.
- `design@transcript@transcript-format-tolerated-and-reported` and
  `design@agent-skills@unrecognised-entries-reach-upstream`: the header ends, where it names a line
  or a value it does not recognise, with the line asking for it to be reported; so the counts of
  `--redact` are no header line but the output's last line, and the line `--redact` prints on an
  unknown key of its file stands before that request.
- `design@transcript@transcript-directory-resolution` and `design@transcript@transcript-command-reads-any-project`:
  the project's roots, its own and the main checkout's, come from the root the caller hands in. The
  first also quotes the harness's documented rule for the encoded form, which Readings cites.
- `design@agent-skills@behaviour-additions-need-real-use`: the planning skill gains no instruction
  that answers a predicted lapse; its sentence on the words of `--to` states a fact the tool fixes.
- `goal@every-target-project-can-adopt-it`: each target project moves to a new version when it
  chooses, so a key of the user-level file that a binary does not know is reported and skipped,
  never refused.
- `design@knowledge-architect@internals-included-not-exported`: the maintenance tool includes the reader's files by
  `#[path]`, so the split keeps xtask building with one more include.
- `design@cli@command-parsing-home`, `design@cli@arguments-parse-through-clap` and
  `design@cli@exit-code-ladder`: the new options are declared in `cli` and converted into
  `ShowOptions`; a refusal by arguments exits 2, and an end that reaches no line exits 1.
- `design@knowledge-architect@a-copy-of-the-writer-per-crate`:
  `path@transcript@src/output.rs` stays a copy of the writer, so the redaction is not put in it.
- `design@knowledge-architect@platforms-served`: the home directory, the other homes, the project
  root and the configuration file are resolved on Linux, macOS and Windows, and tested on each by
  the gates.
- `design@knowledge-architect@scratch-removed-by-a-guard`: each scratch directory a new test makes,
  the `HOME` and the `XDG_CONFIG_HOME` it sets included, is a `tempfile::TempDir` guard whose name
  opens with `klarch-`.
- `design@agent-skills@transcript-extraction-is-the-checker-s`: the planning skill states the
  command and what the session's read still does, and holds no extraction rule of its own.
- `design@agent-skills@shipped-text-cites-no-entry`: the planning skill writes the command as
  `{{command}} transcript show ...`, and cites the heads in `%%` lines alone.
- `design@agent-skills@transcript-pushed-with-the-branch`: kept as it stands.
- `design@knowledge-architect@versioning-policy`, `design@knowledge-architect@changelog-entries` and
  `design@knowledge-architect@entry-owning-component`: the entries of step 7.
- The goals the criteria derive from: `goal@tasks-a-tool-does-better-are-the-tool-s` and
  `goal@the-workflow-improves-through-real-use`.

**The decisions the work rewrites**, each in place at the harvest, with every text that references
it, from `cargo klarch show` on it and a search of its wording in the design homes, and what judges
or updates each:

| decision | how it changes | texts referencing it | judged or updated by |
| --- | --- | --- | --- |
| `design@agent-skills@committed-transcript` | the end of a committed transcript comes from `--to` or `--to-line`, with words that occur only in the owner's checkpoint message, and the cut by hand goes; the extraction gains `--redact`; it states that a discussion's record of an agent's report is the session's relaying message, per `thread@show-redacts-and-ends-at-a-message@agent-reports-relayed` | the planning skill's source, at its `%%` lines citing it and its sentence "has no option that ends its output"; `design@agent-skills@discussion-record-apart`, `design@agent-skills@ledger-from-transcript`, `design@agent-skills@transcript-removal-step`, `design@agent-skills@plan-records-the-exchange`, `design@agent-skills@attribution-replaces-quotation` and `design@model@plan-document-directory` (cited twice), each citing it for what a committed transcript is, which the work keeps | step 6 for the skill; the harvest for the head; the cited heads re-read at the harvest, none expected to change |
| `design@agent-skills@transcript-removal-step` | the step is narrowed: `--redact` does the home paths, the project root, the other homes, the user name in paths, the hostname, the e-mail addresses and the owner's terms; the session's whole read stays, for credentials, tokens, the pasted material the owner marks and what the option missed. The narrowing is stated with its argument, `argument@show-redacts-and-ends-at-a-message@arg-32`, and its rival `<path removed>`; it also receives the half of `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading` that is the session's read, citing the transcript head of that thread | the planning skill's source, its removal step and its `%%` line; `design@agent-skills@committed-transcript`, which cites it; `design@agent-skills@transcript-pushed-with-the-branch`, which cites it for the step being done, kept; its own last sentence, which cites this spec in place of the issue it scheduled | step 6 for the skill; the harvest for the head and for the sentence of `design@agent-skills@committed-transcript`, rewritten there anyway |
| `design@transcript@transcript-query-verbs` | `show` gains `--to` and `--to-line`, members its argument covers, and the exit-1 list gains "the end reaches no line"; `--redact` takes a head of its own, `argument@show-redacts-and-ends-at-a-message@arg-30` | `design@agent-skills@transcript-found-by-listing`, the transcript reviewer's extraction, kept; `path@cli@README.md`, its listing, its section on `transcript` and its table "Exit codes", which do not cite it by its slug; the issue entries `issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch`, `issue@transcript@list-branch-misses-a-session-that-worked-in-a-worktree`, `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` and `issue@knowledge-architect@command-output-is-not-declared-a-contract`, each citing it for `list` or for the command's output in general, which the work keeps | step 4 for the README; the harvest for the head, and for each issue entry, re-read and expected to stay as it is |
| `design@knowledge-architect@printed-paths-with-slashes` | its sentence that the paths `transcript` prints "are absolute, or relative to the transcript directory" becomes false under `--redact`; the exemption it states holds, and only that sentence is rewritten | `design@model@path-spelling-home`, which cites it for the slash rule, kept; the doc comment of the function that spells a printed path, in `path@model@src/finding.rs`, and `issue@query@worklist-spells-its-paths-by-the-system-where-the-search-workflow-reads-slashes`, each citing it for the slash rule, kept | the harvest, each re-read and expected to stay as it is |
| `design@knowledge-architect@transcript-crate` | amended, reasoning over the purpose criterion and the reason-to-change criterion of `skill@knowledge-architect-component-creation@component-criteria`: the redaction is a second reason to change, a new kind of private data, accepted as a side domain of the crate, in `path@transcript@src/redact.rs`, against the rival "a crate of its own"; the user-level file's location is part of the redaction while it is the only user-level file the product has, and a second one reopens where the location lives, then a decision of the root | `path@transcript@CLAUDE.md`; `design@transcript@transcript-command-reads-any-project`; `design@knowledge-architect@a-copy-of-the-writer-per-crate`, each citing it for the crate's existence, kept | the harvest |
| `design@transcript@cut-text-reported` | its sentence that every verb's header prints, for a cut, "the path, or that it names none" becomes false under the opt-in of the user-level file, which writes the path `<outside the project>`; the cost is stated, and the reviewer, who never runs `--redact`, still reads the path | the comments of `path@transcript@src/reader.rs` near lines 484 and 1355; `design@transcript@transcript-labels-in-code`; `issue@transcript@a-persisted-tool-result-is-named-in-no-header` and `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out`, each citing it for the cut notice without `--redact`, kept | the harvest, each re-read and expected to stay as it is |

**The heads the work touches without rewriting their decision**, which step 8 brings to the rules
on design heads, `primer@design-heads`, before the harvest. The list was drawn from
`cargo klarch show` on each decision above, and from a search of the design homes for `reader.rs`,
`--from-line`, "no option that ends" and "home directory"; it keeps each whose text the work will
change:

- `design@knowledge-architect@internals-included-not-exported`, whose text names the reader's files that xtask
  includes, and gains the file step 2 adds.

The six decisions the work rewrites are not in this list, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` lists only the heads a harvest
touches apart from those it rewrites: the harvest rewrites each of them in place under
`skill@knowledge-architect-decision-recording@head-shape`, which brings each decision a head
bundles to a head of its own, and the decision-record axis of the review before the merge judges
the result. For `design@agent-skills@committed-transcript` and
`design@transcript@transcript-query-verbs`, the two heads Q1 named, that is the rule
`design@agent-skills@existing-heads-on-touch` as recorded, which Q1 ruled this branch follows.

The other heads the search returned cite these decisions for what the work keeps:
`design@agent-skills@transcript-extraction-is-the-checker-s`,
`design@agent-skills@transcript-found-by-listing`, `design@agent-skills@discussion-record-apart`,
`design@agent-skills@ledger-from-transcript`, `design@agent-skills@plan-records-the-exchange`,
`design@agent-skills@attribution-replaces-quotation`,
`design@agent-skills@transcript-pushed-with-the-branch`, `design@model@plan-document-directory`,
`design@model@path-spelling-home`, `design@transcript@transcript-command-reads-any-project` and
`design@knowledge-architect@a-copy-of-the-writer-per-crate`.

**The record search's verdicts whose outcome changed something**, each with that outcome (the
other verdicts are in [the discussion's search](search/discussion-1.txt)):

- `design@transcript@transcript-query-verbs`, conflicts: rewritten as above; `--redact` takes a head
  of its own.
- `design@agent-skills@committed-transcript`, conflicts: rewritten as above, with the condition
  that `--to` ends at the first line the owner typed that holds the words, so the words occur only
  in the checkpoint message, or `--to-line` is used (P5).
- `design@agent-skills@behaviour-additions-need-real-use`, constrains: the skill states which words
  `--to` takes, a fact the tool fixes, and no instruction to check the last line printed, which
  would answer the predicted lapse P5 with no evidence from real use.
- `design@agent-skills@unrecognised-entries-reach-upstream`, constrains: `--redact` drops no line of
  the header, and the request to report stays its last line; the counts are the output's last line.
- `design@transcript@cut-text-reported`, which the verdict asked to state the cost of the opt-in on
  a cut notice's path: the cost is stated, and the head is listed as rewritten above.
- `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`,
  touches: the harvest row of the losing alternatives names each rival and the reading of the first
  test it takes.
- `design@agent-skills@transcript-removal-step`, conflicts: rewritten as above, the narrowing
  argued.
- `design@knowledge-architect@printed-paths-with-slashes`, conflicts: its one sentence rewritten.
- the issue `an-option-anonymizes-what-transcript-prints`, closes: closed by the commit
  that adds this spec. Its closing text asks for a test over a branch SHA; the issue left its
  replacements to a discussion, and
  `thread@show-redacts-and-ends-at-a-message@branch-shas-kept-in-transcripts` rules the SHA part
  out, so the test holds a home path and no SHA replacement.
- the issue `show-has-no-option-that-ends-its-output`, closes: closed by the commit that adds
  this spec.
- the issue `three-metadata-line-types-of-harness-2-1-332-are-unrecognised`, closes: closed by
  the commit that adds this spec, the classing of step 3 measured with `cargo x transcript-kinds`
  as it asks.
- the issue `reader-rs-is-past-one-read`, trigger met: became
  `thread@show-redacts-and-ends-at-a-message@reader-split`, step 2; closed by the commit that adds
  this spec.
- `issue@testing@binary-rs-is-past-one-read`, trigger met: became
  `thread@show-redacts-and-ends-at-a-message@transcript-tests-file`, step 1; the issue stays open
  for the other commands, and step 1 notes this instance in it.
- the issue `a-committed-transcript-cuts-the-reports-of-agents`, trigger met: became
  `thread@show-redacts-and-ends-at-a-message@agent-reports-relayed`, closed by its argued decision;
  closed by the commit that adds this spec.
- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, trigger
  met: Q1, ruled in round 4: this branch follows `design@agent-skills@existing-heads-on-touch` as
  recorded, in step 8; the issue stays open.
- `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out`, trigger met: Q2, ruled
  in round 4: left out.
- `issue@transcript@a-claude-p-prompt-asks-for-a-finding-in-every-header`, trigger met: Q3, ruled in
  round 4: left out.
- `design@check@backticked-bare-id`, constrains: the configuration key took the name
  `paths-outside-project`, since the thread's id would collide with it.
- `design@agent-skills@pinned-binary-runs-inside-the-project`, constrains: binaries of several
  pinned versions read one user-level file. The verdict asked that an older binary meeting a key a
  newer one added neither refuse nor misread the file. The discussion first answered with a
  refusal with exit 2, `argument@show-redacts-and-ends-at-a-message@arg-37`; the review of the spec
  reversed it to the verdict's shape: the binary skips the key and says so in a header line, so the
  owner sees which redaction it did not apply,
  `argument@show-redacts-and-ends-at-a-message@arg-50`.
- `design@knowledge-architect@versioning-policy`, constrains: the new public fields of `ShowOptions`
  are a major entry of transcript's changelog, step 7.
- `design@transcript@transcript-directory-resolution`, constrains, and the closing section of the
  searcher that graded `issue@git@paths-are-decoded-outside-the-listings`: `<project>` covers the
  main checkout's root from a linked worktree.
- The searcher's closing section that named `issue@check@the-tests-read-the-machine-s-git-configuration`
  as the same hazard: every test of `--redact` sets `HOME` and `XDG_CONFIG_HOME` to directories of
  its own (P7).
- `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`, touches: the project root
  is matched in the spelling the transcript writes, with no verbatim prefix `\\?\` on Windows,
  under "Decided design", "The redaction".

## Criteria

### The tool takes over what each session now scripts or cuts by hand `##tool-takes-over-the-hand-work`

Binding. Source: `goal@tasks-a-tool-does-better-are-the-tool-s`; the reply to round 1. Satisfied by
`thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`,
`thread@show-redacts-and-ends-at-a-message@show-ends-at-a-message` and
`thread@show-redacts-and-ends-at-a-message@local-redaction-config`.

### The owner's words are kept verbatim, except the private data the removal step removes `##owner-words-kept-verbatim`

Binding. Source: `design@agent-skills@committed-transcript`, which commits a transcript to keep
those words; the reply to round 1. Satisfied by
`thread@show-redacts-and-ends-at-a-message@user-and-host-names` (the user name only as a path
segment), the second-`@` clause of
`thread@show-redacts-and-ends-at-a-message@email-addresses-replaced`, and the counts line.

### An unknown value of the format is counted, then classed on the inventory `##unknown-value-counted-and-classed`

Binding. Source: `design@transcript@transcript-format-tolerated-and-reported` and
`design@transcript@format-classed-on-the-inventory`; the reply to round 1. Satisfied by
`thread@show-redacts-and-ends-at-a-message@unrecognised-values-classed`.

### No replacement implies a completeness it lacks: the session still reads the file whole `##no-implied-completeness`

Weighed. Source: `design@agent-skills@transcript-removal-step`; the reply to round 1. Satisfied by
`thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading`.

## New names, in one place

```text
crates/transcript/src/command.rs
  ShowOptions::to: Option<ShowTo>          new public field: where `show` ends
  ShowOptions::redact: bool                new public field: `--redact`
  ShowTo                                   new public enum, re-exported by lib.rs
  ShowTo::Text(String)                     ends after the first line the owner typed, after the
                                           first line printed, whose text holds the words
  ShowTo::Line(usize)                      ends after the last kept line numbered N or below
crates/transcript/src/redact.rs            new module: the redaction, its configuration file and
                                           the counts line
crates/transcript/src/inventory.rs         new module, by the move of step 2: the known sets,
                                           `Inventory` and its survey
crates/transcript/Cargo.toml               gains under [dependencies] `toml = "1.1.4"`, the requirement
                                           the other crates' [dependencies] write, and `gethostname`,
                                           at its latest version, written as `regex` is
crates/cli/src/cli/transcript.rs
  TranscriptShowArgs::to: Option<String>       `--to TEXT`, conflicts with `to_line`
  TranscriptShowArgs::to_line: Option<usize>   `--to-line N`
  TranscriptShowArgs::redact: bool             `--redact`
crates/testing/tests/transcript.rs         new test file, by the move of step 1
redact.toml                                the user-level configuration file; keys `terms` and
                                           `paths-outside-project`
```

The names of the redaction's functions and types inside `path@transcript@src/redact.rs`, of the
unit tests' file of step 2, and of the test helpers step 1 moves or shares, are the implementer's.
Existing: `ShowOptions`, `ShowFrom`, `TranscriptShowArgs`, `Inventory`, `Corpus::name`, `outln!`,
`root_filter`, `main_worktree_path`, `run_with_env`, `transcript_case`, `transcript_config`,
`transcript_line`, `link_dir`, `link_file`, `KNOWN_ORIGIN_KINDS`,
`every_known_value_is_surveyed_without_a_note`, `run_refuses_a_transcript_show_value_with_both_starts`;
and two functions named `transcript_dir`: the library's, in `path@transcript@src/reader.rs`, which
resolves the transcript directory, and the test helper of `path@testing@tests/binary.rs`, which
names the directory of the transcripts' fixtures.

## Decided design

### `--redact` on `show` alone, over everything it prints, with a counts line

`thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`.

- `show --redact` applies the mapping of "Mapping tables" to every string `show` prints: each header
  line, the line naming the session's file (printed without `--json` alone), each kept line's text,
  each subagent line, and the refusals `no-session` and `no-line`, in text and in `--json`. In
  `--json`, each value is redacted before it is serialised, so an escaped backslash of a Windows
  path is never what the mapping reads (P1). An error `transcript` returns, which `klarch` prints to
  stderr, is outside it: stderr is never committed.
- `--from TEXT` and `--to TEXT` match the raw text of a line, before redaction, so a session finds
  its start and its end by the words it read in the transcript, whatever the redaction makes of
  them.
- The configuration file is read, and every refusal of `--redact` made, before anything is printed,
  so a refusal with exit 2 follows no output on stdout.
- Under `--redact`, a home directory that is unset, `HOME` and on Windows `USERPROFILE` both unset or
  empty, is a refusal with exit 2 naming the variable, since row 3 of the mapping, the home
  directory, cannot apply, `argument@show-redacts-and-ends-at-a-message@arg-51`.
- The redaction is applied at the print sites of `show`, not in `path@transcript@src/output.rs`,
  which stays a copy of the writer. A test over the whole output of `show --redact`, run with a home
  directory of its own, covers the header, the lines, the subagent names and `--json` (P6).
- `list` and `search` take no `--redact`.
- The option is named redact, not anonymize: the output still names the owner, such as in a
  repository URL that holds the GitHub login, and data already in the git repository, the GitHub
  login and the GitHub e-mail, needs no redaction since every commit publishes it.
- Without `--redact`, `show` reads no configuration file and prints what it prints today.

**The counts line, last.** Under `--redact`, the last line `show` prints counts the replacements of
each row of the mapping, in the order of the mapping, as
`# redacted: project <n>, outside the project <n>, home <n>, other homes <n>, user <n>, email <n>, terms <n>, host <n>`
in text. Under `--json`, the last object printed is `{"redacted": {<row>: <count>, ...}}`, one key
per row of the mapping, each key the row's name in the column "counted as". It comes after every
entry, the subagents' included, and after a refusal message, `no-session` or `no-line`, so it
counts all that was printed; a refusal with exit 2 prints nothing, so no counts. It is printed
whenever `--redact` prints anything, its counts zero or not, so a reader sees that the option ran.
It lets a reader notice a replacement that should not have happened, such as a hostname that is a
common word rewriting the owner's words (P3).

- It is the last line, not a header line: the header ends with the request to report what it does
  not recognise, per `design@transcript@transcript-format-tolerated-and-reported` and
  `design@agent-skills@unrecognised-entries-reach-upstream`, and `show` prints each entry as it
  goes, so a header line cannot count the entries after it,
  `argument@show-redacts-and-ends-at-a-message@arg-49`.
- The reply to round 3 gave an example of the line naming seven counts and not the other homes; the
  count of the other homes is added, since each row of the mapping is a replacement the reader may
  need to notice, `argument@show-redacts-and-ends-at-a-message@arg-59`.

### The redaction

`thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde`,
`thread@show-redacts-and-ends-at-a-message@user-and-host-names`,
`thread@show-redacts-and-ends-at-a-message@email-addresses-replaced`,
`thread@show-redacts-and-ends-at-a-message@paths-outside-the-project`,
`thread@show-redacts-and-ends-at-a-message@redaction-module`.

- The rules are the rows of "Mapping tables", applied in that order, so that no row rewrites a
  placeholder an earlier row wrote, and each replacement is counted under the row that made it,
  `argument@show-redacts-and-ends-at-a-message@arg-52`. The order:
  - the project roots first, so a root under the home directory is written `<project>` and not
    `~`;
  - the opt-in rule on paths outside the project second, read on the raw path, after the plain
    form of row 1 and before its encoded form: every path still there after the plain roots is
    outside the project, since they have written each path under a root `<project>`, which no
    longer opens a path; a path under the home directory and another user's home are written
    `<outside the project>` whole, before rows 3 and 4 could write their `~` or `<home>` in it, and
    so is a path into the transcript directory, `projects/<encoded root>/...`, before the encoded
    root could write `<project>` in it;
  - the home directory, then the other homes, then the user name;
  - the e-mail addresses, then the owner's terms, then the hostname: the hostname, a short word,
    inside an address's domain or inside a term would cut either before its own row matched it,
    and an address that holds a term is written `<email>` whole; a term inside a path does not
    break a prefix match of an earlier row.
- **A prefix match is bounded.** A home directory, a project root or another user's home matches
  only where the character before it cannot continue a path segment, one that is not an ASCII
  letter, an ASCII digit, `-`, `_` or `.`, plain and encoded alike, so `/mnt/backup/home/alice` is
  no home `/home/alice` and `--root` holds no encoded home `-root`, while `PATH=/home/bob/bin` and
  `--dir=/home/bob/x` are matched; and only where the character after it is `/`, `\`, the end of
  the text, or a character that cannot continue a path segment, so a home `/home/alice` does not
  rewrite `/home/alicex/x`, nor a root `.../proj` the path `.../proj-old/`. The encoded forms
  likewise after the match: an encoded root or home matches where the character after it is the
  end of the text or no ASCII letter or digit, `-` included, the encoded home then written `~` and
  the `-` after it kept, as `~-dev-other` for `-home-alice-dev-other`,
  `argument@show-redacts-and-ends-at-a-message@arg-54`.
- **The home directory and the project root** are each matched as written and canonicalised, with
  symbolic links resolved, so a home reached through a link is matched (P1); on Windows the
  canonical form's verbatim prefix `\\?\` is dropped, since the transcript writes `C:\...`, per
  `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`. Each is matched in its
  plain form and in its encoded form. The project roots are the root the caller hands `transcript`,
  and from a linked worktree also the main checkout's root, as Names defines them, under
  `--all-projects` too.
- **The other homes**: a path that opens `/home/<x>/`, `/Users/<x>/` or `C:\Users\<x>\`,
  `<x>` one segment, is written `<home>` followed by the separator, since another user's home names
  that user as the home directory names this one.
- **The user name** is replaced only as a whole path segment, after `/` or `\`, and before `/`,
  `\`, the end of the text or a character that cannot continue a path segment, as `/tmp/<user>/`
  or a final `/tmp/<user>`, never as a word of prose: a user name is often a common word, and the
  owner's words stay verbatim. The local user name is read from `USER`, `USERNAME` on Windows, and else from
  the last component of the home directory.
- **The hostname** is replaced as a whole word, case-sensitive, a word bounded by the start or the
  end of the text or by a character that is not an ASCII letter or digit: `_` and `.` bound it. The
  discussion measured the hostname inside a file name, `compile_..._<host>.log`, where a word
  boundary that counts `_` as part of a word would miss it. Both the full name and its first label,
  the part before its first `.`, are replaced, the full name first; where the name holds no `.`,
  the two are one. The hostname is read through the crate `gethostname`, a new dependency of
  `transcript`: the standard library reads no hostname, and the workspace forbids `unsafe` code,
  which a direct call to the system would need,
  `argument@show-redacts-and-ends-at-a-message@arg-55`. A test asserts that the hostname, as the
  function reads it, is replaced.
- **An e-mail address** is a string shaped `<local>@<domain>.<tld>`, its local part and its domain
  written with the letters and digits of any script. A match inside a token, a run
  of characters with no whitespace, that holds a second `@` is not an address: the checker's
  references such as `path@agent-skills@CLAUDE.md` are shaped like an address and hold two. A
  reference with one `@` holds no `.` after it, as `skill@knowledge-architect-design`, so it never
  matches (P2). Every address is replaced, the public ones included: telling a public address from a
  private one is a knowledge the tool does not have, and replacing it costs nothing.
- **The owner's terms** are matched literally, case-insensitive with Unicode case folding: each
  term is escaped and matched by the crate `regex`, which `transcript` already holds, with its
  case-insensitive flag, `argument@show-redacts-and-ends-at-a-message@arg-56`.
- **Paths outside the project**, under the opt-in alone, read on the raw text after the plain form
  of row 1 and before its encoded form: a path
  opens at a `/`, a `~/` or a drive `<letter>:\`, at the start of a token or after a quote, a
  backtick or an opening bracket, and ends at whitespace, a quote, a backtick or a bracket. Such a
  string is a path only where it holds at least two path components, `~` counting as one and a
  drive `<letter>:` as none, as `/a/b`, `~/a` or `C:\a\b`: a slash command the owner types, such as
  `/clear`, and a lone `/` are no paths, and print unchanged. An encoded form inside such a path is part of it; an encoded home that stands in no
  path is left to row 3. This bound is D1, which the owner agreed to,
  `argument@show-redacts-and-ends-at-a-message@arg-53`. A path holding a space is cut at the space
  and its tail is printed: the session's read catches it, per
  `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading`. Under the opt-in, the
  path a cut notice of the header names, which the reviewer reads to find a cut text whole, is
  written `<outside the project>` too: a cost the opt-in takes, which rewrites one sentence of
  `design@transcript@cut-text-reported`.
- **SHAs and tokens are not replaced.** A commit SHA stays as it is, and so does any token or
  credential: the session's whole read keeps that part.
- **Where the code goes**: `path@transcript@src/redact.rs`, a module of `transcript`, a side
  domain that `skill@knowledge-architect-component-creation@component-criteria` admits; `show`
  calls it at each print site. The reading of the user-level file goes there too: its location is
  part of the redaction while `redact.toml` is the only user-level file the product has, and a
  second user-level file reopens where the location lives, then a decision of the root,
  `argument@show-redacts-and-ends-at-a-message@arg-58`.

### The configuration file

`thread@show-redacts-and-ends-at-a-message@local-redaction-config`.

- The file is `$XDG_CONFIG_HOME/knowledge-architect/redact.toml`, where `XDG_CONFIG_HOME` is set to
  an absolute path, else `~/.config/knowledge-architect/redact.toml` under the home directory, on Linux and
  macOS; `%APPDATA%\knowledge-architect\redact.toml` on Windows, where `APPDATA` unset or empty is a
  refusal with exit 2 naming it, as an unset home directory is. It is never in a project, and it is
  read only under `--redact`, before anything is printed. `path@cli@README.md` documents where it
  sits on each system, and its keys.
- Its keys, both optional:

  ```toml
  # an illustration of the shape
  terms = ["<term>", "<term>"]      # literal, case-insensitive, each occurrence -> <redacted>
  paths-outside-project = true      # the opt-in: every path outside the project -> <outside the project>
  ```

- A missing file is no error: no terms, and the opt-in off.
- A key the binary does not know is skipped, and `show --redact` prints a header line, before the
  request to report what the header does not recognise, that names the key and says this version
  of the binary ignores it; the run goes on. A user-level file is read by the pinned binaries of
  every project on the machine, per `design@agent-skills@pinned-binary-runs-inside-the-project`, and
  each target project moves to a new version when it chooses, per
  `goal@every-target-project-can-adopt-it`: a refusal would make a key the owner writes for a newer
  binary stop `--redact` in every project pinned to an older one, while the header line tells the
  reader which redaction the older binary did not apply,
  `argument@show-redacts-and-ends-at-a-message@arg-50`.
- A file that is no valid TOML, a key whose value has the wrong type, and a term that is empty or
  holds whitespace alone, are each refused with exit 2, the message naming the problem: such a term
  would match at every position or every space.
- The key is `paths-outside-project`, not the thread's id, which a backticked key would collide
  with, per `design@check@backticked-bare-id`.
- Every test of `--redact` sets `HOME` and `XDG_CONFIG_HOME`, and `APPDATA` on Windows, to
  directories of its own, so no test reads the machine's file or home (P7).

### `--to` and `--to-line`

`thread@show-redacts-and-ends-at-a-message@show-ends-at-a-message`.

- `--to TEXT` ends the output after the first line the owner typed, after the first line printed,
  whose raw text, before any redaction, holds TEXT, matched as `--from` matches its text.
  `--to-line N` ends it after the last kept line numbered N or below. The two exclude each other, as
  `--from` and `--from-line` do, at three sites: the declaration's `conflicts_with`, the type
  `ShowTo`, and `cli::run`, which refuses a value built without clap that holds both, with
  "`--to` and `--to-line` exclude each other", per `design@cli@command-parsing-home`.
- Either combines with `--from` or `--from-line`, and with every other option of `show`.
- An end that reaches no line, a TEXT no line the owner typed after the first line printed holds,
  or an N below the first line printed, prints the header and a message, in the form of the
  start's `no-line` refusal and under the same `{"result": "no-line", ...}` in `--json`, and exits
  with code 1. The message opens "`--to` reaches no line" or "`--to-line` reaches no line", then
  says what it looked for as the start's message does; an illustration of the shape:
  `--to reaches no line: no line the owner typed in <handle> after the first line printed contains "<words>"`.
- The end bounds the session's own lines. Under `--subagents`, each attached subagent's file is
  printed after them as it is today: `--from` does not apply to a subagent's lines either, whose
  lines are numbered in their own file.
- The reply to round 3 says `--to` ends at "the first line you typed after the start"; the draft the
  record search read said "at or after the start". This spec takes the reply to round 3: the
  first line printed is excluded, so `--from "<words>" --to "<words>"` with the same words does not
  end at the start.

### The six values classed

`thread@show-redacts-and-ends-at-a-message@unrecognised-values-classed`.

- `agent-name`, `custom-title`, `data-flow-records` and `derived-from` join
  `KNOWN_METADATA_TYPES`, ignored on purpose; `plan_mode_exit` and `pdf_reference` join
  `KNOWN_ATTACHMENT_TYPES`, ignored on purpose.
- Each is measured with `cargo x transcript-kinds` over every project's files before it is classed,
  and carries that measurement in a comment beside it: its keys and its versions. The four
  metadata types carry no `version` field, which `cargo x transcript-kinds` prints as
  "versions none", so their comments say that they carry none. The keys the
  round-1 measurement found: `agent-name` holds `agentName` and `sessionId`; `custom-title`
  `customTitle` and `sessionId`; `data-flow-records` a list `records` of ids, tool names and flags,
  with no message text; `derived-from` a list `sessions` naming the session a `/clear` derived from;
  the two attachment types render as a system reminder the harness adds, one on leaving plan mode,
  one naming a PDF the owner attached, neither carrying the owner's words, which sit on the owner's
  own line.
- Each gets a test over a fixture: a run over it names none of the six in its header. Each is also
  added to the hand-written lists of `every_known_value_is_surveyed_without_a_note`.

### The moves

`thread@show-redacts-and-ends-at-a-message@reader-split` and
`thread@show-redacts-and-ends-at-a-message@transcript-tests-file`.

- **The tests.** The transcript tests of `path@testing@tests/binary.rs`, as "What the work is" bounds
  them, move to `path@testing@tests/transcript.rs`, which includes
  `path@testing@tests/support/mod.rs` and `path@testing@tests/links/mod.rs` as
  `path@testing@tests/binary.rs` does. A helper both files use, `run_with_env` among them, goes to
  the support module or is copied, as the implementer judges; the test helper `transcript_dir`,
  which the section alone calls, moves with it. The new tests of the work go in the new file.
- **The reader.** The known sets, and `Inventory` with its survey and what only they use, move from
  `path@transcript@src/reader.rs` to `path@transcript@src/inventory.rs`, a module of the crate's
  root; the unit tests of `path@transcript@src/reader.rs` move to a file of their own, at a path that
  both the library and xtask's `#[path]` include resolve. `path@xtask@src/main.rs` gains the
  `#[path]` include of `path@transcript@src/inventory.rs`. Which other constants move is the
  implementer's: a constant the labelling alone reads may stay. `KNOWN_ORIGIN_KINDS`, read by the
  survey and by the labelling, moves with the known sets and is imported by the labelling, or stays
  with the labelling and is imported by the survey, as the implementer judges.

### The installed planning skill

`thread@show-redacts-and-ends-at-a-message@show-ends-at-a-message`,
`thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading`,
`thread@show-redacts-and-ends-at-a-message@agent-reports-relayed`.

- The committed transcript of a session is the output of one command, an illustration of the shape:

  ```text
  {{command}} transcript show <session> --from "<opening words>" --to "<words of the owner's word on the checkpoint>" --redact
  ```

  The sentence that says to cut the last session's output by hand is removed.
- The skill says to choose for `--to` words that occur only in the owner's message on the last
  checkpoint, since `--to` ends at the first line the owner typed that holds them, or to use
  `--to-line` with the number `search` prints (P5). It gives no instruction to check the last line
  printed: that would answer a predicted lapse with no evidence from real use, against
  `design@agent-skills@behaviour-additions-need-real-use`, where the sentence on the words states a
  fact the tool fixes, `argument@show-redacts-and-ends-at-a-message@arg-57`.
- The removal step keeps the session's whole read, for credentials, tokens, the pasted material the
  owner marks, and anything the option missed; it names what `--redact` removes, so the read is
  known to cover what the option does not (P4).
- The skill keeps extracting without `--full`: a report of an agent that a plan item uses reaches
  the discussion through the session's message that relays it, which `show` never cuts.

### Records, at the harvest

`thread@show-redacts-and-ends-at-a-message@agent-reports-relayed` and
`thread@show-redacts-and-ends-at-a-message@redaction-module`: the decision that a discussion's
record of an agent's report is the session's relaying message lands in
`design@agent-skills@agent-reports-relayed`, and the redaction as a side domain of the crate in
`design@knowledge-architect@transcript-crate`, per "Harvest".

## Mapping tables

**What `--redact` replaces**, over every string `show` prints, in this order. `<home dir>` is the
home directory, `<root>` each project root, `<user>` the local user name, `<hostname>` the
hostname; "encoded" is the encoded form.

| # | input | placeholder | counted as |
| --- | --- | --- | --- |
| 1 | each project root, as written and canonicalised, plain and encoded, the main checkout's root from a linked worktree included, each bounded as "The redaction" says | `<project>` | project |
| 2 | under `paths-outside-project = true` alone: every absolute path, or path starting `~/`, of at least two path components, still in the raw text after the plain form of row 1, and read before its encoded form, system paths and other homes included | `<outside the project>` | outside the project |
| 3 | the home directory, as written and canonicalised, plain; encoded; each bounded as "The redaction" says | `~` | home |
| 4 | another user's home: `/home/<x>/`, `/Users/<x>/`, `C:\Users\<x>\`, bounded before as "The redaction" says | `<home>/`, `<home>\` | other homes |
| 5 | the local user name as a whole path segment, a final one included | `<user>` | user |
| 6 | an e-mail address, its letters and digits of any script, unless its token holds a second `@` | `<email>` | email |
| 7 | each configured term, literal, case-insensitive with Unicode case folding | `<redacted>` | terms |
| 8 | the hostname, its full name and its first label, a whole word, case-sensitive | `<host>` | host |

Every other character is printed as it is. No row rewrites a placeholder an earlier row wrote.

**What `--to` and `--to-line` map to an end**, over the kept lines of the session from the first
line printed:

| option | the last line printed | when none is |
| --- | --- | --- |
| `--to TEXT` | the first line the owner typed, after the first line printed, whose raw text holds TEXT | header, `no-line` message, exit 1 |
| `--to-line N` | the last kept line numbered N or below | header, `no-line` message, exit 1 |
| neither | the session's last kept line, as today | as today |

**The six values**, each to its class:

| value | known set | class |
| --- | --- | --- |
| top-level type `agent-name` | `KNOWN_METADATA_TYPES` | ignored on purpose |
| top-level type `custom-title` | `KNOWN_METADATA_TYPES` | ignored on purpose |
| top-level type `data-flow-records` | `KNOWN_METADATA_TYPES` | ignored on purpose |
| top-level type `derived-from` | `KNOWN_METADATA_TYPES` | ignored on purpose |
| `attachment.type` `plan_mode_exit` | `KNOWN_ATTACHMENT_TYPES` | ignored on purpose |
| `attachment.type` `pdf_reference` | `KNOWN_ATTACHMENT_TYPES` | ignored on purpose |

## Losing alternatives

Under the thread each lost to:

- `thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`: `--redact` on all three
  verbs, since only `show`'s output is committed; the name `--anonymize`, since the output still
  names the owner; the counts as a header line, as the reply to round 3 had them, since the header
  ends with the request to report what it does not recognise and cannot count the entries printed
  after it.
- `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde`: `<path removed>` for a home
  path, as done by hand until now, since it drops which file was meant, which the transcript
  reviewer and a later reader need; `~<x>/` for another user's home, since it keeps the name `<x>`,
  which names that user as the home directory names this one.
- `thread@show-redacts-and-ends-at-a-message@user-and-host-names`: the user name replaced
  everywhere, since it is often a common word and the owner's words stay verbatim.
- `thread@show-redacts-and-ends-at-a-message@paths-outside-the-project`: the rule on by default,
  since it removes paths useful in most setups, such as `~/.claude/projects` and the directory of
  the retrospective files, which the workflow names; the rule opt-in under the home directory alone,
  since a path under `/opt/<employer>/` or `/mnt/work/` can be as private, and a rule half on is
  harder to predict.
- `thread@show-redacts-and-ends-at-a-message@local-redaction-config`: a repeated `--redact-term`
  argument, since the session that builds the command does not know the owner's terms; an
  environment variable, since a list in one string needs a separator and quoting rules; a
  project-level file kept out of git, since an ignored file does not reach a new worktree, measured
  by `git worktree add --detach` and a listing of the new worktree, and since it adds a fourth kind
  of local file; a key that an older binary skips in silence, since the owner would not know which
  redaction it did not apply; a key that a binary does not know refused with exit 2, the discussion's
  shape until the review of the spec, since it fails `goal@every-target-project-can-adopt-it` under
  one reading of the goal while the header line fails it under none.
- `thread@show-redacts-and-ends-at-a-message@branch-shas-kept-in-transcripts`: replacing the
  branch's SHAs, which the issue `an-option-anonymizes-what-transcript-prints` asked for,
  since a committed transcript is a quotation the checker never parses, telling a branch's SHA from
  any other hexadecimal string needs the repository and the range, and a transcript is no long-lived
  source of knowledge.
- `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading`: a short list of token
  shapes, since it reads as a coverage it does not give.
- `thread@show-redacts-and-ends-at-a-message@unrecognised-values-classed`: the two attachment types
  used as `injected`, the shape of the reply to round 1, withdrawn by the correction after round 3,
  since the reader ignores on purpose every attachment type that renders a system reminder.
- `thread@show-redacts-and-ends-at-a-message@transcript-tests-file`: the whole split of
  `path@testing@tests/binary.rs` by command, since it reads every other command's tests, which this
  work does not touch.
- `thread@show-redacts-and-ends-at-a-message@agent-reports-relayed`: `--full` for the committed
  extraction, since it prints every injected skill whole.
- `thread@show-redacts-and-ends-at-a-message@redaction-module`: a crate of its own for the
  redaction, since part of its rule is the harness's own format, the encoded form, so it does not
  change apart from the reader, and it takes no decision outside what a printed transcript holds;
  the redaction inside
  `path@transcript@src/output.rs`, since that module stays a copy of the writer.

## Readings

- **The harness's encoded form of a path**: the directory name Claude Code gives a project under its
  `projects` directory, each character that is not an ASCII letter or digit written `-`, read from
  the directory names on the owner's machine in round 1. The harness's documentation, as
  `design@transcript@transcript-directory-resolution` quotes it, states the same rule, "your working
  directory path with non-alphanumeric characters replaced by `-`", truncated at 200 characters
  with an undocumented hash and overridden by `CLAUDE_CODE_PROJECT_DIR_NAME`. What the two
  exceptions do to the encoded rows:
  - a name the harness truncates: the encoded root, longer than the name, matches no part of it;
    whether the encoded home, at the name's start, still matches depends on which characters the
    truncation keeps, which the documentation does not say;
  - a name the variable overrides: neither encoded row matches it.

  In both cases the plain rows still apply to every path the transcript writes in full, and the
  cost is that such a directory name prints as the harness wrote it, which the session's read
  catches. The harness documents its transcript format as internal, per
  `design@transcript@transcript-format-tolerated-and-reported`. Recorded at the harvest in the head
  that takes the slug of `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde`, which cites `design@transcript@transcript-directory-resolution` for the
  documented rule, with the measurement.
- **The XDG Base Directory specification**: `XDG_CONFIG_HOME` names the base directory of user
  configuration files, and where it is unset or empty, `$HOME/.config` is used; a relative value is
  invalid and ignored. Recorded at the harvest in
  `path@transcript@docs/grounding/xdg-base-directory.md`, which
  `design@transcript@user-level-redaction-file` cites.

## Premortem

Assume the work shipped and failed. Causes, from the reply to round 3:

| # | cause | thread stressed | verdict |
| --- | --- | --- | --- |
| P1 | a home path in a form the prefix match misses: the home directory reached through a symbolic link, or a Windows path with doubled backslashes in `--json` | `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde` | converted into clauses: each root matched as written and canonicalised; values redacted before JSON serialisation. Becomes AC1 |
| P2 | the e-mail pattern rewrites references or other strings that are no address | `thread@show-redacts-and-ends-at-a-message@email-addresses-replaced` | converted into the second-`@` clause; a claim of step 5, tested over a fixture holding `path@agent-skills@CLAUDE.md` |
| P3 | a hostname that is a common word rewrites the owner's words | `thread@show-redacts-and-ends-at-a-message@user-and-host-names` | converted into the counts line; named as a cause for the harvest to judge as a tripwire |
| P4 | a session trusts `--redact`, skips its read, and a token leaks | `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading` | converted into a clause of the skill, which keeps the read and names it as covering what the option does not; named as a cause for the harvest to judge as a tripwire |
| P5 | `--to` matches an earlier message and drops the owner's word on the checkpoint | `thread@show-redacts-and-ends-at-a-message@show-ends-at-a-message` | converted into a clause of the skill stating a fact the tool fixes: words that occur only in that message, or `--to-line` |
| P6 | a print site added later bypasses the redaction | `thread@show-redacts-and-ends-at-a-message@redaction-module` | a claim of step 5: the whole-output test with a home directory of its own |
| P7 | a test reads the machine's `redact.toml` and depends on it | `thread@show-redacts-and-ends-at-a-message@local-redaction-config` | a claim of step 5: every test sets `HOME` and `XDG_CONFIG_HOME` |

## Acceptance criteria

### AC1: the redacted extraction of this spec's discussion holds neither the home directory, its encoded form, the machine's hostname nor an e-mail address `##redacted-extraction-matches-the-hand-cleaning`

- Guards: `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde`, the decision that
  replacing known prefixes, in the forms of row 1 and row 3, is enough.
- Judged by: step 5, once `--redact` and `--to` are built, on the owner's machine.
- Premise and its guard: the discussion's session file is still on the owner's machine at step 5.
  Where `cargo klarch transcript list --containing "I want to add an option"` names no session, AC1
  is reported as not judged, with that reason, in each place it is reported.
- Observable: the output of
  `cargo klarch transcript show <session> --from "I want to add an option" --to "q1 q2 q3 defaults" --redact`,
  `<session>` the session `cargo klarch transcript list --containing "I want to add an option"`
  names, holds the home directory, its encoded form, the machine's hostname or an e-mail address.
  The criterion fires if any one is there, and on nothing else.
- Also reported, never a firing: the output's lines compared with `transcripts/1.txt`, which was
  cleaned by hand with the same placeholders, each difference listed. Differences are expected:
  the counts line, the placeholders `<home>` and `<outside the project>`, the user name as a path
  segment and the owner's terms where the hand cleaning and the owner's `redact.toml` differ, the
  lines the hand cleaning missed, and the header's lines on unrecognised values, which step 3
  removes.
- Reported: in the message of the commit of step 5 that runs it, and again in the message of the
  commit that deletes this spec, each time under the title "AC1".

## Implementation sequence

Each step is one or more commits; the claims of each are tested, and each test shown to fail against
a wrong implementation with `cargo x mutate`, per `skill@knowledge-architect-development`.

1. **The transcript tests move to their own file.** Move-only: the move lands in commits that hold
   the move alone, per `skill@knowledge-architect-planning@cutting-steps-and-slices`; the re-points
   and the note below land in a commit of the step apart from them. Builds
   `path@testing@tests/transcript.rs`, holding the tests "What the work is" bounds and the helpers
   only they use, the test helper `transcript_dir` among them; a helper both files use goes to
   `path@testing@tests/support/mod.rs` or is copied. In the commit apart: re-points each prose site
   naming `path@testing@tests/binary.rs` for those tests, `path@transcript@CLAUDE.md` and the line of
   `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed` naming `transcript_case`;
   notes in `issue@testing@binary-rs-is-past-one-read` this instance and that the issue stays open
   for the other commands. Claims: the count of `#[test]` functions over the two files equals the
   count in `path@testing@tests/binary.rs` before the move; `cargo test -p knowledge-architect-testing`
   passes; the diff of the move's commits adds exactly the lines it removes, but the module lines
   and the helpers it copies. Fails alone on: a test of the transcript section not found in the new
   file.
2. **`reader.rs` split.** Move-only, as step 1: the move in commits that hold it alone, the
   re-points in a commit of the step apart from them. Builds `path@transcript@src/inventory.rs`,
   with the known sets and `Inventory` with its survey, `KNOWN_ORIGIN_KINDS` placed as "Decided
   design", "The moves", says; the unit tests in a file of their own; the include in
   `path@xtask@src/main.rs`, and, where an item it imports moves, the import of
   `path@transcript@src/kinds.rs` and of `path@xtask@src/transcript_kinds.rs`. In the commit apart:
   re-points what names the moved items' file: the comments of the crate's own sources,
   `path@transcript@src/kinds.rs` included; the comment above the includes in
   `path@xtask@src/main.rs`, which names `crate::reader`; the sentence of `skill@klarch-development`
   that names the files xtask compiles with `#[path]`, this repository's own skill, edited in place;
   and `design@knowledge-architect@internals-included-not-exported`, whose text step 8 judges. Claims:
   `cargo test -p knowledge-architect-transcript`, `cargo test -p xtask` and
   `cargo x transcript-kinds` build and pass; the last, run before and after the move with
   `CLAUDE_CONFIG_DIR` set to a scratch directory holding a copy of a fixed set of transcript files,
   prints the same rows both times; the test count is unchanged; the diff of the move's commits adds
   exactly the lines it removes, but the module lines and the imports. Fails alone on: xtask not
   building.
3. **The six values classed.** Measured first with `cargo x transcript-kinds`; each value added to
   its known set in `path@transcript@src/inventory.rs` with its measurement in a comment, the four
   metadata types' comments saying they carry no `version`, and a fixture under
   `path@testing@tests/transcripts/` per value; each value added to the hand-written lists of
   `every_known_value_is_surveyed_without_a_note`. Claims: a run of `show` and of `list` over each
   fixture names none of the six in its header, shown to fail with each value removed from its set;
   `every_known_value_is_surveyed_without_a_note` passes with the six in its lists, and fails with
   one removed from its set. Fails alone on: a header still naming a value.
4. **`--to` and `--to-line`.** Builds `ShowTo`, `ShowOptions::to`, `TranscriptShowArgs::to` and
   `to_line`, their conversion, the refusal of both in `cli::run` beside the refusal of both starts,
   the end in `show`; updates the struct literals of `TranscriptShowArgs` in the tests, the
   documentation of `transcript` in `path@transcript@src/command.rs` (its paragraph on the exit-1
   cases of `show`), and `path@cli@README.md`: its listing, its section on `transcript`, and the
   exit-1 row of its table "Exit codes". Claims, each a test in
   `path@testing@tests/transcript.rs` but the one of `cli::run`, which goes beside
   `run_refuses_a_transcript_show_value_with_both_starts`:
   `--to TEXT` ends after the first line the owner typed after the first line printed that holds
   TEXT, and a line of another label holding TEXT does not end it; `--to-line N` ends after the last
   kept line numbered N or below; the two together are refused with exit 2 while parsing, and
   `cli::run` refuses a value holding both; an end that reaches no line prints the header and the
   `no-line` message naming `--to` or `--to-line`, and exits 1; `--from` and `--to` with the same
   words end at the next such line, not at the start; under `--subagents`, the subagents' lines are
   printed after the session's end as before. Fails alone on: an end one line early or late.
5. **`--redact` and its configuration.** Builds `path@transcript@src/redact.rs`, the
   configuration file's reading, `ShowOptions::redact`, `TranscriptShowArgs::redact`, the calls at
   each print site of `show`, the counts line, the dependencies `toml` and `gethostname`; updates
   the documentation of `transcript` in `path@transcript@src/command.rs` (its `# Errors` list, with
   the refusals of `--redact`), the crate documentation of `path@transcript@src/lib.rs` (the line
   naming what the crate reads, which gains `redact.toml`), and `path@cli@README.md`: the option,
   where `redact.toml` sits on each system, and its keys. The fixtures are written inline with
   `transcript_config` and `transcript_line`, which write any text; the fixture directories of
   `transcript_case` replace `{{root}}` alone. Claims, each with its test; every test sets `HOME`,
   `XDG_CONFIG_HOME` and on Windows `APPDATA` to `klarch-` guard directories of its own:
   - each row of the mapping, over a fixture holding its input, prints its placeholder and counts
     it, each row shown to fail when removed; rows 1 and 3 also through a home directory and a root
     reached by a symbolic link, made by `link_dir` of `path@testing@tests/links/mod.rs`, and in
     their encoded form;
   - a root under the home directory prints `<project>`, not `~` (the order of rows 1 and 3);
   - a home `/home/<a>` does not rewrite `/home/<a>x/`, in the plain and the encoded forms, nor a
     root its sibling `<root>-old/` in the plain form; in the encoded form a sibling `<root>-old`
     and a child `<root>/old` are one string, since the encoding writes `/` and `-` alike, so the
     bound, which lets a `-` end an encoded match, writes `<project>-old` for both, a loss of the
     harness's encoding that no bound can undo;
   - from a linked worktree, the main checkout's root prints `<project>`, with and without
     `--all-projects`;
   - `path@agent-skills@CLAUDE.md` and `skill@knowledge-architect-design` in a fixture's text are
     printed unchanged, and an address beside them is replaced (P2);
   - the user name in prose is printed unchanged, and as a path segment is replaced;
   - the hostname after `_` and before `.` is replaced, and inside a longer word is not; a full
     name and its first label are each replaced;
   - a term matches case-insensitively, a non-ASCII term included, and no term rewrites a
     placeholder;
   - without the opt-in, `/usr/bin/grep` is printed unchanged; with it, it prints
     `<outside the project>`, so do a path under the home directory and another user's home, each
     counted under "outside the project" alone, while `/clear` and a lone `/` print unchanged and a
     path under `<project>` is unchanged;
   - `--from TEXT` and `--to TEXT` find a line by words that the redaction replaces;
   - a missing file reads as no terms and no opt-in; an unknown key prints the header line naming
     it, before the request to report, and the run goes on; a file that is no TOML, a key of the
     wrong type, an empty term and a term of whitespace alone each exit 2 naming the problem, with
     nothing on stdout; `HOME` unset and empty each exit 2 naming it;
   - without `--redact`, the output of `show` over a fixture is byte for byte what it was before
     the step;
   - the whole output of `show --redact --subagents` over a fixture whose header, lines and
     subagent names all hold the fake home directory, and whose session file name holds it in the
     text output, in text and in `--json`, holds that directory nowhere (P6); in `--json`, a Windows
     home path with escaped backslashes is replaced (P1);
   - the counts line is the last line under `--redact`, after the entries and after a `no-line`
     message, its counts zero over a fixture with nothing to replace; under `--json` it is the last
     object, one key per row; over a fixture with an unrecognised value, the header still ends with
     the request to report it.

   Judges AC1, on the owner's machine, and reports it in the step's commit message. Fails alone on:
   a fake home directory found in the whole-output test.
6. **The installed planning skill.** Edits the source
   `path@agent-skills@content/skills/planning/SKILL.md`, section "What a spec holds", as "Decided
   design", "The installed planning skill", says, under
   `skill@knowledge-architect-agent-configuration` and `path@agent-skills@CLAUDE.md`, "Editing an
   installed skill or agent"; then `cargo klarch install-agent-skills`. Claims: the skill's
   extraction is one command holding `--to` and `--redact`; no sentence of the skill says to cut the
   output by hand, nor to check the last line printed; the removal step names what `--redact`
   removes and keeps the whole read; `cargo klarch check` passes, the installed copy matching its
   source. Fails alone on: the installed copy differing from its source.
7. **The changelog entries**, in a commit of their own, for what steps 4 to 6 built, each in the
   `Next release` section of its crate, per `design@knowledge-architect@changelog-entries`, then
   `cargo klarch index`:
   - `path@transcript@CHANGELOG.md`: Migration, major: `ShowOptions` gains the public fields `to` and
     `redact`, so a program that builds it by a literal adds them, `None` and `false` for the run it
     made before; New features, minor: `ShowTo`, the end of `show`, and the redaction.
   - `path@cli@CHANGELOG.md`: Migration, major: `cli::TranscriptShowArgs` gains the public fields
     `to`, `to_line` and `redact`; New features, minor: `transcript show --to`, `--to-line` and
     `--redact`, with its user-level file `redact.toml`.
   - `path@agent-skills@CHANGELOG.md`: Workflow, patch: the planning skill extracts a committed
     transcript with `--to` and `--redact` in one command, cuts nothing by hand, and keeps the read
     for what the option does not remove.

   The categories and classes above are this spec's reading of the three decisions; the review
   before the merge judges them. Claim: `cargo klarch check` passes on each changelog's shape.
8. **The touched heads brought to the rules.** Dispatch
   `agent@knowledge-architect-design-record-auditor` as a drafter over the list of "What is already
   decided", "The heads the work touches without rewriting their decision", as
   `skill@knowledge-architect-planning@cutting-steps-and-slices` says: one group, so no calibration
   sample. Verify each draft against the head's text, and bring each non-conformant head to
   `primer@design-heads` and `skill@knowledge-architect-decision-recording@head-shape`; an edit that
   writes new argument goes to `skill@knowledge-architect-design`, and one that would relax a
   ranking the head attributes to the owner goes to the owner as one proposal, both before this
   step's commit. Each head this step splits, renames or retitles is judged alone by the auditor
   briefed to check. The design home of `transcript`, `register@transcript@design`, holds one
   subject, "The transcripts", which the harvest writes the redaction's heads into: this step judges
   it by the record side of `skill@knowledge-architect-planning@cutting-steps-and-slices`, its
   notices and the parts that change apart, and splits it by the subject standard where that
   section says so. Where
   `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` is
   decided and lands on the main branch before this step, the step applies the rule as it then
   stands. Fails alone on: a draft the step does not route.
9. **The harvest**, per "Harvest", under `skill@knowledge-architect-decision-recording`, then the
   premortem's P3 and P4 judged as tripwires.

## Order rationale

- 1 before 2: both are moves with no behaviour change, and the binary's tests of steps 3 to 5 go in
  the file 1 creates.
- 2 before 3: the classing writes into the known sets, which 2 moves, so the move holds no other
  change.
- 3 before 4: 3 changes the reader alone, and 4 the command; each fails apart.
- 4 before 5: AC1 in step 5 runs `--to`, and the extraction of step 6 needs both.
- 5 before 6: the skill names an option that exists.
- 6 before 7: step 7 writes the entries of what steps 4 to 6 built, once all of it exists, and
  checks their shape once.
- 7 before 8: 8 reads the heads once the code they describe is written.
- 8 before 9: the harvest writes into heads that already conform.

## Defaults awaiting the owner

- **D1**, on `thread@show-redacts-and-ends-at-a-message@paths-outside-the-project`, ruled: the
  owner agreed to the default after the review of the spec, a ruling that no committed transcript
  holds, so this attribution is its record. The opt-in rule writes `<outside the project>` only
  for a path of at least two path components, so a slash command the owner types, such as `/clear`, and a lone `/` print unchanged,
  `argument@show-redacts-and-ends-at-a-message@arg-53`. It narrows the owner's round-3 agreement to
  the default shape of the reply to round 2, the opt-in over every absolute or `~` path outside the
  project; the rival is that shape as it stands, which rewrites the owner's slash commands, words
  the owner typed. Built as written in "Decided design".
- **D2**, on `thread@show-redacts-and-ends-at-a-message@local-redaction-config`, ruled: the owner
  accepted the default as built after the review before the merge, a ruling that no committed
  transcript holds, so this attribution is its record. A key of `redact.toml` the binary does not
  know is skipped and named by a header line, and the run goes on,
  `argument@show-redacts-and-ends-at-a-message@arg-50`. The rival is the shape of the checkpoint
  table the owner accepted in round 4, an unknown key refused with exit 2, which the review of the
  spec reversed. The head `design@transcript@unknown-redaction-key-skipped-and-named` stands on
  its argument, a reading of `goal@every-target-project-can-adopt-it` under which the refusal fails
  the goal and the header line fails it under none; the owner's word approved it. Built as written
  in "Decided design".
- **D3**, on `thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`, ruled: the
  owner accepted the default as built after the review before the merge, a ruling that no
  committed transcript holds, so this attribution is its record. The counts are the output's last
  line, `argument@show-redacts-and-ends-at-a-message@arg-49`. The rival is the shape of the
  checkpoint table the owner accepted in round 4, a header line of counts. The head
  `design@transcript@redaction-counted-last` stands on its argument, that a header line cannot
  count the entries printed after it and would displace the request to report, which ends the
  header; the owner's word approved it. Built as written in "Decided design".
- **D4**, on `thread@show-redacts-and-ends-at-a-message@local-redaction-config` and
  `thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`, ruled: the owner accepted
  the default after the transcript review before the merge, a ruling that no committed transcript
  holds, so this attribution is its record. The texts that said no ruling of the owner bears on the
  unknown key's refusal or on the counts line,
  `argument@show-redacts-and-ends-at-a-message@arg-49`,
  `argument@show-redacts-and-ends-at-a-message@arg-50` and the opening of
  `thread@show-redacts-and-ends-at-a-message@local-redaction-config` and the message of the first review's repair commit, now
  say that the round-4 table stated both and that each went to the owner as D2 and D3.
- **D5**, on Q2 below, ruled: the owner kept Q2's default after the transcript review before the
  merge found its premise, that `show` reads one file, partly false, a ruling that no committed
  transcript holds, so this attribution is its record. The issue stays out of this work: the one
  output of `show` that its header's cut notices reach is the `no-session` refusal, printed only for
  a handle that names no session, and that output is never committed.

The questions the reply to round 3 put to the owner, ruled in round 4, where the owner took each
default:

- **Q1**, on `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`,
  bearing on step 8: the default, ruled: this branch follows
  `design@agent-skills@existing-heads-on-touch` as recorded, and brings the heads it touches to the
  rules before its harvest; the issue's discussion, which would reshape the rule, stays separate.
  The rival, that discussion first, delays this work behind an open design question.
- **Q2**, on `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out`: the
  default, ruled: left out. The ground the reply to round 3 gave, that `show` reads one file, holds
  once the handle resolves: `show` then prints the header of the session's file alone; to resolve
  the handle it reads every file of the project, and its `no-session` refusal prints the header of
  that whole index, so the issue reaches `show` on that refusal alone.
- **Q3**, on `issue@transcript@a-claude-p-prompt-asks-for-a-finding-in-every-header`: the default,
  ruled: left out; it fires only with `--all-projects`.

## Harvest

At the end of the work, in the commits that land it, before the review before the merge. Which
decision earns a head, and how the decisions are cut into heads, are decided by
`skill@knowledge-architect-decision-recording`; an item the entry tests exclude is named in the
harvest's commit with the test it fails.

| what is harvested | threads | home |
| --- | --- | --- |
| `--redact` on `show`, what it applies to, the counts line, the mapping and its order, the bounds of a prefix match, the second-`@` clause, the word boundary of the hostname, the Readings' encoded form | `thread@show-redacts-and-ends-at-a-message@show-redacts-private-data`, `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde`, `thread@show-redacts-and-ends-at-a-message@user-and-host-names`, `thread@show-redacts-and-ends-at-a-message@email-addresses-replaced`, `thread@show-redacts-and-ends-at-a-message@paths-outside-the-project` | new heads of `register@transcript@design`, each of the five threads of this row that earns one taking its slug; the head of `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde` holds the encoded form's reading and cites `design@transcript@transcript-directory-resolution` for it |
| the configuration file, its keys, its location by the XDG reading, an unknown key reported and skipped, the location's scope | `thread@show-redacts-and-ends-at-a-message@local-redaction-config` | a new head, `design@transcript@user-level-redaction-file`, whose slug names the decision where the thread's slug names its rival; the harvest's commit states the pair `#local-redaction-config` → `design@transcript@user-level-redaction-file` |
| the commit SHAs left as they are | `thread@show-redacts-and-ends-at-a-message@branch-shas-kept-in-transcripts` | a head of its own in `register@transcript@design`, taking the thread's slug, a decision about an absence: the option leaves SHAs |
| no pattern replaces tokens; the session's read stays | `thread@show-redacts-and-ends-at-a-message@secrets-left-to-the-reading` | the tool's half, the option replaces no token pattern, a head of its own in `register@transcript@design`, taking the thread's slug, a decision about an absence; the half that is the session's read in `design@agent-skills@transcript-removal-step`, rewritten, citing the transcript head |
| the losing alternatives | every thread above | each rival of "Losing alternatives" judged by the tests of `skill@knowledge-architect-decision-recording@losing-alternatives`, `--redact-term`, the environment variable, `--anonymize`, the key an older binary skips in silence, the refusal of an unknown key, a crate of its own and the project-level file among them; the harvest takes the reading of the first test in which its derivation sentence limits test 1 too, as the last instance of `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head` did, and says so in its commit; an entry for the project-level file states only what the worktree measurement refutes, an ignored file as the only home of the terms, since "Later consequences" names a project-level file as a possible next step |
| `--to` and `--to-line` | `thread@show-redacts-and-ends-at-a-message@show-ends-at-a-message` | `design@transcript@transcript-query-verbs` rewritten in place; `design@agent-skills@committed-transcript` rewritten, and split by its rivals, the end by `--to` in `design@agent-skills@transcript-ends-at-the-last-checkpoint` |
| the six values | `thread@show-redacts-and-ends-at-a-message@unrecognised-values-classed` | the comments beside the known sets, written by step 3; no head, since the existing heads govern the classing |
| a discussion's record of an agent's report | `thread@show-redacts-and-ends-at-a-message@agent-reports-relayed` | `design@agent-skills@agent-reports-relayed`, split from `design@agent-skills@committed-transcript` |
| the redaction a side domain of `transcript`, and the user-level file's location part of it | `thread@show-redacts-and-ends-at-a-message@redaction-module`, `thread@show-redacts-and-ends-at-a-message@local-redaction-config` | `design@knowledge-architect@transcript-crate` amended, reasoning over the purpose criterion and the reason-to-change criterion of `skill@knowledge-architect-component-creation@component-criteria`, and citing the losing "crate of its own"; the location's scope, part of the redaction while it is the only user-level file the product has |
| the moves | `thread@show-redacts-and-ends-at-a-message@reader-split`, `thread@show-redacts-and-ends-at-a-message@transcript-tests-file` | the commits of steps 1 and 2; no head, per `design@agent-skills@module-split-guidelines` |
| the sentence on the paths `transcript` prints | none: a consequence of `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde` | `design@knowledge-architect@printed-paths-with-slashes`, its one sentence |
| the sentence on the path of a cut notice | none: a consequence of `thread@show-redacts-and-ends-at-a-message@paths-outside-the-project` | `design@transcript@cut-text-reported`, its one sentence, with the cost the opt-in takes |
| P3 and P4 | the threads the premortem names | judged as tripwires by `skill@knowledge-architect-decision-recording@ruled-tripwires`, in `register@transcript@tripwire` and `register@agent-skills@tripwire`, or dropped with the condition they fail |
| AC1 | `thread@show-redacts-and-ends-at-a-message@home-paths-from-tilde` | reported in the commit of step 5 that runs it and in the commit that deletes this spec; judged as a cause by the standard if it recurs |

## Later consequences

- A project-level redaction file, if a term that matters to one project costs real over-redaction
  elsewhere: a later spec, which adds to `thread@show-redacts-and-ends-at-a-message@local-redaction-config`.
- `--redact` on `list` and `search`, if their output is ever committed.
- A second user-level file of the product: it reopens where the user-level location lives, then a
  decision of the root, per `thread@show-redacts-and-ends-at-a-message@local-redaction-config`.
- The split of `path@testing@tests/binary.rs` for the other commands:
  `issue@testing@binary-rs-is-past-one-read`.
- The reshaping of the rule on touched heads:
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`.
- `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out` and
  `issue@transcript@a-claude-p-prompt-asks-for-a-finding-in-every-header`, each at its own
  discussion.
