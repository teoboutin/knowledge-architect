# Instructions review: 7940725fb..3cd356adf

Questions: can each reader act on what actually reaches them? Did the edit lose
something a reader still needs? Checkout: slot 2 at 3cd356adf. A restart interrupted
the run; interrupted commands were rerun.

## Conclusion

The new delivery works. Roles stay complete without the repeated context, and the
taught save, show and archive route works. Two things should be corrected: a false
statement about roles in the handbook reference (1), and the direction to find a
session with a bare `transcript list`, whose rows an agent does not see here (2).
The rest are smaller.

## Findings

### 1. The handbook reference still says a custom register's row reaches every role
Demonstrated defect, small repair. bundle/authoring.md:90 (references/handbook.md:88):
"It puts a row in 'Where knowledge goes' in AGENTS.md and each role." No published
role contains that table now, and this contribution removed the matching role
assertion from crates/cli/tests/init.rs. An adopter would look for the row in a role
and suspect generation failed, or think a worker without AGENTS.md has it. Still
present at e87c34b93.

### 2. `transcript list`, as taught, hides the sessions from an agent
Demonstrated here; severity elsewhere depends on transcript volume. record.md says
"Find the session with `transcript list`". In this project it prints 890 KB on
stdout: 2,611 notice lines (2,584 of them "cut by the harness"), then 521 rows. The
first row is line 2612, and the first 30,000 characters contain none. A harness that
previews or truncates output shows only notices.
- `--since 2026-12-22` still gives 102 KB with 278 notices in 331 lines.
  `--branch native-delegation` gives 33 KB.
- `list --containing 'words the owner typed'` finds the session, and the reader
  already has those words for the next command. The text does not mention it.
- `transcript search 'term'` (investigate.md, record.md) has the same trouble: 664
  notices, about 250 KB, around 20 hits. With no hit it still prints 250 KB, and
  exits 1. Search is case-sensitive ("Supplementary Material" found 0,
  "supplementary material" 20, `(?i)` 23) and skips tool calls and subagents by
  default. investigate.md gives only deleted transcripts as a reason for finding
  nothing.
Possible repair: teach `--containing` and output to a file. Moving the notices after
the rows, or to a count, would be a tool change to weigh separately, since they
report real gaps.

### 3. The save recipe does not say what the extract can lack
Credible risk. record.md asks the reader to keep "intermediate progress messages",
and review.md sends a transcript reviewer to `show --conversation`. The tool drops
text Claude Code stores as thinking (31 of 167 blocks in one session, per the
project's own observation) and its closing count does not mention it. A transcript
reviewer could report that the owner was never told something. e0b180fb6 later
settled that `show` stays as it is and recorded why, in the design of `transcript`.
Neither method tells its reader. A clause in review.md would do. I did not measure
the blocks myself.

### 4. The investigator's route to conversations is unclear
Risk, low. investigate.md now offers `transcript search` to everybody and ends "An
independent reader leaves these alone unless the assignment includes them". The old
text distinguished the main session from someone on assignment. An investigator
reads this method in full. One could take "independent" to mean any launched
investigator, another only one asked for a second reading. The first would not look
for an earlier discussion that answers the question. The delegation section says a
question of owner intent "may require an exchange missing from the checkout. Supply
the relevant material or handle that part yourself", without saying that a session
and range can be named, as review.md does.

### 5. Two leftovers in the handbook reference
Low.
- The text says to give the revision "its own argument" in a shell example. The new
  example is `git diff {{base}}...HEAD`, which does not. `git diff {{base}} HEAD`
  has another meaning, so the sentence or the example has to change. The old example
  fitted. The command itself works.
- "Give other paths as text relative to the project root" lost its reason (a
  Markdown link would break in a role). project.md now goes only to AGENTS.md, so
  the rule may no longer be needed. "For shared text" has no clear referent either.

### 6. One paragraph line in author.md and record.md is badly wrapped
Cosmetic, source only: joined long lines at the edited places.

## What withstood the attempt

- **Role as delivered.** My own context held an older AGENTS.md from the directory
  where the session started, with weaker review rules. The role's direction told me
  to use the checkout's edition. That case is real and the text handles it.
- **Published role alone.** It opens with its title, says what to read and where, and
  names its own file for links. 238 relative links across the handbook and both sets
  of definitions resolve. AGENTS.md is 24.8 KB, under Codex's default 32 KiB.
- **Save recipe.** On an unrelated finished session (47705762), `show --conversation
  --redact --from '…'` gave a readable 57 KB extract, with counts of what it left
  out and redacted. Unmatched words give a clear message and exit 1.
- **Archive.** The extract with a hand-written title and introduction passed `check`
  under .knowledge-architect/history/<date-subject>/ and in a plan's material/. Its
  own notice lines render as level-one headings, which is ugly and harmless.
- **Following a hit, tool calls, subagents.** `--from-line`, `--to-line`, `--tools
  --full` and `--subagents` work as described, from a pool slot too.
- **Partition warning.** A goal without a slug was absent from `partition goal`, which
  exited 0, and `check` reported it. The kept advice is right.
- **Removed managed route.** No handbook page, role or AGENTS.md names `klarch
  journal` or `klarch operation`. The needs it carried (commit first, comparison,
  partition check, continuing a reviewer) have homes in the remaining text.
  Permission for workers from another harness is still reserved in AGENTS.md.

## Limits

- I did not launch agents, take a slot or try Codex. Codex delivery is unobserved.
- I did not try a worker that truly lacks AGENTS.md. Whether it follows the direction
  to read it is accepted in the design record and untested here.
- README.md still describes the journal and managed workers. The commands still exist
  and the plan removes them later, so I did not count it.
- My context received a background note quoting an answer about progress messages
  (Q1477), of unestablished author. I relied on e0b180fb6 for finding 3 instead.
- I read the design changes only to check the instructions against them.
