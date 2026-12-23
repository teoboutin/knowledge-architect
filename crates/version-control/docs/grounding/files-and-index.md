# How Git treats files and its index

We ran these in repositories made for the purpose, on Linux with the default
configuration.

## A file written again with the same bytes can stop `read-tree` `subject:stale-index-entries`

The index records a time and a size for each tracked file, so that Git can
tell most unchanged files without reading them. A tool that writes a file
again with the same content changes the time.

### Which commands notice, and which stop

| Command, in that state | What it does |
| --- | --- |
| `git status` | Reads the file, finds it unchanged and records the new time in the index |
| `git --no-optional-locks status` | Reports the file as clean and leaves the index as it was |
| `git read-tree -u -m <old> <new>` | Refuses with "not uptodate" if the file differs between the two trees |
| `git update-index -q --refresh` | Records the new time. A file that really differs is left for the next command to judge, and the exit code is 0 |
| `git rebase` | Goes through |

So a check that says the tree is clean without writing to the index does not
promise that `read-tree` will accept it. Refresh the index between the two.

The refusal and the two forms of `status` gave the same results with Git
2.40.0, 2.43.0 and 2.53.0. We tried the exit code of the refresh and the rebase
with 2.53.0 only.
