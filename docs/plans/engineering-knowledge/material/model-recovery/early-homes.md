I found four findings worth keeping and one retired convention that was dropped for good reason. **[F]** marks something I observed in the files, **[I]** what the authors said they intended, and **[Inf]** my own inference.

**1. The level-two "subject" no longer sets what is read together. This is the biggest loss.**
- **[F]** In v0.12.0, `crates/query/src/graph.rs:5-17` grouped entries for reading by "a level-two subject of a design home". Each subject's entries were packed together with the `rejected` entries they cite and the issues and tripwires that cite them, under a word limit (`:26`).
- **[F]** In v0.12.0, `crates/agent-skills/fragments/subject-split.md:1-11` said when to split a subject: when `worklist --out` flags that it exceeds the word budget, or when its heads cover parts that change separately.
- **[F]** At HEAD, the subject survives only as an optional filter label (`crates/query/src/partition.rs:6,141-159`). `HEAD/crates/methodology/src/handbook/bundle/record.md:61-64` still recommends level-two groupings, but nothing uses them.
- **[Inf]** The "read together" unit and the size-based trigger for splitting a subject were lost. The query changelog has no entry for the removal (`HEAD/crates/query/CHANGELOG.md` sections "Next release" and 0.11.0).

**2. Should design subjects require internal headings? The evidence leans against a mechanical rule.**
- **For:** see finding 1. Grouping was useful when a tool read and sized the groups.
- **Against:**
  - **[F]** The checker never required them. A heading at a non-entry level "owes nothing" (`HEAD/crates/model/docs/design/entities-and-headings.md:49-50`).
  - **[F]** 37 of the 41 HEAD design files have exactly one `##`. It usually just repeats the title, e.g. `HEAD/crates/model/docs/design/registers.md:1-3`.
  - **[F]** For issues, HEAD argues "Requiring further sections invites repetition or speculation" (`HEAD/crates/check/docs/design/registers.md:94-97`).
- **[Inf]** Require headings only if a tool consumes them again. Otherwise keep them as guidance.

**3. Empty homes and tripwires: guaranteed sweeps were lost.**
- **[F]** v0.12.0 required every component to have tripwire and `rejected` homes, even empty ones (`crates/model/docs/design/anchors.md:11-19`). A reviewer re-read every tripwire home at each merge, opening empty ones too because the listing omits them (`crates/agent-skills/content/agents/standing-state-reviewer.md:62-71`).
- **[F]** HEAD reverses this:
  - Homes are found from observed paths "without leaving an empty home behind" (`HEAD/crates/model/docs/design/registers.md:16-18`).
  - Expiry dates on old tripwires ("Watches until" lines) are no longer checked (`HEAD/crates/check/docs/design/registers.md#tripwire-horizon-unchecked`).
  - The handbook says "Empty homes tell you little" (`HEAD/crates/methodology/src/handbook/bundle/investigate.md:26-27`).
- **[F]** In the HEAD handbook I found no regular sweep that checks those expiry dates. The only related advice is per-choice: "explain the observation that should prompt reconsideration" (`record.md:82-85`).
- **[Inf]** Dropping required empty homes is sound. The regular expiry-date sweep was a separate capability, and it went out with them.

**4. `search-whole-for` is gone, along with the field evidence behind it.**
- **[F]** In v0.12.0, `crates/model/docs/design/registers.md#registers-are-declared` (lines 30-43) let a declared register be read whole whenever the work touches named Components.
- **[I]** The case came from thaum: a register of interpretations of an outside rule set. Each entry the search missed was one citation away from an entry the search started from.
- **[F]** The option and its tests are still at 0f0fe26db (`crates/model/src/manifest/tests/registers.rs`). HEAD has no occurrence of it.
- **[Inf]** This hits custom registers in adopting projects such as thaum. I found no recorded reason for removing it.

**5. HEAD contradicts itself on the built-in registers.**
- **[F]** `HEAD/crates/model/docs/design/anchors.md:14` lists two built-in Component registers (`design`, `issue`). Line 24 of the same file still says "the four built-in component registers". This is stale text from v0.12.0 (`anchors.md:13,23`).
- **[Inf]** The removal of `tripwire` and `rejected` was only partly carried through. A reader could believe four homes are still owed.

**Retired with good reason.** v0.12.0 required every `**Relies on:**` item to also be cited in the body text (`v0.12.0/.../registers.md:101-103`). HEAD dropped this, saying it "encouraged repetition without establishing that the author had explained the dependency" (`HEAD/.../registers.md:128-133`). The reasoning is stated, so this is a deliberate retirement, not a loss. Likewise, separate `rejected` files are deliberately being folded into the subject that explains the choice (`HEAD/crates/check/docs/design/registers.md:16-19`).

**Limits:** the search was bounded. I did not read the 0f0fe26db `query` design text closely, and I did not look in commit history for why findings 1 and 4 were removed.
