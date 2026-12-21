---
kind: question
---
# Where should we teach the distinction between checker comments and literals?

The checker treats its own Rust string literals as data to accommodate
fixtures. A contributor expecting a citation inside one to be checked
can silently lose a connection. See `design@check@checker-source-literals-are-data`.

Revisit which sources need the exception and where real citations occur.
Would a pointer to the design suffice for contributors changing these
files, or does the distinction guide enough independent choices to
warrant a principle? Check the scope of the actual walk before generalising
the guidance to other crates.
