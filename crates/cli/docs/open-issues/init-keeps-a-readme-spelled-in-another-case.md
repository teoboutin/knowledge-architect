---
kind: defect
---
# `init` keeps a README spelled in another case, and the check then calls it missing

Nobody has reported this. It would name a wrong cause to someone using macOS or Windows for the first time.

On a disk that ignores case, `init` should find `Readme.md` where it wants to write README.md, and keep it. The check compares with
the spelling in Git's listing and would then report README.md as missing. We read this in the code of `owed_documents` in
`path@cli@src/create/command.rs` and have not tried it. `init` could name the file that differs by case alone.

Try it on macOS or Windows before repairing it. The disks we develop on tell the two names apart, so there `init` writes README.md beside
the other file, and a test there would never reach the case.
