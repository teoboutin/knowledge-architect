---
kind: observation
---
# High memory use during investigation of a long session

During a review of implementation gaps the kernel killed a klarch
process using about 6.6 GiB of anonymous resident memory. The worker's
recent commands included transcript listing. The system was also under
pressure from other work, including large project files on tmpfs.
We have yet to establish which invocation held that memory or how
much of it any particular transcript accounted for.

## Leads

Trace whether listing sessions retains full conversations or parsed
tool results when it only needs metadata. Measure peak usage under
a memory limit with synthetic long sessions, varying the largest
event and total size separately. Keep the fixtures on disk.
