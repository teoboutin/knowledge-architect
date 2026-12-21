I found four findings worth acting on, and one block that is obsolete. The biggest change: HEAD dropped the `worklist`, `selection` and `graph` modules from `crates/query`. The record search is gone, and its replacement, `partition`, "follows no citation and gives no verdict" (`HEAD/crates/query/src/partition.rs:5-7`; compare `v0.12.0/crates/query/src/lib.rs:58-73` with `HEAD/.../lib.rs:57-73`).

**1. Reports a command could verify (lost)**
- **Fact:** `worklist --verify` rejected a report whose quotation was missing, not copied word for word, or under 8 words (`QUOTE_WORDS`). It also rejected `unrelated` on a seed or on an entry citing one. Each error message stated the exact fix (`0f0fe26db/crates/query/src/worklist/judge.rs:794-829`, `format.rs:40`).
- **Former intention:** the session could act on a report without re-reading the entry (`v0.12.0/crates/agent-skills/docs/design/record-search.md`, `##every-verdict-quotes-its-entry`, `##a-seed-and-its-citers-are-never-unrelated`, `##verdict-report`).
- **Present:** HEAD keeps the caution in prose: "A partition … cannot certify relevance or completeness" (`HEAD/crates/methodology/docs/design/investigation-and-review.md:18-23`). Dropping the verdict files was deliberate (`HEAD/crates/methodology/CHANGELOG.md:21-24`).
- **Inference:** the verdict taxonomy is fairly obsolete. The check that a quotation really appears in the entry is cheap and still useful, and nothing replaces it.

**2. Listing deferred triggers, re-entry points and firing clauses (lost)**
- **Fact:** `worklist --titles` printed each issue's trigger and re-entry point and each tripwire's firing clause (`0f0fe26db/.../worklist/titles.rs:16,35-43`). Nothing in HEAD's `crates/query/src` matches trigger, re-entry or firing.
- **Field evidence:** in thaum, reviewers kept finding issues the change bore on, and tripwires that had fired, only after the work. The two slices audited after the audit was told to read them had no such misses (`record-search.md`, `##standing-entries-read-at-the-slice-audit`).
- **Inference:** contributors no longer have a cheap tool to ask "does this work meet a deferred trigger?". Only the merge-time reviewer catches it.

**3. HEAD issues still rely on the removed tool (obscured)**
- **Fact:** `HEAD/crates/query/docs/open-issues/no-command-lists-the-standing-entries-citing-a-set-of-entries.md:23-24` says the need went away because `klarch worklist --seed` marks citers. That command no longer exists.
- **Fact:** `HEAD/crates/methodology/docs/open-issues/a-searcher-misjudges-an-entry-the-work-contradicts.md:126-134` sets its re-entry point on a retired query decision about the 40,000-word bound.
- **Inference:** both triggers can no longer fire, so the need to list which entry cites which (several references at once) has quietly reopened. That issue's mechanism (lines 114-116) still applies to any exploration: a searcher grades against the draft's words, so an entry the draft contradicts but never names reads as `unrelated`.

**4. Checker messages taught contributors to strip markup (failure, still open)**
- **Fact:** ten instances of a writer clearing a finding by removing the backticks. The pointer then reads as plain text and no check sees it. The suspected mechanism is at lines 38-39. A checked form was usually within reach, but the finding's message did not name it (lines 130-136). In thaum, twelve plain-path tripwire horizons went stale after a migration and `check` passed (lines 117-128). All in `HEAD/crates/check/docs/open-issues/pointers-written-bare-to-clear-a-finding-reach-no-check.md`.
- **Positive counterpart:** two messages were changed to name the fix — the repair line now names `path@elsewhere@<path>` (lines 27-30), and `id` now prints the fix in its refusal (`HEAD/crates/query/CHANGELOG.md:13-17`).
- **Lesson:** a diagnostic should name a form that still passes the check. If it doesn't, people remove the syntax that makes the reference checkable.

**5. Measured evidence shrunk to one sentence (weakened)**
- **Facts in v0.12.0 `record-search.md`:**
  - a selection read 12-17% of the record's words (lines 239-245);
  - the session's own seeds reached 19 of 34 direction changes (lines 302-309);
  - 11 entries outside the selection were missed, each caught later (lines 252-262).
- **A reusable technique:** date an entry against a search with `git log -S"##<slug>" --diff-filter=A` (lines 791-792).
- **Present:** HEAD keeps only "Whole-register assignments also missed entries" (`investigation-and-review.md:16`). The open issue `the-selection-could-follow-the-relies-on-lists-alone.md` asks for a comparison these numbers would inform.

**Obsolete**
The saved-workflow machinery is tied to one harness and can stay retired: the Workflow-tool opt-in, the by-hand fallback, the two-resend limit and the `grep 'cites seed:'` recipe (`record-search.md`, `##fallback-dispatch-line`, `##standing-authorization-is-a-workflow-opt-in`, line 713). The 8 MB output problem HEAD cites (`investigation-and-review.md:69`) supports keeping only selected results.

This was a bounded search. I did not read `graph.rs` (subject clusters) or the `audit.rs` inventories, so there may be more gaps there.
