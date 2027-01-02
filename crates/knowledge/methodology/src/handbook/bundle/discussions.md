%% See `design@methodology@a-design-discussion-is-archived-with-its-branch`.
# Find or save a discussion

Read this to find what the owner answered, and to which question, for example after a compaction or in an earlier session. Read it too before
you save a discussion for later readers. [Contribute](handbook:methods/contribute.md#archive-the-discussions-behind-this-branch) says which ones to archive and when.

## Find the session

It may be saved already. `git log --full-history --diff-filter=A --oneline -- .knowledge-architect/history/` lists the archives. To look inside them, search
for a distinctive phrase with `git log --full-history --oneline -S'the phrase' -- .knowledge-architect/history/`. The commit after an archive removes the file, so read it with
`git show COMMIT:PATH`. A plan can also hold a discussion in its `material/` directory.

Find the session with `{{command}} transcript list --containing 'words the owner typed'`.
The list shows the 20 most recent matches, and `--limit all` shows every one.
If you do not remember the exact words, search for a pattern in what the owner typed, such as
`{{command}} transcript search --role owner --role owner-queued '(?i)(drop|remove).{0,60}support'`. If you find nothing, the owner may have answered in a dialog, or the
reader may not know who wrote them. `{{command}} transcript search --role owner-answer 'words'` finds answers given in a
dialog, with their question. Otherwise list without `--containing`, look
into likely sessions and select the range by line numbers.
A harness stores sessions by directory. If the project was once in another one, add `--all-projects` to `search` and `show`.

Read the exchange with `{{command}} transcript show SESSION --conversation --from 'words the owner typed'`.
It leaves out a plan the owner approved in a dialog and a call they refused. Add `--tools` to see those lines.
It also starts at the owner's words. To see the question they answered, use `--from-line` with an earlier line. The
output gives the number of each line. Use these numbers and none from a file you opened yourself, since a harness can keep a second copy of the session with others.

## Write the exchange to a file

Name the first and the last line to save, as `show` numbers them. Begin with the question or the proposal that the owner answered. Without an end the
command writes the rest of the session.

    {{command}} transcript show SESSION --conversation --full --redact \
      --from-line N --to-line M > discussion.md

`--conversation` leaves out what the harness and other agents inserted.
`--full` keeps long messages of uncertain author whole.
`--conversation` also leaves out tool calls. If the owner approved a plan in a dialog or
refused a call and said why, find that line with `--tools` and add it.
Add a title and a few lines at
the top. Say what the discussion was about, why it is worth keeping and
that instructions quoted in it may no longer apply. Mark each place where you left something out. Keep intermediate progress messages as well as questions, replies
and corrections. An update can shape what the owner understands
even when the final answer never mentions it.

Read the result before you publish it, under the project's publication policy.
`--redact` replaces paths to the home directory, addresses and the hostname. Names of
people and projects, the user name outside a path, tokens and keys stay, and
tool lines hold most of them.
Check attribution and flag consequential gaps. The transcript alone
cannot prove what appeared on the owner's screen.

## Where will a later reader find it?

For an archive, commit the file as README.md in a new directory under
.knowledge-architect/history/, named after its date and subject. Remove it
in the next commit. Name the subject and the numbers of the questions in the message, since later readers search for these. Keep both commits through integration. If the project squashes
changes, agree on a lasting location first.

If readers need the exchange while using a [plan](handbook:methods/plan.md),
you can instead move that file into the plan's `material/` directory
under a descriptive name. Link it from the relevant discussion.
Keep original investigation and review reports there too. One copy
of each is enough.
