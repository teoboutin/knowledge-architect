---
kind: opportunity
---
# Explain how to set up CI and weigh the trade-offs

A team adopting the shared development workflow may want continuous
integration without already knowing which jobs should block integration,
what a release requires or how to avoid rebuilding every dependency on
the first run of each proposed change.

## Context

The owner wants a dedicated handbook reference that develops the
reasoning behind this project's setup. A contributor integrating a
change needs the chosen procedure. A maintainer deciding how to
configure CI needs alternatives and their consequences. The latter
can use GitHub Actions as a worked example even when the shared
procedure assumes no particular host.

## Leads

- Start from the small example in `path@create@src/scaffold/ci.yml`
  and explain what a project gains from keeping its gate definitions
  together. See `design@create@init-writes-no-ci-workflow`.
- Compare blocking jobs, early feedback from additional platforms
  and checks at release. What happens when a runner is unavailable?
  See `design@knowledge-architect@blocking-jobs`,
  `design@knowledge-architect@other-systems-on-each-pull-request`
  and `design@knowledge-architect@release-platform-check`.
- Trace a cache from a build on the main branch to the first run on a
  pull request and subsequent runs. Explain which inputs invalidate
  it and when maintaining it costs more than rebuilding. Start with
  `design@knowledge-architect@weekly-cache-fill-on-main`.
- Check the current workflows and verify host behaviour before
  generalising the rationale. Identify which results a contributor
  must wait for and how to recognise the relevant revision. Keep
  repository-specific commands and permission to merge local.

Make the reference discoverable when setting up CI and when reconsidering
a slow or unreliable setup. See
`issue@methodology@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`.
