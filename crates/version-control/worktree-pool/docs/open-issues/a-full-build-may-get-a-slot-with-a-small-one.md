---
kind: opportunity
---
# An agent that builds the whole project may get a slot that holds almost nothing

A take hands out the lowest free number, whatever that slot has built. An agent about to build everything can so get a
slot with a small build and wait, while a full one stands free. The owner raised the need on 5 December 2026:

> adversarial reviewers will build the whole project, while others might need only the checker. Maybe a separation into
> whole builds vs partial builds would do.

## What we had

Version 0.12 let an agent give a kind of work, and a slot last used for the same kind was tried first. The review
instructions explained it until 17 December, when the handbook replaced them without mentioning it. Until then 19 of the 42
agents that built everything here gave a kind, if we take those named as adversarial readers for the ones that built everything. Counting
all agents, it was 23 of 597 before that day and 5 of 282 after, the latter with a word that separated nothing.
The option was removed for 0.13. On 24 December the owner learned that agents had no longer been told of it, and agreed to leave it out of
that release and keep the need here.

On that day the builds in our slots ranged from 0.2 GB to about 15 GB. Nobody has measured how much time a better choice saves.

## Leads

- Let a take choose by the size of the build, which `worktree list` already measures. An agent that builds everything would
  get the largest free one, and others the smallest. Someone still has to say which is wanted.
- Bring kinds back and explain them in the review method. An agent then has to pick a word, and it means something only within a
  project.
- Compare the time of a first full build in a small slot and in a full one before choosing. A slot
  whose build is old may have to compile most of it again anyway.
