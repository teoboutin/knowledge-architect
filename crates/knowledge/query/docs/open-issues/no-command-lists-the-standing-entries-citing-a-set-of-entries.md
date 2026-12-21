---
kind: opportunity
---
# No command lists the texts that cite any of a set of entries, nor names the entry that holds each citation

`show` prints the file and line of every reference to one entry. It does not name the entry that
holds the reference, and it takes one entry per call. When several entries change, the reader must combine those
results and identify each enclosing entry by hand. A changed premise
can invalidate a citing sentence even when all references still resolve.

## Experience with earlier tools

The owner-authority milestone had two routing reviews find a citing
sentence made false by a change that kept its slug. The retired worklist
command marked entries citing a seed during search. That helped one
consumer of this information. A maintainer asking what a change affects
can still use the same relationship independently of search.

Three earlier reports illustrate the manual work.

- In the 2026-11-02 component split retrospective, C1 reported running
  `show` on 19 decisions in a loop and grouping files by hand.
- In the 2026-11-12 thaum triggers design retrospective, C4 reported
  scripting 20 rows of citing texts from repeated lookups at version
  0.9.0. That session suggested listing just the referencing paths.
- During thaum's upgrade to 0.8.0 the session and three reviewers wrote
  scripts mapping lines to their enclosing level-three headings to
  identify which decisions cited rejected alternatives. See the intake
  of 2026-10-24. The check in `design@check@orphan-rejected-entry`
  illustrates the same mapping for a narrower purpose.

## Why it matters

A contributor can overlook an affected explanation or spend time
rebuilding a mapping already implicit in the model. A method source or
Rust comment may have no enclosing entry. Its file and line still matter.

## Leads

Compare accepting several targets in one lookup with deriving them
from changed subjects in a revision range. Preserve the target each
site names even when grouping results by enclosing entry. A test could
combine two citations in one subject with a comment outside any subject.
See `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
