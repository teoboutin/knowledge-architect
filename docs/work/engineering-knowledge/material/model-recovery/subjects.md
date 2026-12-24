I found five consequential problems. The diff, the plan docs, the surrounding goals and principles, and the create, worktree-pool and methodology design records were all read.

1. **Goal (`docs/goals.md` §preserve-project-knowledge):** the change dropped "cannot reliably or economically recover". Nothing now separates knowledge that can't be recovered at all (owner-supplied premises, original motives) from knowledge that is only costly to redo. The owner example no longer has a point to illustrate. Without a cost bound, "including knowledge they could establish again" brings back the helper-name over-recording. `recognise-valuable-knowledge` frames everything as rediscovery, so it doesn't restore the distinction.
2. **`recover-the-problem` principle:** it leaves out `recording.md`'s "what the old response itself made harder". A check that only looks at what removal would lose biases readers toward keeping solutions.
3. **Refused-argument issue:** "What makes a domain type… preferable here" assumes the answer, while the entry exists because the rival was never weighed. It also lost the audit trigger and the "or reversed where the rival wins" outcome.
4. **Init issue:** these are all gone:
   - "Not established: … sites were not all read"
   - the 6-site count and where it came from
   - the suspected mechanism
   - the specific rivals (cargo's five `--vcs` values, asking Git about PATH)
   - the re-entry trigger
   - the "owner ruling closes" route

   A new argument against splitting ("one invocation") is added with no source and steers the leads. That overrides an issue that was open without the owner deciding it.
5. **Plan README Stage I deliverable:** "tried on its own rationale and on actual subjects" was dropped, so the stage has no evidence that it worked. Separately, `recognise-valuable-knowledge` treats the 7361a1fa7 test case as settled, but `recording.md` still calls it a "candidate".

**Limits:** I couldn't check the `a-refused-argument-combination-is-a-domain-type` head or other places that cite `##record-gate`. The failing-hook claim matches `take-resets-slot`.
