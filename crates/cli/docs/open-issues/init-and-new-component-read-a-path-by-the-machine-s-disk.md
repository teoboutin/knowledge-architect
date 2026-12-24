---
kind: defect
---
# `new-component` refuses an absolute path that goes through a link, and `init` keeps a README spelled in another case

Nobody has reported either. Both would name a wrong cause to someone using macOS or Windows for the first time.

## An absolute path through a link

`klarch new-component /link-to-project/v` says that the directory is outside the project, although the link leads to the project.
Reproduced on Linux on 24 December 2026. The system gives the working directory without links, and the argument is
compared with it as it was typed. On macOS /tmp and /var are links, so an ordinary absolute path there would do it. A relative path works.

Comparing the nearest existing parent of both paths, with links resolved, would repair it.

## A name in another case

On a disk that ignores case, `init` should find `Readme.md` where it wants to write README.md, and keep it. The check compares with
the spelling in Git's listing and would then report README.md as missing. We read this in the code of `owed_documents` in
`path@cli@src/create/command.rs` and have not tried it. `init` could name the file that differs by case alone.
