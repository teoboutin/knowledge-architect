I found four problems that matter. The small-edit path now works. The weak spots are work that isn't a change: investigations, owner questions, and repairs made during review. I couldn't check the `worktree-pool` design target cited in `recording.md` because it isn't in the corpus.

**1. Recording reaches readers too late in a pure investigation.** `AGENTS.md` lines 8–9 only require reading the recording method "before any change". Otherwise the record description fires "when discoveries may matter later", but deciding what may matter later is what `record.md` teaches ("Notice what surprised you…"). This is the fault the plan itself lists (README lines 72–73). The only pointer in `investigate.md` comes at the very end (line 82). Example: the owner asks "why did this build fail?" The agent diagnoses it, sees a stale assumption on the way, answers, and never opens `record.md`.

**2. An owner asking about suitability gets weaker routing than a change.** Only the design description covers it ("when questioning an existing design"), and it appears in a list after the introduction, which only mentions changes. An agent can treat "Is X a good fit?" as a question to answer, not as questioning a design. It then answers from the code without reading the goals or earlier choices.

**3. A repair during review bypasses design.** `review.md` lines 86–110 say "Verify straightforward repairs directly" and only report repairs to the owner afterwards. Nothing sends a repair back to investigate or design. Example: after context compaction, a session applies a reviewer's suggested fix that quietly reverses an owner decision. The warning that a suggested fix "gains no authority" exists only in `record.md` line 147.

**4. The plan misstates what is settled and where to begin.**
- README line 20 says "Only the entry conditions are ready", but no entry conditions are defined anywhere.
- Line 18 doesn't say the activation change has already been applied, or that it's provisional.
- `recording.md` says "Agreed direction" while the README calls the stages "directions for discussion".
- Nothing tells a contributor whether to follow the current `record.md`, which `design.md` now says to read alongside design, while Stage I revises it.

**Smaller gaps:**
- The record description in the handbook index (`methodology.toml`) leaves out "before any change". A reader who only sees the index (as workers do) can't tell recording is required for every change.
- No design subject records why every change now needs all three methods.
