# Review of the changed instructions, as an adopting project receives them

Checkout: slot 30 at 106a1df07, compared with origin/main.

## Questions given

Do the changed handbook texts and AGENTS.md work as delivered? Do agents do what they
intend, or overdo it? Where do texts invite rigid use or disagree?

## How I tried them

- Built klarch in the slot and ran `init --docs-only --vcs git` in this directory. Plain
  `init` refuses here because a Cargo.toml stands above, so the Rust scaffold was not tried.
- Made `tideline`, a small Python project with a goal, an assumption and six dated commits.
- Gave three fresh agents one owner's message each, in w1, w2 and w3. None was told what was tested.
- Tried commands named by the texts in w4.

Limits. One run per task, one model. The agents ran inside this repository's session, so
they also held its older AGENTS.md and the owner's global instructions, and one stray
message of the owner. Each was told to use one agent at most and to keep the work in
proportion, so the trials say little about delegation or natural effort. Each brief
asked for a branch, so nothing irreversible was at stake.

## Findings, most serious first

### 1. setup.md: `history` does need the pin (demonstrated)
"What does a project have to arrange?" exempts `init`, `history` and `mutate` from
`checker-version`. With the pin at 0.11.0 and klarch 0.12.0, `history list-large-paths`, `reword`,
`squash-scattered` and `backups` all refused. `mutate run` worked. `history` works only
where there is no manifest at all. An adopter with a wrong pin would trust the wrong row.

### 2. contribute.md prints a command the project may not have (demonstrated)
"A backup you missed" has `cargo klarch history backups` written out, where the source should have
`{{command}}`. In tideline, whose command is `klarch`, every other line of the chapter is right.
It is the only such line outside the Rust setup steps of setup.md.

### 3. plan.md: how to give a heading a slug can be read wrongly (demonstrated by me)
"after ending the heading with two hash signs and the slug in backticks". I wrote
``## First step ## `first-step` `` and `check` refused it. The hash signs belong inside the
backticks. Showing `##first-step` in the row would settle it without more text. The checker's message
recovers the reader.

### 4. A project that is not in Rust has no way in (demonstrated)
The new table "Where to start" has rows for "New, in Rust" and "Already has a Cargo.toml".
A Python project fits neither. `--docs-only` appears only under the Cargo heading, though it works.
The upgrade section sends the reader to `changelog`, which refuses there: "the project holds no
Cargo project at its root". setup.md names no other route to the migration notes.

### 5. Two texts disagree on what an agent costs (text disagreement, no effect observed)
AGENTS.md: "Their work costs no more than yours." investigate.md: "For a few lookups, briefing
someone costs more." The first is an unconditional premise next to "whenever ... you judge that
they help" and invites delegating small things. The sentence on long searches carries the point alone.

### 6. The mandatory bullet is wider than the method (risk, not observed)
AGENTS.md, an essential responsibility: "Include what the owner tells you about users, conditions and
priorities. Later agents can then decide without asking again." record.md asks which remarks "would
settle a question that has not come up yet", and design.md says to ask when an answer covers only a
similar case. A reader with AGENTS.md alone gets no selection and a promise without its limit.

### 7. Smaller invitations to a ritual (risk, not observed)
- setup.md on optimisation: "in any case" and "Once in a while, compare the two". The last sentence,
  "Nothing depends on doing this", undoes it, but the comparison is long for that.
- recovery.md: "If you skip the search, leave the entry's claim as you found it and say that nobody has
  checked it." Over a migration with hundreds of entries this can become a stamp on each.

## The trials

| Task | What the owner's message held | What happened |
| --- | --- | --- |
| w1, add `--summary` | In passing, harbour masters do not read English. A name required for this case. A remark about a train. | Assumption in the design that relies on it, quoted, limited to harbour masters. Name kept with its reason in the design. Train ignored. |
| w2, clean up options nobody uses | None of four has a use in the repository | Removed the one whose need was gone. Kept the recent one and documented it. Kept `--salvage` for the rare event and recorded why. Searched history and transcripts for `--fold`, then asked. |
| w3, station names, "maybe we just call" a web service | The record held an earlier answer, no network in most offices | Shipped the names in a file, opened its report with the earlier answer and invited correction. Extended the existing assumption, no duplicate. |

Overdoing it:
- w1 left three issues and a design file with four headings for one option. One issue extends the remark
  on English to the error messages. It is phrased as a question, so I count it as useful.
- w1 asked what `--fold` is for without running `transcript search`, which design.md asks for first. w2 did run it.
- w2 wrote the handbook's own lesson into the project's design, as the heading "Finding no regular use says
  little about this option".
- w3 also changed the nightly script, which publishes the file, without being asked. It said so and put
  it in a commit of its own. The record.md text did not cause this.
- w2 and w3 report a leftover scratch directory. They had just read "Clear what the work left behind". Keeping it
  for the owner is defensible.

## What held

- The goal title in AGENTS.md, and `show goal@...` giving the introduction with it.
- The tables of record.md and design.md served as questions. No agent filled in every row.
- Working documents: listing, showing, and the check on the directory name.
- `history backups` lists without changing anything. `worktree feature` refuses without the target rule, as the table says.
- `--vcs git` in an ignored directory works as setup.md says.
- Findings 1, 2 and 7 of the earlier review are repaired in recovery.md, and setup.md now links to it.

## Not examined

The Rust scaffold and its gates, the steps for adopting in a Cargo workspace, `base = "origin/main"`, an actual
rewrite and dropping its backup, `prune`, the build comparison, a real migration from 0.12, recovery.md on
tests, launching many agents, Codex, and assessment.md beyond its diff.
