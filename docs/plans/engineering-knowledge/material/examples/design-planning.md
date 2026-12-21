# Examples in Design and Planning: which to protect, adapt or move

**Examined at:** `83884528724ec429dd065cbc0a9d0f48150ebc63`. Unless a path is given, line numbers refer to `.knowledge-architect/handbook/methods/design.md` and `plan.md`. The editable text is in `crates/knowledge/methodology/src/handbook/bundle/`.

## Assessment

**Planning has one substantial problem.** Its documentation migration runs through six passages whose premises differ, and readers are told or left to treat them as one case. A successor could infer that a migration normally needs a converter, a dual-format reader and a staged writer switch. The project's own principle argues against that default.

**Design is mostly sound.** Its cases usually restate their premises. Two callbacks have come loose from their setup, and one short illustration depends on a case told 300 lines later.

I would protect most worked cases. Repair the migration first. The Design changes are a sentence or two each.

## 1. Repair first: the migration in Planning

### What the text says

| Passage | Premise |
| --- | --- |
| `plan.md:70-97` | A project converts its own documentation. A converter meets links with two possible targets. In one branch, "readers need the whole collection in one format", so conversion pauses. |
| `161-174` | The same-sounding migration has dropped the converter for manual repair with diagnostics. |
| `222-224` | The converter is back, along with a writer and "thousands of records". |
| `241-255` | "Consider the documentation migration" names the earlier case. It now has a writer, installed copies of the reader and possibly an outside producer. |
| `267-276` | Teams install the reader separately, and it accepts both formats. |
| `408-411`, `433-438` | The writer change is cancelled. Separately, manual migration was chosen "after a trial lost data". |

Each passage works alone. The trouble comes from carrying one into the next:

- **Converter or manual repair.** Line 161 announces its change of direction. Lines 223 and 241 return to conversion without saying they describe an earlier point or another project.
- **One format or two.** Line 95 makes a single format the reason to pause. Lines 247 and 269 depend on a period when both are accepted. Someone applying the first premise would reject the second strategy.
- **Who is affected.** The first case concerns a repository's own documents. The later one concerns software that other people install. That difference decides whether staging is needed at all.
- **"Reader" changes meaning.** It means a person at 91 and 93, and software at 172, 224 and 241-276. Lines 77 and 95 are ambiguous. The table at 219-226 uses both senses in adjacent rows.

### How it arose

The passages came from successive commits, each addressing a different question:

- `be59dce54`: the owner's absence
- `7b146bb57`: dividing work
- `7e3548eb8`: consolidation
- `a5fd64fe2`: intermediate states
- `1e3b7fb55`: retirement

The [boundaries review](docs/plans/engineering-knowledge/material/planning/boundaries.md), finding 3, had already called the migration "hard to picture" because nothing explained where new-format files came from. The outside producer answered that finding and added another premise.

### What a reader could wrongly infer

This is a prediction. I have no observed misreading.

`principle@migration-by-hand` (`docs/principles.md:54`) records the owner repeatedly seeing agents treat compatibility as required without any such promise. The Q912 note in `first-contact.md` warns that repeated examples can suggest that default, and says there is no evidence yet of the effect.

The working notes hold the missing counterweight (`docs/plans/engineering-knowledge/planning.md:99-101`): if compatibility is unpromised, a single transition with a clear diagnostic may eliminate dual readers. Planning never says this. The nearest text, at 250-252, avoids a temporary adapter by sharing a branch. Architecture and Implementation cover compatibility, but Planning gives no pointer to them here.

### What to change

1. **Keep the owner-absence case at 70-97.** Say "programs that read the records" at 77. At 95, say "Suppose the published collection must use one format".
2. **Keep the consolidation case at 161-174.** Open with "Suppose the plan for a migration first proposed a converter". Say "We checked the parser against the new layout" in the quoted note.
3. **Give 241-276 its own setting** and keep those passages together. For example:

   > Take a program that writes files for people who install the
   > reading program separately. The new version of that program
   > accepts both formats. Try it on sample files while the writer
   > still produces the old one.
   >
   > First ask whether anyone needs that interval. If nobody relies
   > on the old files and you control both programs, switch them
   > together and report old files clearly. Supporting both formats
   > would add work without protecting anyone.

   Then keep the early-integration and single-branch alternatives. The ambiguous-link review belongs with the first migration.
4. **Vary the tables.** The rows at 206 and 222 give nearly the same reader-before-writer illustration. Use another dependency at 222, such as settling an identifier before building commands that accept it. At 223, "start building the importer" avoids reviving the converter.
5. **Restate the premise at 408.** "Suppose a team shipped a program that reads both formats, then cancelled the change to the writer" is enough.

**Strongest contrary evidence.** Q912 favours continuity, and one setting does save explanation when steps build on each other. Lines 241-276 do build on each other, so I would keep them connected. The earlier passages answer different questions, so sharing their setting saves little. The new rationale in `instruction-delivery.md` ("What might a reader generalise from an example?") supports keeping connected steps together or restating the premise.

## 2. Smaller repairs in Design

**The accepted delay (`design.md:547-550`).** The premortem describes a decision that slows as readers are added. The callback, a table and several paragraphs later, asks about "an occasional delay" and says "the comparison starts missing a publication deadline". A growing cost has become an occasional one. "The comparison" could also mean comparing design alternatives. Try:

> Suppose the owner accepts that adding readers slows the decision.
> What would change that judgement? Perhaps the decision starts
> arriving after the date it was needed.

