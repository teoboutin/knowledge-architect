---
kind: todo
---
# The head on paths named to git with slashes misleads by its title, and names no source for its reading of git for Windows

## Summary

`design@git@paths-to-git-with-slashes` is titled "On Windows a path is named to git with `/`", while
its body keeps a pathspec argument in the system's spelling; and its premise that git for Windows
normalises `\` in a pathspec is "as read in its source", with no file and no version. Found by the
design-record auditor at the design audit of slice 1 of `milestone@plans@history-commands`, and
confirmed by an independent verification; the slice no longer writes into the head, so its
conforming step is not owed there.

## Details

### What

- The title states the rule for every path named to git; the body's last paragraph excepts a
  pathspec given as an argument, as `git_tracks` of `path@check@src/commands/mod.rs` and
  `refuse_ignored` of `path@create@src/command.rs` pass it. A session acting on the title would
  spell those with `/`.
- The premise "git for Windows normalises `\` there, as read in its source" names no file, function
  or version, unlike the same head's reading of `verify_path` in git's read-cache.c at git 2.53.0.
  Neither the commit that wrote the head nor the spec it came from names one.
- The retitle the auditor drafted, which narrows the title to what the body states: "On Windows a
  path named to git in its input or in an object name is spelled with `/`".

### Why it matters

A title that states a wider rule than the body is read as the rule by a session that reads titles
alone, as the record search's seed review does; and a premise with no source cannot be checked
again when git for Windows changes, against `goal@design-is-recorded-with-its-arguments`.

### What would close it

The head retitled to the body's rule, and its premise given its source: the file and the function
of git for Windows read, with the version, or a measurement on Windows, with the command; or the
premise removed if neither confirms it.
