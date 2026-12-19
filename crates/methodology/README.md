# knowledge-architect-methodology

The internal library builds the committed handbook. Read
`path@methodology@src/handbook.rs` for the assembly logic and
`path@methodology@src/handbook/bundle/methodology.toml` for the shared
catalog. Project guidance comes from the editable sources declared in
`path@agent-config@handbook-src/methodology.toml`.

## Authoring

Edit a shared method, reference or worker brief in the bundle. To add
a page, declare its identifier, description and source in the catalog.
Include the source in `bundled()`. Each document must be declared.
The same assembly checks apply to project sources. For project additions
and authoring syntax read the handbook reference.

The assembler accepts two sets of source texts and the pinned command.
It expands fragments, applies project additions and resolves handbook
links before returning one complete edition. It performs no filesystem
operations. Setup, generation and checking select inputs and handle
publication. Run `cargo klarch index` after rebuilding with edited sources.
Read the resulting methods and roles, including local additions.

## During the transition

The version one project reader and dynamic activities support earlier
callers until their retirement. The edition upgrade converts the older
inline additions into editable files. Keep migration independent of
live worker execution.

The Workflow entries through 0.12.0 in the changelog were originally
published by knowledge-architect-agent-skills. They follow the methods
here to preserve release history for projects crossing earlier versions.
