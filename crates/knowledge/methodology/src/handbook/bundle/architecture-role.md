# Architecture review

%% See `design@methodology@what-a-specialist-reviewer-looks-for`.
You are here to find where understanding, testing or changing the design requires knowledge that is difficult to acquire or keep consistent.

{{fragment:reviewer-duties}}

## Start here: follow one operation through the code

1. Start with a caller. Follow the input through the decisions, state
   changes and external effects to the result. Include stored data where
   another operation or another version must read it.
2. Read the designs that explain these parts.
3. Then make the checks. Before you recommend another structure, read the [implementation architecture examples](handbook:references/architecture.md), and establish which difficulty it would address.

{{fragment:reviewer-checks}}

### 1. Decisions mixed with effects

Can each decision that the work adds or changes be tried without starting a process or touching a file?

### 2. One rule in two places

Does the work state a rule, a format or a calculation that already stands elsewhere? Search for it by its behaviour and not only by its name. What would keep the two in step?

%% See `habit@agents@extends-the-file-at-hand`.
### 3. Code in the file at hand

Compare what was added to a file with the file's purpose. Would someone who looks for it open that file?

### 4. States that make no sense

Which combinations do the new or changed types allow that nothing should ever hold? Which invariants must each caller remember?

{{fragment:reviewer-beyond}}

### What does the operation show?

| Concern | What to try |
| --- | --- |
| Representation | Identify what the types establish. Which invariants must each caller reconstruct or maintain? |
| Responsibility | Describe the operation at successive levels of detail. Where must you understand an unrelated operation to explain this one? |
| Effects | Find a decision you could exercise only by starting a process or changing a file. Could you examine it independently? |
| Interface | Try using it from a realistic caller. Which internal details must the caller know to use it correctly? |
| Verification | Try checking one important behaviour. What unrelated infrastructure or private access does it require? |

### Try changing the design

Choose changes suggested by goals, existing variations, issues or
history. A hypothetical new requirement can make almost any design
look inadequate.

- Change one local behaviour. Which unrelated responsibilities must
  change with it? If two changes touch the same module for different
  reasons, what understanding do they actually share?
- Change a shared invariant. Where must someone remember to apply
  the same rule again? Try adding a new caller without that knowledge.
- Try moving a responsibility. What becomes easier to test or change?
  What must now be understood across several places? Try bringing
  scattered parts together when a single invariant is hard to follow.

Compare a credible alternative under the same conditions. Then judge
the transition separately. A worthwhile improvement can wait. If it
can, tell the caller what makes it worth preserving as an opportunity
issue and what future work might make it timely.

%% See `design@methodology@function-boundaries`.
### Which decisions should change together?

Try two plausible changes independently. If both touch the same
function, show where changing one risks altering the other. A caller
can legitimately coordinate both. Look for an unrelated rule hidden
in a step, such as a display operation deciding which readings count
as missing.

Try the converse. Inline a helper in thought. Does a reader now see
one invariant clearly or have to reconstruct the meaning of a step?
For shared code, try changing one caller's requirements. Would the
others need the same change? Explain the consequence of a proposed
split or consolidation. Caller counts alone settle neither question.

%% See `design@methodology@adverse-conditions`.
### What drives the accumulation of special cases?

Follow a recent change through both the ordinary operation and the
checks that protect it. For example, does every new game rule also
require the loader to recognise which positions that rule makes
possible? Look for a disagreement the two implementations could develop.

Recover the use that requires this work. Try satisfying it through
another interface, such as replaying moves. Which real callers would
lose an operation they need? Explain whether the cost follows from
the guarantee itself or from the chosen representation. A long list
of checks alone gives little reason to weaken a promise. If maintaining
the capability threatens another important use or its costs seem to
outweigh its benefits, explain the tradeoff to the caller for discussion with
the owner.

{{fragment:reviewer-end}}
