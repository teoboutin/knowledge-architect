---
kind: defect
---
# The git library decodes a path in places, so a name that is not UTF-8, or that holds a backslash on Windows, loses its answer

A path should stay as Git's bytes, per `design@git@a-path-is-bytes`. Three cases depart from it. Each answers for another name, or for
none, without an error.

| Where | What happens |
| --- | --- |
| `ignore_query` of `path@git@src/listing.rs`, on every system | A tracked `re\xffad.md`, which `entries` lists byte for byte, is asked about as `re\u{fffd}ad.md`. A reviewer reproduced it with git 2.53.0, through the public API. |
| The listings outside Unix, in `as_path` of `path@git@src/invocation.rs` | A name that is not UTF-8, committed on Linux, is listed with a replacement character. `blob_bytes` then finds nothing for it. Read in the code, not run. |
| `path_bytes` in the same file, on Windows | `notes\b.md`, committed on Linux, is asked for as `notes/b.md`. The bytes are those of that other file, or none. Read in the code, not run. |

Outside Unix, the bytes of such a document reach no check, against `principle@answers-show-their-limits`.

The checker's walk refuses a name with `\` before it asks for the bytes, and reports it. The exception is a name that a
`skip-files` row keeps. On Windows a row for `notes/b.md` keeps `notes\b.md` too, since a path is compared by its
segments.

## Leads

- Let `ignore_query` build the query from the path's bytes.
- Outside Unix, make such a listed name an error, or hand it to the caller as a name that Git answers for.
