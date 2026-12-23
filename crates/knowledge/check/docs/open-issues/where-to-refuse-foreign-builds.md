---
kind: question
---
# Which commands need to refuse another checkout’s binary?

The reproduction in d3197be0 ran the wrong checker and changed its
verdict. See `design@check@a-foreign-build-is-refused`. The current Cargo
configuration also prevents reuse under ordinary project builds.

A worker once deliberately needed the binary of the checkout that had
launched it, to read state the checkouts shared. The binary refused. That
use is gone. Reading transcripts could raise it again, since they do not
depend on the selected checkout. Distinguish stale builds from deliberate
use of a known executable, and compare limiting the guard to commands that
depend on the checkout. Include project extensions and builds outside the
pinned alias.
