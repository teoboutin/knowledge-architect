---
kind: question
---
# Which commands need to refuse another checkout’s binary?

The reproduction in d3197be0 ran the wrong checker and changed its
verdict. See `design@check@a-foreign-build-is-refused`. The current Cargo
configuration also prevents reuse under ordinary project builds.

A worker reading the shared journal during integration deliberately
needed the launching binary. That binary refused the linked checkout.
The helper now reads from the launch directory. Distinguish stale
builds from deliberate use of a known executable over shared state.
Compare limiting the guard to commands that depend on the selected
checkout with verifying the stored format for journal reads. Include
project extensions and builds outside the pinned alias.
