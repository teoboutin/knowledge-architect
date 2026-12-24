# Review of the staged "unfinished behaviour" changes

**Verdict:** the core distinction is sound and usable, and nothing found makes the guidance unsafe. I found five gaps or risks in the methods and design, plus stale working notes. Findings 1, 2 and 6 are the ones I would settle before commit.

## Published methods

**1. The correction of false capability claims is lost (demonstrated omission, medium).**
- **Evidence:** the v0.12.0 passage being replaced (`development/SKILL.md:299-301`) also said "Code says what is true". A doc comment claiming a capability the crate lacks must be corrected, which differs from enforcing the lack.
- **Gap:** `implement.md:93-126` covers runtime observers, refusals and comments on restrictions. It never mentions API docs, help text or a README that describes the hoped-for behaviour.
- **Case:** a contributor ships a converter without table support while its doc says "converts any document". Every row of the table can be satisfied and the false promise stays.
- **Notes:** `docs/plans/engineering-knowledge/implementation.md:242-243` still asks to "Distinguish the caller's current contract from the hoped-for extension". That did not reach this section. The question "What might they mistakenly believe?" could prompt it, but only by inference.

**2. The contributor who meets an unexplained refusal gets little help (credible risk, medium).**
- **Evidence:** the original concern was that the session finishing the work "needs an argument it does not have". `implement.md:119-126` mostly advises the person adding the restriction.
- **Gap:** the only advice for the finisher is "Check that the risk has actually passed before removing the guard". A refusal that only marked unfinished work never had a risk.
- **Case:** someone implements a missing command and finds an uncommented refusal. One reader deletes it as a marker. Another keeps it because they cannot show that a risk has passed, which is the failure the section describes. Nothing here suggests checking callers, history or the design subject to tell the two apart.

**3. The event-log example can lead to a test that blocks later work (credible risk, low to medium).**
- **Evidence:** `implement.md:113-117` says to check that the log reports actual effects, and that the order test survives once the stage gains behaviour. It does not say whether the log test survives.
- **Case:** while the stage is empty, the obvious assertion is "no expiry event appears". If the fixture contains an effect that should expire, that test fails once expiry works.
- **Notes:** the design warns about exactly this: "a test requiring the stage to stay empty could obstruct progress" (`planning-and-implementation.md`, `##unfinished-behaviour`). The warning is absent from the method. A run with nothing due to expire avoids the problem.

**4. Unfinished intentions are sent only to a plan (demonstrated gap, low).**
- **Evidence:** the first table row (`implement.md:101`) says "describe it in the plan". Planning itself says a repair may need no plan. The old text named "a plan document or … the issue registers".
- **Case:** someone making a small repair thinks of a follow-up command. They must create a plan, drop the idea or work out that an issue would do. Recording supports that route with its Task and Opportunity kinds, but this passage has no link to it.

## Durable design

**5. Limits and provenance of the empty-stage example will be lost (knowledge at risk, low to medium).**

I read the cited thaum principle, `docs/principles.md:50-84` at 53656088. The change carries over the distinction between trace and viewer, but omits two other limits:
- **Categories:** the principle covers a *sequence*, not a *category*. A stub category can be "wrong rather than merely empty", because other rules then apply to it.
- **Silent stages:** a stage that would emit nothing even when complete needs no marker of its own.

The published row is limited to stage order, so it is not wrong. However, a contributor adding a placeholder enum variant gets no counterexample. The design says only "a consumer's game engine". The project name, path and revision appear only in `planning.md:371-372`, which will eventually be retired.

## Working notes

**6. Two passages no longer match the result (demonstrated, low).**
- **`planning.md:367-369`:** it says the current implementation chapter "drops the general prohibition" and asks to "Preserve the risk when discussing". The chapter now teaches that risk. The later paragraph gives the settled outcome, but a reader arriving by search meets the old instruction first.
- **`implementation.md:240-242`:** it cites Q1151–1154 for restrictions "including those with no issue". That section never mentions issues. It says only that no separate inventory of placeholders is needed.

## Challenges the work withstood

- **Early writer switch:** the Planning example names who needs the interval, what evidence is needed and what to try before switching. It also covers a release mid-transition and a plan that retires first.
- **Blanket ban on refusals:** the protective row preserves a useful refusal. An unsupported input that users can already reach fits by analogy, though no example shows it.
- **False guarantees:** the trace example limits what reaching a stage proves. The design admits that no incident establishes how often the marker problem occurs.
- **Methods against design:** apart from finding 3, the split between Planning and Implementation matches what each chapter says.
- **Published copies:** both chapters match their sources after links, the command placeholder, maintenance comments and the project addition are accounted for.
- **Changelog:** the existing broad "Next release" entry plausibly covers this change.

## Coverage limits

- I read the full diff, the Planning, Implementation and Authoring methods, the instructions role and the repository guide.
- I read only relevant parts of Recording, the architecture reference, the design file and the working notes.
- I did not have the Q1151–1154 conversation, so I cannot confirm that the notes reflect what the owner agreed. A transcript reader could settle that, including whether the omissions in findings 1 and 5 were deliberate.
- I ran no checker, gates or agent trials. Citation resolution is unverified, and the cases above are reasoned rather than observed. I made no edits.
