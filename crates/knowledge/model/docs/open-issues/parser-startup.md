---
kind: observation
---
# Failure to start the Rust parser could silently remove citations

`design@model@a-failed-parse-is-loud` depends on reporting failure
to read a document. In `path@model@src/source/rs.rs` the parser can
instead return no tree at all. Failure to load the Rust grammar takes
that path. The caller returns an empty default result without reporting
a parse problem. That differs from an error node in a returned tree.

This is a reading of the source. We have no reproduction with a
supported dependency combination. Check what happens when an adopter
resolves the parser and grammar separately across an upgrade. If the
combination can build and fail at runtime, the whole record could
appear to have no incoming citations from Rust.
