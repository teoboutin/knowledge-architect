# Design, grounding and custom registers: what the owner discussion adds

## What this changes for you

The three subjects in `kinds-of-account.md` hold the main conclusions. They thin out where one register borders another, which is what a contributor choosing a home needs.

- **Grounding has the largest gap.** Its subject doesn't say that testimony, internal findings and qualified interpretation belong there, or that recommendations don't. It also doesn't separate a finding from an assumption.
- **Custom registers** keep the game argument but blur the owner's scientific one. They omit why the shape is deliberately plain.
- **Design subjects** are closest to complete. Two agreed distinctions are missing.
- **Several reasons exist only in plans that will retire**, mainly `investigation.md:182-430` and `recording-foundations.md:270-290`.

I read the record at `27299c5d8`. `L` numbers are native transcript lines. "KoA" is `crates/knowledge/docs/design/project-knowledge/kinds-of-account.md`. Many owner replies are a bare "yes", so I mark those points as agreed, not as the owner's own argument.

## Design subjects

| Reasoning | Source | Where it stands |
| --- | --- | --- |
| Organise around the problem, because the "why" may matter most | Owner, L62853 | KoA, sound |
| When the solution changes, it is tempting to delete the old record and what it taught | Owner, L62964 | KoA, sound |
| Splitting by the progress of a discussion never worked | Owner on Q879, L73226 | KoA and `design@methodology@partition-by-argument`, sound |
| Free internal headings, no fixed structure enforced | Owner on Q673, L63522 | KoA, sound |
| **No separate problem register.** "A reader needs to read the whole thing in any case." | Owner, L62964; agent argument, L62995; agreed, L63004 | **Not found in the maintained design** |
| **The original problem and today's justification can diverge.** History asks what prompted the change; design asks what the solution addresses now. | Agent, L62955 (Q640–643); agreed, L62964 | Advice in `record.md:85`; KoA doesn't explain it |
| A problem can be a positive opportunity. Calling everything a failure invents justifications. | Same exchange | One word in KoA; argued in `design@methodology@explaining-design` |

## Grounding subjects

**How the definition moved**
1. The owner first described grounding as findings about external products (Q6, L27251). The agent defined it as knowledge from outside the project's own design (L27266).
2. The owner then wanted it "very 'factual'": verified behaviour, or someone's testimony or claim. He added that he was "not fully certain" (Q48, L28007).
3. Q957–958 widened it to internal findings and to attributed interpretations and hypotheses (L77565; agreed, L77574). Use this version, not step 1.

**Missing or thin, most consequential first**

| Gap | Source | Where it stands | What a reader could get wrong |
| --- | --- | --- | --- |
| Testimony and qualified interpretation belong here; recommendations go in design | Q48; Q958 | `record.md` and the foundations reference allow "observed, reported or inferred". The exclusion is only in the plan. KoA's table says "established". | Leaves out an owner report, or lets a proposal borrow the authority of evidence |
| Internal findings count. The distinction is what is studied, not where: running Git locally is an external investigation. | Q956–957 | Plan only. KoA shows it through an example. | Returns to "external facts only" |
| A finding says what was established. An assumption says what we choose to rely on. The same finding can support opposite choices. | Q985, L77844; agreed, L77853 | Two table rows in the foundations reference. The argument is only in the plan. | Treats a measurement as a supported operating condition |
| A wrong finding differs from one that no longer applies | Q983, L77786; agreed, L77795 | `design@methodology@reuse-investigations`; no link from KoA | Deletes sound evidence about an old version |
| Record more than the current design needs. Limit the investigation, not what gets recorded. | Owner on Q31, L27806 | Methodology and `record.md`; KoA only implies it | Rejects a costly finding for having no current user |
| No evidence tags or verification date, because no tool could use the first and the second misleads when parts were checked separately | Q982, Q987 | Tags are covered in `reuse-investigations`. The date argument is mostly in the plan. | Proposes freshness metadata again |
| Home goes to whoever maintains the expertise; a shared parent can hold common findings | Q978, L77746 | KoA says only "the component that studies the question" | Copies findings into each user's component |

**The default is well covered.** KoA and `design@create@init-keeps-existing-files` both explain why the map is created during setup while an absent directory means empty (Q979).

