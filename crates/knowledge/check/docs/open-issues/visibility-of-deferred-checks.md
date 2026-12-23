---
kind: question
---
# Should a passing check identify outstanding migration work?

With `legacy-records = true`, a contributor can see a clean verdict
while hundreds of design subjects still lack internal headings. On the
tree integrated in PR 172, the investigation found 562 such findings
when it disabled compatibility mode. That run stopped before later
checks. `check` now goes on past a missing heading, so turning the setting off
for one run shows whether other repairs remain. On this repository
on 23 December 2026 there were none beside 294 missing headings.

Compare `klarch check` and `klarch migration` on a project using the
window. Would someone relying on the first alone understand the limits
in `design@check@meaning-of-a-pass`? Consider whether a brief indication
of the active window and the inventory command would help. Repeating
the full backlog on routine checks could hide new findings.
