---
kind: todo
---
# A project cannot reuse our bundling passes to ship its own skills through its binary

## Summary

The owner reported interest in reusing the assembly of versioned agent instructions in other
projects. A project can supply additions to klarch under `design@methodology@project-additions`.
Shipping skills with another project's own binary remains a separate use case.

## Details

### What

Start with a consumer that ships a command-line tool. Its users need the instructions for
the version they pin. The owner reported that ordinary harness plugin marketplaces did
not provide that guarantee. Check that premise again when designing the utility.

Decide whether the tool's build script needs a library that accepts an in-memory source
tree, assembles files and returns source locations for diagnostics. Determine how the
caller supplies its prefix, layout and substitutions. Consider whether assembly can stand
alone without the checker's Git, ownership and repair policies. If the tool also installs
files, address local edits and obsolete outputs under `design@create@setup-ownership`.

### Why it matters

Each tool implementing its own assembly has to maintain the link between instructions
and tool versions. Under `design@knowledge-architect@shared-product-scope` shipping the
generic part depends on the owner taking it in. Interest in reuse leaves the scope open.

### What would close it

Settle the distribution use case with the owner. If taken in, record the supported
interface under `design@knowledge-architect@this-repository-s-consumer-interface`,
argue the purpose of any new Component in the root design and implement the agreed
utility. Demonstrate another project's build using its own content and configuration.
Otherwise record the owner's decision against pursuing the utility.

### Leads from the Component split

The owner left the implementation open. To recover the original example, read the
parent of “Retire live installation and prefix-based deletion”. In that tree the
agent-skills crate's build.rs and src/render.rs handled comments, section slugs,
fragments, snippets, substitutions, workflow names, source views and install paths.
The crate generated `FILES` and `SNIPPETS`. Its build script and the maintenance
command included the renderer directly. The installer in check assumed this project's
prefix and import paths. Those passes and the installation API have retired.

The proposal separated a published `bundle` crate from the content crate and kept
installed-file comparison in the checker. The owner also suggested investigating
comparison in the bundler and a small shared model for skill structure and validation.
The owner reported that mismatches rarely arose in practice and expected version
changes to be the occasion to check them. Reassess that premise for a new consumer.

The owner raised a further case in the per-crate changelog discussion. A project
may ship skills solely for its users, leaving no local copy to check for references.
The owner expected tests with agents to justify a local installation even then.
Verify that expectation before requiring one.