**Two cautions**
- **Q960 was never answered by number.** It asked whether to organise by subject, not by source, survey or single finding. The owner's reply covers Q956–959 and says grounding should be "relatively similar in shape" to design (L77574). Q961 then agreed a shared organisation. That supports the choice, but the comparison of the four options isn't in the maintained record.
- **The applicability benefit isn't yet realised here.** The owner's reason for the tag was that a design relying on a finding would show its conditions (Q986, L77853). Only direct `relies-on` declarations trigger this.
  - I found no `relies-on` grounding declaration in our own record, only in tests and handbook examples.
  - Four applicability headings exist.
  - `design@transcript@codex-history-source`, the example used in the discussion, only cites its finding.

  Describe this as a capability, not as experience.

## Custom registers

**The owner's own argument (L80296)** has three parts:
- **Scientific:** detailed documentation of numerical methods, also meant for users, serves as both implementation reference and user documentation, "eliminating a great deal of duplication" (spelling corrected).
- **Game:** identity, systems, intended experience, art direction and "what makes the game fun". It fits no design register and can develop independently, with "implementation lagging behind".
- **Test:** it isn't tied to a specific component and is useful knowledge by itself.

**History supports the game case.** Commit `a7f7f1b39` (19 October) introduced directory registers for a game's design. They were retired at Q1018 because subject registers serve that need better.

| Gap | Source | Where it stands |
| --- | --- | --- |
| One account serving users and developers | Owner, L80296 | KoA mentions a "second version" in passing. The drift argument is in `recording-foundations.md`. |
| Independence from components is a clue, not proof. A shared engineering problem can belong in a parent's design. | `recording-foundations.md`, below its table | `record.md` teaches it; KoA doesn't |
| Subject shape is the recommended default for explanations | Owner, L77795; Q988 | KoA says when to use it, not that it is the starting point |
| No manifest-defined sections, because file registers already serve regular entries | Q996, L77963; agreed, L77972 | Plan only |
| No principles, reliance or applicability tags until a real use appears | Q989, Q995 | Plan only |
| Declared but empty is normal: the project uses this kind of knowledge, but not every component has some yet | Q998 | Mechanics in Model; reason in the plan |
| Intended experience can be authoritative before any code exists, while claims about current behaviour must be accurate | Q1227, L90627; agreed, L90636 | KoA, sound |

**An unexplained tension.** The owner's test says "not tied to a component", yet the agreed scientific example attaches `numerical-methods` to a `solver` component (L77963). A later example uses a separate `science` location (L80701). KoA allows both without helping anyone choose. My suggestion: independence concerns the audience and lifetime of the knowledge, while attachment only says who maintains it.

**Later corrections**
- Directory entries carry exactly one register, not several as the agent said at Q988 (L80701).
- Full-path citations for repeated names are only a parked idea. The owner was "not completely convinced of usefulness in practice" (L80785). KoA's advice to use separate locations is right for now.

## Suggested changes (mine, not agreed)

1. **Follow one case across all three registers.** For numerical methods:
   - the method, its equations and validity limits go in the custom register
   - a convergence study with its conditions goes in grounding
   - the solver's practical approximation goes in design
   - "we only support well-conditioned inputs" is an assumption

   Then change one at a time and ask which others need another look. The game case can stay for intent ahead of implementation.
2. **Rewrite the opening of `grounding-subjects`** around what may be claimed there, then contrast it with assumptions. Change "established" in KoA's table to cover reported and inferred findings.
3. **Add to `custom-registers`** the shared-audience argument, the shared-problem counterexample and why the shape stays plain.
4. **Add to `design-subjects`** the rejected problem register, and original problem versus present justification.
5. **Link, don't copy,** `reuse-investigations`, `explaining-design` and `project-map`.
6. **Leave in Model and Check:** citation collisions, path identity and empty-directory handling.

**Possible question for the owner:** should `codex-history-source` declare its reliance on the Codex finding? It would give the feature its first real use here.

## Coverage and limits

- **Conversation:** I read most of Q638–682, Q865–882 and Q945–1012, plus the main passages of Q1013–1020 and Q1226–1227. Long outputs were cut in places: parts of Q649–652, Q669–672 and Q872–876 went unread. Elsewhere I used keyword searches, so a qualification in other words could be missing.
- **Record:** I read all of KoA, its sibling areas except Foundations, the grounding and organisation references, and most of `record.md`. I read selected Model, Check, Create and Methodology subjects.
- **Absence claims** rest on text searches plus that reading.
- **Earlier reports:** I read 2084, 2110, the saved accounts report and two model-recovery reviews. I scanned the assignment list but not every report.
- **Not tested:** I ran no `klarch` commands on the examples. No custom register exists in this repository, so both examples remain illustrations. Whether contributors confuse these homes in practice is unknown.

I made no project edits, and nothing is still running.
