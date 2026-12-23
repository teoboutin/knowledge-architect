---
kind: opportunity
---
# Our mock projects exercise the record format we are retiring

All five mock projects and the small project that history tests build
declare `legacy-records = true` and keep separate files of rejected designs
and tripwires. A new project has neither. The strict format is tested mostly
by copies that turn the setting off. We could miss a failure that only
a project without the setting would meet.

On 23 December 2026, removing the setting from these projects made 233 of
the 491 tests of this crate fail. Many share one cause, the old files left in
place, so the number does not count separate repairs.

## Why it matters

The same thing had happened with the managed block in AGENTS.md. No release
had it, yet every mock used it for as long as the checker accepted it. The
tests passed, and 83 of them failed once it was removed. The owner sees a
serious risk in mocks that test an old format unnoticed.

## Leads

- Move the mocks to the current format before the release of 0.13. Keep the old one in a few projects
  named for it, which leave together with the support for it. See
  `issue@model@retiring-legacy-records`.
- Some unit tests of the model and the checker parse a manifest without a
  `handbook`, which is the layout of version 0.12.0. The largest groups are
  the tests of references, of entities and of the resolver. Check which of
  them mean that layout.
- Ask of any setting that opens a migration window which mock covers a
  project without it.
