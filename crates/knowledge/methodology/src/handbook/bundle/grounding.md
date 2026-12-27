# Preserve evidence another contributor can use

%% See `design@methodology@reuse-investigations`.
A reader may use a finding to answer a different question from yours.
What would they need to know to decide whether it applies? Start
with the source and the limits of what you established. See
[recording](handbook:methods/record.md) for deciding when to give
a finding its own account.

## What would a later reader have to guess?

Try explaining the finding to someone about to use it on different
inputs or extend it to a new case. Use these questions to find what
they would have to guess.

| Concept | Question for the writer |
| --- | --- |
| Question | What were you trying to establish? |
| Source | Where did the information come from? Which passage, revision or witness could a reader consult? |
| Circumstances | Under what conditions did you obtain it? |
| Method | How did you examine the source or produce the observation? |
| Observation | What did you find? |
| Interpretation | What does the evidence suggest and why? |
| Limitations | Which cases or competing explanations remain open? |
| Reproduction | How could someone obtain comparable evidence? |
| Applicability | Which differences could change the answer for another use? |

Choose headings that help readers find their way through the account.
Several questions may take only one sentence to answer.

## What could a later reader mistake for a stronger claim?

**Reading a specification.** Identify the edition, passage and relevant
exceptions. Distinguish the stated requirement from your interpretation
of how it applies to a particular input. If you read a summary, give
the source you actually consulted.

**Reporting an observation.** Suppose an operator says imports sometimes
stall after a restart. Preserve which runs they remember and how they
recognised the stall. If you suspect a stale lock, say what suggests it
and what evidence would distinguish it from a slow recovery. A reader
can use the report while the cause remains open.

**Extending a measurement.** Keep the workload, method and result
together. If the next version uses a different reader, the original
timing still describes the earlier run. Explain which comparison would
make a claim about the new reader meaningful. If you discover that
the timer omitted part of the original operation, correct the account
and revisit conclusions that depended on the measurement.

## Give a finding an address

%% See `design@knowledge@grounding-subjects`.
Choose the component whose contributors will need the evidence.
Look in its docs/grounding/README.md or run
`{{command}} show register@<component>@grounding` with its anchor.
If the directory is absent, create it with a README.md.

Suppose the component studies measurements. To add an area in
instruments.md, put a bullet like this in the README after its
level-one title and any shared introduction. Substitute the anchor.

```markdown
- `grounding-area@<component>@instruments` covers sampling and calibration.
```

Give instruments.md its own title, then introduce the findings.
For example, here is a hypothetical trial.

```markdown
# Instruments

We captured the live CSV export from a Model L logger running
firmware 2.4 at one sample per second during a bench test.

## How the logger represents a missed sample `subject:missing-samples`

### Disconnecting the probe

We disconnected the probe for one sampling interval. The logger
wrote the time with an empty value field. On reconnection the next
row held a number.

### Only the live export was tested `tag:applicability`

We have yet to check what the archive export does with the gap.
```

Give each subject a unique identifier within the component's grounding
register, using at least two hyphenated words. Include at least one
internal heading. The optional applicability tag draws attention to a
condition someone reusing the finding should examine.

To subdivide an area, replace its file with a directory of the same
name and a README.md listing its children in reading order. Start
each bullet with the complete area citation, for example
`grounding-area@<component>@instruments/loggers`. Put shared context
before any navigation bullet or second heading so readers inherit it.
Keep supporting files under material/ alongside the map. A path
citation can lead readers to a raw capture without treating it as
part of the checked prose.

Try `{{command}} show grounding@<component>@missing-samples`.
Would someone opening that subject alone know the limits of the
observation? Add any missing qualifications there.

%% See `design@knowledge@direct-reliance`.
If a finding depends on another finding, say which one. Suppose you
compare two stations by counting missing samples. The comparison
depends on how the logger represents a gap. In the comparison subject
you can write a bullet at the left margin, substituting the component
anchor in the citation.

```markdown
- `relies-on` `grounding@<component>@missing-samples`
  We counted empty fields as missed samples in both live exports.
```

Keep the marker and citation alone on the first line. An optional
explanation continues on lines indented by two spaces until a blank
or unindented line. If you have several reasons for relying on the
same finding, explain them together.

Open the comparison with `{{command}} show`. It should bring the
live-export qualification to your attention. Readers see the titles
of applicability sections of direct grounding premises. Open the
evidence itself to judge the limits. An ordinary citation can point
to a useful comparison without declaring such a dependency.

When splitting a survey, follow a citation to each new account.
If it says “the same version”, can you see which one? Check the
passages that used to cite the survey too. A paragraph might draw
on several findings even if it named the file only once.
