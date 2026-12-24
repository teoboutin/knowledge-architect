The vocabulary guidance is sound and the record supports its main direction. I found two points worth fixing in the guidance and one in the record's citation. None requires a redesign.

### 1. The guidance omits the trap that caused the Ventus failure (moderate)
`.knowledge-architect/handbook/methods/design.md:146` sends the designer to "the project record" first, listed on a par with earlier tools and interfaces.

- **What went wrong in Ventus:** the design took its vocabulary from the project record. The cited analysis says the session "took the goals' generic word for what a study produces as its protocol vocabulary", and that goal words were generic on purpose.
- **Where the lesson is now:** `participation.md` keeps it ("A good word for a broad purpose can hide a distinction an interface needs"), but the delivered method doesn't.
- **Consequence:** a designer who finds "result" in a goal can follow the paragraph, see no repeated qualifications and keep the word.
- **Possible repair:** say that goals may use deliberately broad words, and check those words against the interface or the system being replaced.

### 2. "Readers" is undefined when audiences disagree (moderate)
I tested the guidance on "artifact" in a public "verify artifacts" command:

| Reader | Likely expectation |
| --- | --- |
| User of the earlier Ventus tool | The outputs declared for checking |
| Software engineer | Any build or run output |
| Scientist | A spurious feature in the data |

- **What the text gives:** lines 146–147 favour keeping the term. Lines 152–156 accept a term from either field, then prefer a precise phrase if it "suggests the wrong behaviour". They don't say for whom.
- **What can go wrong:** a designer could keep "artifact" because engineers recognise it. They could also replace it and repeat the loss the owner complained about.
- **What the record adds:** it says to check usage "among the intended readers" and warns that an unfamiliar name makes every user learn a translation. Neither point reached the method.
- **Possible repair:** name the intended readers. Where their expectations conflict, keep the familiar word with a qualifier or definition, such as "artifacts declared for checking". Treat dropping an established user term as a consequence to discuss with the owner.

### 3. The Ventus citation is ambiguous (minor)
`participation.md` cites "The 1 December Ventus retrospective (W1 …)". At `1c59b37d8^` there are four Ventus files with that date, and each has a W1. The matching one is `2026-12-01-ventus-setup-to-protocol-design-klarch-workflow.md`. The same wording is in the plan's `design.md:125`.

That analysis supports the lost distinction and the generic goal wording, but never uses the word "artifact". The record correctly attributes that word to the owner, so keep the two sources separate.

### What holds up
- **Slot and lease example:** removing it is a small loss. `prose.md:26` still teaches the distinction, though not that ending a lease can discard edits while keeping the build cache. The new section now has no worked example, and one short "artifact" case could fix that and point 2 together.
- **Names and types:** separating a useful name from a distinct type is clear and agrees with the record.
- **Delivery:** the new section's wording is the same in the source and the delivered handbook.

### Limits
This was a read-only check of the staged text against HEAD, the plan and the cited analyses. The reader expectations in the table are my judgement, not observed usage. I didn't read the owner's conversation or the Ventus tool, and I ran no gates.
