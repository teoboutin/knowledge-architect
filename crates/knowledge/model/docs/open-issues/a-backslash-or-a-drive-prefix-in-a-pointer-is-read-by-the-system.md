---
kind: defect
---
# A pointer or a manifest row holding a backslash or a drive prefix is read by the system's rules, so it passes on Windows and fails on Linux

Windows takes `\` for a separator, and Linux takes it for a character of a name. We hand such a path to the system without
looking at it, so one tree gets two verdicts. Someone can write a citation on Windows, see it pass, and see it fail in CI.

| What is written | On Linux | On Windows |
| --- | --- | --- |
| `path@<one>@src\x.rs`, or a link to `src\x.rs` | Reported as missing | Accepted. A reviewer saw this on Linux with a standard library whose separator is `\`. |
| `path@<one>@C:/x.rs` | Reported as missing | Read as that absolute path. The question whether Git ignores it then fails, which stops the run. Read in the code, not run. |
| `a\b` as a path in the manifest, such as a component or a row of `[walk]` | One name | The path `a/b`. Read in the code, not run. |
| `C:/x` as such a path | A relative path | Refused as not relative to the project. Read in the code, not run. |

`refused` of `path@model@src/resolver.rs` splits a pointer at `/` alone. `normalise_one` of `path@model@src/manifest.rs` reads a row by
the rules of the system. `design@model@unportable-names-refused` refuses a file whose name holds `\` and says nothing of a pointer to one.

## What is to be decided

Whether we refuse `\` and a drive prefix in a pointer and in a path of the manifest. We left the refusal out when we ported the gates to Windows,
for these reasons:

- On Linux it adds nothing for a pointer. A document that passes there holds no such pointer that resolves.
- A `skip-files` row is how a project on Linux keeps a file whose name holds `\`. Refusing `\` in rows takes that away.
- It makes the check of past commits stricter.

## A directory in the place of a document

On Linux, a tracked document replaced by a directory gets a finding that says so. We assume that Windows answers such a read with “Access is denied”.
`unread` of `path@model@src/model.rs` would then give the repair for a file that the user may not read. A test has to run on Windows
to settle it.
