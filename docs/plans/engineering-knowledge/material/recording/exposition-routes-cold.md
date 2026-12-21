# Independent review: purposes of citations (working tree against a80c29244)

Reviewer: a fresh session that read the four delivered methods as a cold adopter
and judged them against `.knowledge-architect/handbook/methods/{author,record}.md`.

## Scope and state reviewed

- The uncommitted diff against `a80c29244` (13 files): the bundled sources and
  generated chapters of author, implement, investigate and record; the design
  subjects `design@knowledge@citation-purpose`, additions to
  `design@methodology@code-change-reads-its-record` and
  `design@methodology@instruction-rationale`; and both changelogs.
- The working tree changed twice while I worked. My first reading had no
  syntax help in implement and record. The text I reviewed has the Rust
  example, `anchors` and "How can someone follow it?". I saved it as
  `target/exposition-routes-cold.snapshot.diff`. At the end I checked the
  tree again. Only `docs/plans/engineering-knowledge/{README,recording}.md`
  had changed since the snapshot, and I read that plan change only briefly.
  I did not review the method text at any other revision.

## Findings, most consequential first

### 1. The delivered methods never say which files the reverse lookup reads (important)

**What the methods now promise.** In implement, the reader is told to "cite it
there", beside the code, so that "someone changing the policy can then find
the test". In record, the reader is told to inspect incoming references when
a meaning changes. Investigation teaches readers to rely on those incoming
references. It gives only one caveat, "or that the file lies outside the
scan", and never says what lies outside it.

**What is actually read.** `LIVE_SUFFIXES` in `crates/model/src/walk.rs:208`
is `["md", "rs"]`. A citation in a comment in any other file is never checked
and never listed by `show`. Examples are CI YAML, `Cargo.toml`, shell
scripts, JavaScript and installed workflows. A citation there also dangles
silently when its target is removed. The project already records this as
`issue@model@references-are-read-in-markdown-and-rust-only`. That issue
lists three real cases in this repository where `show` missed citations in
`.github/workflows/*.yml` and `rust-toolchain.toml`, and reviewers found
them with grep. It also says "the skills have to tell the agent to grep
instead". The new methods do not tell the agent this.

**The qualification exists, but upstream of the method.** The route table in
`design@methodology@code-change-reads-its-record` says "Follow typed
citations in nearby **Rust** comments, tests or handbook source comments".
Investigate's delivered table says "a nearby comment". `citation-purpose`
("What can the model recover?") gives the fixture exclusion as its example of
"a use outside the scan". It does not mention the language limit, which is
broader and has recorded instances.

**What would go wrong.** README.md:4–5 says the project supports Rust projects
"including those that use other languages alongside Rust". An adopter
following implement would put `design@…` in a comment in a CI file or a
build script. Later they would run `show` while changing that design, see no
incoming reference, and conclude that nothing applies it. The reader
cannot tell which explanation of "missing result" applies. That is the
Capability/Interpretation gap from author's table.

**Suggested direction.** Use few words, in the places where the decision is
made:
- In investigate, after "lies outside the scan": say that only Markdown and
  Rust comments are read, and that paths the project's walk excludes are not
  read either. When the answer matters, search the tree for the literal
  identifier.
- In record, "When the meaning changes", beside "Search by concept too": add
  the same literal search.
- In implement, or in record's "How can someone follow it?": say that a
  citation in a non-Rust file is neither checked nor listed. You can still
  write it for a human reader, but it carries no warning when the target
  goes away.
- In `citation-purpose`: cite the open issue next to the fixture example.

### 2. Authoring lost the instruction to revisit each passage when the governing design changes (medium)

The removed author text said: "On a change of meaning, follow those
references back to each explanation and try the same situation against them
again." The replacement has two parts:

- "When several passages apply the same design, a pointer from each helps an
  editor starting at the design find them again." This names no occasion
  (the design changing), no tool (`show`) and no action (re-try each
  passage).
- "Try the situation against the edited chapter as the reader receives it."
  This covers only the chapter being edited, not the other passages that
  cite the same design.

Record's "When the meaning changes" covers the general case. Someone
changing an instruction design while working from author may not reach it.
Author's own Activation row ("Did they recognise that this change called for
revisiting it?") describes exactly this risk. Suggestion: add one sentence.
When that design changes, give its citation to `cargo klarch show` and try
the original situation against each passage listed under incoming
references.

### 3. The maintenance-comment section sits under the wrong question in author (medium-low)

"### What could a later editor remove by mistake?" is under "## How will this
method work alongside others?", which is about combining and chaining
methods. The section that deals with the same occasion, "### What survives an
edit?" ("Read a shortened passage without the original…"), comes near the end
of the chapter under "Which instructions belong together?". An editor about
to shorten a passage would look at "What survives an edit?", and nothing
there leads to the maintenance-comment advice. Earlier text had the same
placement, but the increment turned it into a full section, so this is the
time to move it. Suggestion: move it next to "What survives an edit?", or add
a pointer in either direction.

### 4. "For a generated method, check the editable source if available" fails for shared methods in an adopter's project (low)

