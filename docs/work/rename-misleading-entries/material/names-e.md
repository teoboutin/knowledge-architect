# Misleading identifiers: query, transcript, Git tools, harnesses, habits

Checkout: slot 1 at 47d2e4922. I read all **115 entries** whole: 87 design subjects (query 25, transcript 12, worktree-pool 18, git 13,
history 15, version-control 3, harnesses 1) and 28 habits.

| Judgement | Entries |
| --- | ---: |
| Misleads | 12 |
| Tells too little | 4 |
| Left alone | 99, of which 17 are listed as doubtful below |

I wrote my expectations from the identifiers before I read the entries (`expectations.md` beside this file). One limit: the listing had already shown me
the titles of 19 query subjects, so my reading of those names was not blind.

Every proposed identifier was reported free by `cargo klarch id`. Citations are counted with `git grep -oF '<citation>' | wc -l`, generated files included.
The judgement of what a name makes one believe is mine. Nobody else tried the names.

## Entries that need attention

The first 12 rows mislead, the most harmful first. The last 4 tell too little.

| Entry (full citation) | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | ---: |
| `design@worktree-pool@sessions-share-one-checkout` | All sessions work in the same checkout | The opposite. Each session has a worktree of its own, and they share the clone. The title says so. | `each-session-has-its-own-worktree` | 0 |
| `design@query@inventory-before-validation` | A register is listed before, or without, validating the record | The opposite. "No listing answers until the first three phases of the check pass." The rest is about what a listing shows. | `opening-a-register-lists-its-entries` | 1 |
| `design@transcript@show-redacts-private-data` | The output of `show` is safe to publish | Only `show --redact` redacts, and it "saves work and guarantees nothing". Names, tokens and IP addresses stay. | `redact-option-guarantees-nothing` | 4 |
| `design@query@query-depends-on-no-check` | A lookup works whether or not `check` passes | The crate Query does not depend on the crate Check. Lookups do refuse if the first three phases find anything. **The title misleads in the same way**, "Reading the record needs none of the checks". Perhaps "Query does not use the checker". | `query-builds-without-the-checker` | 2 |
| `design@history@reword-takes-each-message-from-a-file` | A file is the only way to give `reword` a message | A file, or `--replace` and `--filter`, which edit the present message and take their text from the command line. By the entry, 157 of 275 calls edited the old text with a script. | `reword-takes-a-file-a-filter-or-a-replacement` | 3 |
| `design@history@generated-files-regenerated-through-a-hook` | A Git hook writes the files again | No Git hook is involved. `cli` passes in a function, `TreeFixer`, and `move-commits` and `squash-scattered` call it for each new commit. | `a-merging-rewrite-writes-generated-files-again` | 5 |
| `design@history@rewrites-that-keep-the-tip` | The commit at the tip stays, so the branch does not move | The branch moves to new commits. What stays is the content of the files at HEAD. Two neighbouring identifiers use "new tip" for the commit. | `rewrites-that-change-no-file-at-head` | 2 |
| `habit@agents@waits-for-a-prompt` | The agent stops and waits for the user to tell it to go on | The agent does not raise an idea that nothing in its context suggests | `raises-only-what-the-context-suggests` | 3 |
| `design@git@per-user-ignore-file-pinned` | The user's ignore file is kept at a fixed state, and so counts | It is left out of every call. "Pinned" describes the setting `core.excludesFile=/dev/null` in the code. | `per-user-ignore-file-left-out` | 10 |
| `habit@agents@leaves-an-issue-behind` | The agent leaves a problem, or an issue it opened, unsolved | A change makes an open issue false, and nobody updates it | `leaves-an-issue-out-of-date` | 3 |
| `design@query@changelog-places-each-crate-by-its-own-preamble` | The preamble of a changelog decides where the crate stands in the output | It decides how the entries of that crate are sorted into categories. The crates follow by name, and the entry argues against letting a changelog state their order. | `changelog-entries-read-by-their-own-crate-s-categories` | 4 |
| `design@transcript@transcript-command-reads-any-project` | The command searches the sessions of every project | By default it searches those of the current project, and `--all-projects` the others. The entry says whom the reader serves, why it ships, that it works whatever harness is declared and without a manifest, and what it costs. | `what-the-transcript-reader-is-for` | 2 |
| `design@transcript@transcript-labels-in-code` | Something about labels in the source code. It dates from a plan of October 2026. | Each printed line has a label for who wrote it, and where that comes from. This is what someone who quotes the owner relies on. | `each-line-says-who-wrote-it` | 5 |
| `design@transcript@transcript-query-verbs` | A list of subcommands | Which files belong to a project, what an empty answer did not search, and how to find a session | `finding-a-session-and-what-an-answer-misses` | 1 |
| `design@transcript@what-makes-a-replacement-miss` | A replacement of some text fails. Of which text stays open. | What the redaction lets through or replaces wrongly. The title has the same gap, "What can make a replacement miss?" | `what-makes-a-redaction-miss` | 2 |
| `design@worktree-pool@slot-pruning` | `prune` concerns slots, which are disposable anyway | `prune` also deletes scratch directories, which can hold the only copy of a report. Who may do that is half of the entry. | `prune-removes-old-slots-and-reports` | 6 |

## Doubtful, and left alone

- `design@query@a-function-takes-a-configured-manifest`: "a function" says little, and "configured" means that the extensions were applied. The code uses the same word. The strongest candidate of this list, as `callers-apply-extensions-before-a-query` (free, 4 citations).
- `design@query@register-partitions`: could suggest the areas of a register. It does lead to `klarch partition`.
- `design@query@limits-of-direct-premises`: a topic without its answer, but the exact topic.
- `design@query@reverse-lookup`: general, and understood. 16 citations.
- `design@query@id-lookup-command`: names the command and not the question "is this name taken". Close enough.
- `design@transcript@conversation-view`: sounds like the option `--conversation` alone. The entry also covers bounds, cut texts and what stays hidden.
- `design@transcript@transcript-session-split`: leaves out which agents belong to a session.
- `design@transcript@codex-history-source`: does not give the answer, that we read the files. The entry expects that answer to change.
- `design@worktree-pool@slot-persistence`: the build persists and the other contents do not. `take-resets-slot` and `release-relinquishes-the-slot` beside it say so.
- `design@worktree-pool@build-output-is-ignored`: it is a demand on the project, which the name states as a fact.
- `design@git@slot-operations`: the entry also covers the careful operations for any worktree. Half of it is guessed right.
- `design@git@ignore-rules-by-exact-case`: holds for verdicts on the project, and two other questions follow Git's setting. That is a condition.
- `design@history@old-subjects-still-quoted`: "subject" also means a design subject here. The component `history` settles it.
- `design@history@changing-past-commits`: general for an entry on why the commands exist and what they leave out.
- `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`: long, and true.
- `habit@agents@drops-part-of-a-report`: could mean that the agent leaves something out when it reports. In the entry it receives a report and does not act on all of it.
- `habit@agents@tells-the-change`: short, but the title and the entry fit it.

## What I did not do

I read no citing passage of an entry apart from a few for the table, so I cannot say which arguments around the citations need new words after a rename. I
changed nothing in the checkout.
