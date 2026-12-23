# Choosing structure and preserving meaning

Operation `0a3539e73af153e9726259502fe4fe10`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 68da6f217, compared with 75a95ecde.

The three approved points (Q1326–1328) are all present, and both generated declarations match their sources. I found one regression worth fixing before relying on this wording, and one weaker omission.

## Findings

### 1. The edit deletes the argument for mechanical conventions, which the owner agreed to keep (demonstrated omission)

**Location:** `principle:structure-for-judgement`, third paragraph, in `reading-explanations.md` and `docs/principles.md`.

**What was removed:** "Where a convention can prevent a mistake or make it detectable, weigh the saving across later uses against the work of maintaining the structure."

**What replaced it:** "Checking each convention by hand can leave a reviewer less able to notice a missing premise elsewhere." This describes a cost but never says what to do about it. The only weighing left covers identities.

**Why it matters:**
- Q1248 asked to preserve accumulated small judgements "as a central argument for mechanical structure", adding that a convention can be worthwhile even when each mistake it prevents looks minor. The owner agreed (transcript L91442, L91451).
- In Q691 (L63915) the owner said delegating that responsibility to a tool "is why the checker exists".
- Q1326–1328 were presented as strengthening the existing principles. Nothing in that exchange retires this argument.

**Concrete case:** someone is deciding whether the checker should enforce a spelling that reviewers now police by hand.
- The new paragraph can be read as "conventions burden reviewers, so have fewer of them". The agreed conclusion was to let a tool carry the burden.
- `principle@preserve-opportunities-for-judgement` asks for stronger reasons as a requirement's recurring cost grows. The deleted sentence supplied the counterweight.
- I searched the principles, Knowledge design and handbook methods for this argument and found no equivalent. The conventions principle still explains why to choose a single spelling. "Why check the declaration?" covers malformed declarations only, and it is not in the generated principles page.

**Possible repair:** restore the sentence after the new one. The two are compatible.

### 2. The identity paragraph omits why leaving identities optional fails (partial omission)

**Location:** the paragraph beginning "When readers need to cite an item independently".

**What is missing:** the owner's Q692 argument starts with "If optional, no one bothers", and the workaround follows from that. The new text begins at the later citation and never says that optional identities tend to go unwritten.

**Concrete case:** a designer could run the suggested trial, see the problem, and settle on "optional, but add one when citation seems likely". That is close to the option the owner rejected for groups in Q692. The plan does mention "before leaving identities optional", but plans get retired.

**Uncertainty:** weighing the cost is reasonable for a general principle, because Q692 ruled on groups only. The gap is the missing premise, not the lack of a mandate. One clause saying that authors rarely add an optional identity before someone needs it would close it.

## Minor points

- **Scope of the conventions principle (risk, not a defect).** The edit drops "For a distinction the model already carries".
  - Q697 limited the stronger-form rule to several representations of the same target. The new test says "a distinction the author intended".
  - Read alone, that could justify new syntax for a distinction the model does not recognise. Q1327 says such a distinction must first earn its place.
  - The neighbouring principle covers this, but nothing here points to it. A short qualifier or citation would be enough.
- **Line wrapping.** The reflow under "Does a reader need to address this part independently?" leaves a stub line, "the step apart from the method." It has no effect on meaning.

## What held up

- **Q1327** is faithful. It separates connections authors already express from new distinctions, and asks what the latter add beyond the existing record.
- **Q1328** uses the agreed wording. The file-versus-subject example keeps whole-file citation legitimate, as Q697 intended.
- **Numbered steps:** the identity paragraph applies only when readers need to cite an item independently, so it does not conflict with the advice against giving every step an identity.
- **Plan:** it places the points in the right principles, and the two remaining questions carry over unchanged.
- **Checker:** `cargo klarch check` passed with no findings. That covers structure and generated copies, not meaning.

## Coverage

I read the full diff, the surrounding design file, the recovery notes for this area, and the owner exchanges behind Q691–692, Q697, Q1247–1250 and Q1326–1328. I also compared the earlier principle wording at `f08f7f97d` and `64a2423b9^`.

I searched the transcript by term rather than reading it all, so a later ruling phrased differently could have escaped me. I did not run the file-link versus subject-citation example, or test the wording on a fresh reader. I made no edits.