Keep the question itself. The [premortem review](docs/plans/engineering-knowledge/material/design/premortem.md), finding 2, showed that dropping it lost the cue for reopening an accepted risk.

**"The operation you just traced" (`386`).** The preceding example is now the variance calculation at 378-382. The later text about delivery status and retrying (399-401) only fits the paid worker at 347. Write "Return to the paid worker. Pick one decision, such as whether to offer another attempt."

**Guidance and consultation (`174-175`).** "Generating guidance before consultation" compresses the handbook story told at 487-495. A newcomer meets the compressed version first. Either remove the sentence or make it stand alone:

> For instance, publish instructions when they change instead of
> producing them on request. A contributor can then read them while
> the build is broken.

**Partial imports (`235-245`, `264-270`).** Preserving original samples is first one of three possible reasons, then an existing requirement. The importer first exists, then is only on paper. "For example" and "may already" signal a new case, so the risk is low. "A proposed replacement importer" would remove the doubt.

## 3. Protect these

| Example | What would be lost |
| --- | --- |
| Measurement dialogue (`design.md:76-101`) | It shows an explanation prompting knowledge the owner had not thought to offer, and a decision left open. The list of questions states the technique without showing that turn. An earlier draft settled the plot too soon, and the [participation review](docs/plans/engineering-knowledge/material/design/participation.md), finding 2, caught it. Keep the closing interpretation. |
| `report --attempt 42` (`323-334`) with the plan's version (`plan.md:286-291`) | It separates an agreed spelling and identity from incidental details. A retrospective cited in `design@methodology@technical-understanding` reports eleven gaps found by someone trying to implement a plan whose flags and output had stayed illustrations. The repetition is justified: Design settles the commitment and Planning carries it to an implementer. |
| Interrupted paid worker (`347-363`) | It shows why losing an answer differs from establishing that the work stopped. It also exposes evidence a simulated worker might supply and a real one cannot. |
| Reasons for keeping partial data (`235-245`) | The same decision can rest on diagnosis, obligation or preference. A new log answers only the first. |
| Selection command to handbook (`487-501`) | It separates consistency from convergence: a locally consistent change can preserve an unnecessary mechanism. It comes from this project's history, but the text explains itself. |
| Several readers, one comparison (`517-525`) | Every part succeeds and the arrangement still disappoints. That is hard to convey through the table alone. |
| Movement trial (`plan.md:41-66`) | A settled preference coexists with a failed requirement and an untested device. The [purposes review](docs/plans/engineering-knowledge/material/planning/purposes.md), finding F1, found that an earlier version left the failure unclear. |
| Incomplete query (`plan.md:419-425`) | A repaired link can strengthen a false premise. |

**A useful callback.** The trust table at `plan.md:142-146` reuses the movement trial without changing its premises, and it contrasts authority with applicability. Name the trial in the last row for readers who enter there: "The movement trial used only a keyboard. It tells us little about a game controller."

**Continuity across chapters.** Keep measurement uncertainty at `design.md:286-290`. Author explicitly follows it from Design into Recording (`author.md:232`), and Recording and Architecture use compatible versions. Changing it here alone would break that exercise.

**Short contrasts worth their space.** Keep the large migration beside the tiny rounding change (`design.md:57`), and the reserved benchmark beside local variable names (`570-572`). Each prevents a specific wrong inference, about size and about who decides.

## 4. Examples that could go or shrink

- **Negative variance (`design.md:378-382`).** Useful for numerical work and dispensable elsewhere. I lean towards keeping it because it asks what the owner should understand, beyond how to test. The fuller numerical reasoning already sits in the working notes and need not move into the chapter.
- **Cache freshness (`187-188`).** Investigation develops this fully. The one-sentence reminder works alone, so I would leave it.
- **Two old links (`plan.md:311`).** Earlier, one link names two targets. Here, two identical-looking links have different targets. Both are valid tests. Since no program can separate identical input without context, "distinguish or report" would avoid implying that it must guess correctly.

## 5. Keep for the record or the plan

- **Bring into Planning:** the single-transition condition from the working notes. It exists only in a plan that will retire, and it limits what the migration example teaches.
- **Keep with this plan:** the table of migration premises above, as a concrete test of the new rationale on scattered settings. The rationale already explains the general problem, so the design record needs no new subject.
- **Already covered:** the design record explains the reasons behind the handbook story, the premortem and the example commitments. The chapters need no added provenance.

## Coverage and limits

- **Read in full:** the published Investigate, Design and Planning methods, both governing design files (`participation.md`, `planning-and-implementation.md`), and the plan's `design.md`, `planning.md` and `across-methods.md`. I also read the earlier reviews of participation, technical design, premortems, readiness, purposes, boundaries, unfinished work, retirement and consolidation.
- **Read in part:** Author, Recording, Architecture, Test Oracles and Implementation, where they share a setting or govern examples. I compared authored sources with the published pages for both chapters and found only maintenance comments, link forms and command substitution. I followed the relevant commits.
- **Trials:** I tried the main passages on paper with and without their examples. I read the chapters before the rationale, but the assignment had already told me to look for altered premises, so this was not a cold reading.
- **Observed and predicted:** the wording, premise differences and history are observed. The misreadings and the benefit of the proposed wording are predictions. No worker was tested on either version.
- **Not checked:** I had no transcript, so statements about what the owner agreed rest on the plan and design record. I ran no gates or `cargo klarch check`, and changed no files.
