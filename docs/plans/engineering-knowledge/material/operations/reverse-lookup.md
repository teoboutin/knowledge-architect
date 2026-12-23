# Reverse lookup and recording

Operation `76fd3d57ed46171eb7a931866b83ff6e`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 9f98df273, compared with e27a42863.

The change mostly does what was promised: the lookup is computed separately from its text output, and grouping and exclusion work in the cases tested. Two things fall short of the owner's request for a pure function, a typed result and a separate renderer:

1. The choice of which kinds get classified lives in the printing command (`show`).
2. A principle or assumption lookup still fails outright when any unrelated part of the record is broken.

Everything else is low severity.

## Findings

**1. The decision about which kinds to classify sits in `show`, not in the pure function (design risk, not a visible defect today).**
- `reverse_lookup` (`crates/knowledge/query/src/reverse.rs`) takes `&Result<Foundations, String>` from its caller. Its doc comment says to "use an empty collection only for kinds that cannot serve as premises". Nothing enforces that.
- `show.rs` makes the choice itself, in two places: `DeclarationKind::named(...)` for principles and assumptions, and `matches!(kind.name(), "design" | "grounding")` for subjects.
- The model already has its own list of allowed premise kinds (`permitted` in `crates/knowledge/model/src/reliance/direct.rs:92`), but it is private.
- **Concrete case:** a graphical reader calls `reverse_lookup` for `design@x@y` and passes `Ok(Foundations::default())`. It gets a clean, well-typed answer saying there are no declared applications. That is exactly the false "found nothing" the new subject `design@query@reverse-lookup` says to avoid. The owner also said a renderer should "take no decision beside which format". Here the second renderer would have to copy a decision.
- Today `show` is the only caller, so no output is wrong. A fix could let the pure function decide from the target kind, or share one predicate with the model. Either way, keeping the reading copies and `show` in agreement stays easy, because `append_applications` is already shared.

**2. Principle and assumption lookups fail outright when an unrelated map is broken (demonstrated; the behaviour predates this change).**
- I edited `crates/gates/docs/design/README.md` to cite a missing area, then restored it.
  - `show principle@consider-portability` printed only `error: Repair design under gates before collecting declarations…`. There was no passage and no citation sites.
  - `show design@knowledge@direct-reliance` fell back correctly: "Cannot distinguish declared applications. …", followed by the full `referenced at:` list.
- The cause is `Foundations::read(&anchors, &entities)?` in the principle/assumption branch of `show.rs`.
- The new rationale only covers "an otherwise readable subject", so it is silent about principles. A reader checking the impact of a principle loses even the plain citation list, which the index could still supply, because one component elsewhere is broken.
- The new code didn't cause this, but it now behaves unevenly next to the fallback the change added and documented. Either the code or the rationale should say which behaviour is intended for principles and assumptions.

**3. The typed result loses some detail (minor, affects the graphical-reader goal).**
- The classification failure is a `String`. A graphical reader could not link to the broken map site (`crates/gates/docs/design/README.md:3` in my experiment) without parsing the text.
- `references: Vec<Site>` holds locations only, with no identity of the citing entry. This matches the owner's sample output and the old behaviour, so it is acceptable for now. But a graphical reader can link declared applications by identity and the other references only by file and line.

**4. The terminal output is inconsistent (minor).**
- With no declared applications, the old `referenced at:` block appears. With some, the same sites appear under `Other references`, with no colon, after a Markdown `**Declared applications**` heading in otherwise plain output.
- So one concept has two labels depending on whether anything was declared.
- Searching for a site still works (the integration test checks `l.trim() == site`), so the record method's advice to "check for the source location" still holds.

**5. Tests cover the result directly, but the renderer only through the CLI (opportunity).**
- The unit test in `reverse.rs` checks the source identity, title, enclosing subject, site, explanation and the exclusion of the claim's own line. It has a single relies-on bullet, so it couldn't catch a lookup that ignored the target. `every_ordered_pair_of_kinds_may_rely` does catch that, because it requires exactly one match per source for each target.
- The failure branch and the empty / applications-only / mixed grouping of the crate-private `render` are only checked through CLI integration tests. The owner gave cheaper unit testing as a reason for splitting out the renderer, but the renderer itself has no unit test.

**6. The plan's goal citation is a stretch (record, low).**
- `docs/plans/engineering-knowledge/recording.md` ("Settled in Q1318–1321") says a future graphical reader "could navigate the same identities under `goal@publish-documentation`".
- That goal is about publishing documentation for users outside development. The graphical explorer mentioned in the transcript is a tool for contributors to explore the record.
- A future reader could take this as goal-level support for the explorer that the goal itself doesn't give. Settling it is the owner's call.

## What held up
- **Exclusion of claim lines:** only the exact relies-on bullet line leaves the other-references list. A comparison in the same subject stays there, as the integration test and a live `show design@knowledge@direct-reliance` both confirm.
- **Fallback:** for design and grounding targets, the failed classification is preserved and every site is kept, as shown in my experiment.
- **Reading copies:** the generated principle and assumption copies keep their wording. `label` plus `" in "` plus the enclosing subject reproduces the old string, which the existing assertions check. `cargo klarch check` passed.
- **Tests:** all 30 foundation tests and the new unit test pass.
- **Rationale and docs:** the design subject's account, the CLI README and the Recording method edits all match the code. The method edits are present in both the bundle source and the generated handbook copy.

## Coverage and limits
- I didn't check performance (an extra read of the record for each design or grounding `show`), relies-on bullets inside fenced code, or ordering across components beyond "reading order".
- I read the owner exchange (Q1318–1321 and the instructions on a pure function, an intermediate result and a renderer) after forming findings 1–4. It sharpened finding 1 but didn't create it.
- The checkout is clean and nothing I started is still running.
