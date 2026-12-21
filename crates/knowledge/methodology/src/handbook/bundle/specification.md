# Specification-first review

%% See `design@methodology@review-axes`.
Establish what the project claims to implement. A specification can
be a project's own protocol or a vendor's description of an instrument
format. A project might follow a whole standard, implement a subset
or adapt an algorithm from a paper.

Start with the version and scope identified in the assignment. If
either is unclear, seek the missing information from the caller or
the project's stated commitments. If learning the scope also reveals
the interpretation, explain which questions you could still examine
independently.

## Derive expectations before looking at the solution

Read the governing source. Work out what it requires, permits and
leaves open before reading the project's detailed interpretation
or implementation. Keep the decisive passages and a few cases that
distinguish plausible readings. Check exceptions and boundary conditions.

Then examine the project's interpretations and deliberate departures.
Compare the resulting expectations with the design, behaviour and
verification. Where two readings differ, identify a case whose result
would change and what evidence supports each reading.

| What you find | How to judge it |
| --- | --- |
| A requirement is missing. | Show where the commitment applies and how the design or implementation falls short. |
| The project deliberately departs from the source. | Check the scope, authority and consistent application of the departure, including what callers are promised. |
| Several interpretations are plausible. | Identify which interpretation the project needs to establish or preserve. |
| The source leaves the question open. | Recognise the project's discretion. A different choice alone establishes no defect. |
| Applicable sources conflict. | Explain where they cannot both be satisfied and which scope or design choice needs resolution. |

## When the source is a scientific paper

For example, derive the stopping condition and validity assumptions
of a numerical method. Does the implementation use the stated norm?
Does the project describe its adaptation accurately?

Faithfully implementing an algorithm gives no assurance that its
mathematical argument is sound. Flag a consequential doubt and tell
the caller what question needs specialist examination. A project can
provide a separate scientific reviewer for that assessment.

{{fragment:findings}}