For an adopter, only project additions have sources in
`.knowledge-architect/handbook-src`. The shared methods' sources sit in the
published crate (`crates/methodology/Cargo.toml` includes `/src/**`). Their
`%%` comments cite `design@methodology@…` and `design@knowledge@…`, which do
not resolve in the adopter's project. The crate's `include` list ships no
design documents. So a cold adopter who follows this row either searches
`handbook-src` and finds nothing, or finds an unresolvable citation in the
cargo registry. Suggestion: "For a project addition, read its source under
`.knowledge-architect/handbook-src`." Optionally add where the reasons
behind shared methods are kept.

### 5. Record's heading "How can someone follow it?" undersells its content (low)

Most of the section teaches how to *write* a citation: find the anchor, copy
kind and anchor, keep the backticks, use the placeholder example, and verify
with `show` that reverse lookup finds the source. A writer looking for the
syntax would skim past a heading about following. Something like "How do you
write a citation others can follow?" would match what the reader gets.

### 6. The guidance on citing an issue from a workaround is ambiguous, and its mechanism is unstated (low)

- Implement: "A workaround can cite the issue that would prompt a fresh look
  at it." The edited design (`investigation-and-review.md`) now says "the
  issue that prompted it". A reader cannot tell whether to cite the cause or
  a separate issue that tracks the condition for removal.
- None of the four methods says that closing an issue removes its file
  (record: "repair references before removal"). A citation to it then fails
  the check, and that failure is what makes the workaround get another look.
  The 63b674506 example in the design shows this happening. A cold adopter
  would not know the mechanism, so would not see why an issue citation is
  worth more than a prose mention. Consider one clause in implement or in
  record's Maintenance row.

### 7. Accuracy nits in the design additions

- `investigation-and-review.md`: "The repair still needed angle brackets for
  deeper nesting." The current comment on `link_clause`
  (`crates/model/src/resolver.rs`, after 63b674506) gives angle brackets for
  *any* path holding a parenthesis, because bare targets are read only when
  balanced and at most two levels deep. "For unbalanced or deeper nesting"
  would match the code.
- Same file: the rev-parse issue "has incoming references from both the
  definition and the snapshot caller". `show` also lists
  `crates/git/src/lib.rs:47` (crate docs) and another open issue. "Both"
  reads as exhaustive. "Including" would avoid that.

## Checked and found sound

- **The generated chapters match the sources.** I reproduced the
  generator's transformations: strip `%%` outside fences, substitute
  `{{command}}`, rewrite `handbook:` links. The four delivered methods match
  their bundled sources, apart from fragment expansion in author.
- **The commands taught work as described here:** `cargo klarch anchors`,
  `show register@model@design`, `show register@model@issue`,
  `show path@model@src/resolver.rs` (lists issues that name the file), and
  `show design@model@path-to-a-home-is-reported` (reaches the test in
  `crates/check/src/check/references/tests/registers.rs`).
- **The placeholders are safe.** `design@<component>@<id>` in the new
  fences is not read as a reference: the scanner skips spans holding an angle
  bracket. The plan's note confirms that a real reference inside a fence
  would be live.
- **`.knowledge-architect/` is scanned.** `show` lists
  `.knowledge-architect/guide.md`, and the plan reports a trial in
  `handbook-src`. Author's advice to cite from handbook-source comments
  therefore works for project additions.
- **The new `%%` comments resolve.** `code-change-reads-its-record` lists
  implement, investigate and record. `citation-purpose` lists record.
  `instruction-rationale` lists author.
- **The cited evidence matches the sources:**
  - The rev-parse comments at `repository.rs:437` and `snapshot.rs:76` say
    what the design says.
  - Commit 63b674506 changed the resolver comment as described.
  - `issue@model@string-literals-in-code-may-not-need-reading-at-all` records
    that excluding fixtures leaves their comments unchecked.
  - `crates/testing/tests/worktree.rs` cites
    `design@testing@binary-tests-in-testing`, and that subject's incoming
    references omit it.
  - `one_edition_from_independent_sources` checks fixture words in the
    assembled edition, as claimed.
- **No contradiction with existing record guidance.** The new Discovery
  purpose sits alongside "When explanations share a premise" ("Neither
  *needs* to cite the other just because it mentions the same fact"). The
  older text excuses a citation and does not forbid one, so the two agree.
- **Little was lost from investigate.** The removed "Look for readers of a
  changed contract as well as definitions" survives in substance in "Search
  for names from both sides of an interface" and "Follow callers".

## Coverage and uncertainty

- **Not run, as instructed:** `cargo klarch check`, gates or tests. Whether
  the tree passes the checker is unverified by me.
- **No real adopter project:** I did not try the advice in one. The
  conclusions about adopters rest on the walk code, the crate's `include`
  list and README.md.
- **Plan files:** read only for context and to check claims, not reviewed as
  deliverables.
- **Severity of finding 1:** it depends on how common non-Rust citations are
  in adopting projects. This repository alone has three recorded instances.
- **Further checks:** unlikely to change these conclusions.
