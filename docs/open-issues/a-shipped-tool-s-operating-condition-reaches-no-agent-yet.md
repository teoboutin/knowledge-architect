---
kind: deferred
---
# An operating condition of a shipped tool has no installed text that delivers it to the agents that run the tool

## Summary

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

`design@knowledge-architect@shipped-tool-operating-condition-is-an-ask` makes an operating
condition of a tool knowledge-architect ships an ask of a target project, stated by the tool's
operating conditions head and listed by the setup skill and the tool's README. No tool states one
yet, so two questions are left to the design that writes the first: how the setup skill reads such
an ask, and which installed text delivers it to the agents that run the tool.

## Details

### What

- The setup skill lists the asks, per design / agent-skills / asks-stated-in-installed-text, and
  verifies each at adoption where it can. An operating condition, such as "no other process writes
  the refs a command rewrites while it runs", is a property of how an agent uses the tool during the
  work, which no check at adoption can verify.
- The agents that run the tool read the installed skills, not the setup skill once adoption is
  done, nor the tool's README unless a skill sends them there. No installed text names where they
  meet a tool's operating conditions.
- No operating conditions head of a shipped tool exists:
  `design@knowledge-architect@no-root-operating-condition` states none for every tool, and no
  Component's design home holds one.

### Why it matters

An ask that reaches the adopter at setup and no agent at the moment it runs the tool is followed by
no one, and `goal@serves-one-kind-of-project` guarantees the tool's working only as far as a project
follows its asks: a project whose agents break a condition they were never shown loses that
guarantee without being told.

### Trigger

The design discussion that writes the first operating conditions head of a Component whose tool
knowledge-architect ships: its own work states the condition, so it decides where the condition is
delivered and how the setup skill lists it.
