---
kind: todo
---
# `worklist` reports no slice audit's work above half its bound

## Summary

`klarch worklist` prints the word count of the work under `--titles` and `--out`, and compares it
with nothing but its bound of 40000 words. A work above 20000 words at a slice's design audit, which
`issue@agent-skills@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound` watches, is
reported by nothing.

## Details

### What

`path@query@src/worklist/write.rs` and `path@query@src/worklist/titles.rs` print "the work holds
<n> words, which leaves <m> of the <bound>-word bound". No notice names a work above half the bound.

### Why it matters

By condition 1 of the tripwire standard, a firing a script can compute is a check, not a tripwire:
the question issue above stays open until a session reads the count at two audits, where a notice
would report it at the audit that meets it. The notices of `worklist` are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, so a new notice changes no named
form; a session acts on it, so it takes the changelog entry that head owes for a change of what
agents do.

### What would close it

A notice of `worklist --out` naming a work above half its bound, decided under the design skill,
with its changelog entry; or the question issue closing as answered,
which leaves the notice no doubt to report.
