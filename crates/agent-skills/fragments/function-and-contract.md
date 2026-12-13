%% Shared by the test of bounded work and entry test 1, so that a test of a change's scope and a
%% test of a decision's record read "adapt" one way: `design@agent-skills@bounded-path-in-design`,
%% `design@agent-skills@entry-test-1-reads-function-and-contract`. The consumer interface is
%% argued from the goals: `design@agent-skills@consumer-interface-argued-from-goals`. "Consumer
%% interface" and "internal" won over "external", which also names a crate the project depends on;
%% "unstable", which says an item will become stable; "the public API", since "public" keeps Rust's
%% meaning of visibility, which an internal crate's items keep, per
%% `principle@integrated-test-through-public-api`; "supported", which suggests a support service;
%% and "contract", which already names what a caller must respect. "Consumer interface" also covers what "API" does not: commands, options, manifest keys, file formats and the output a head names.
The project's **consumer interface** is what its goals name an **intended consumer** for, such as a
type or a signature that crosses the boundary of a separately built unit (a crate, a package, a
library, a module others import), a file format, a document grammar or a command line that an
intended consumer uses. Everything else the project exposes is **internal**.

**A change keeps a Component's function** when every statement of its **purpose head**, the head of
the root's design home that argues why the Component exists, stays true, and the change needs no new
statement there. Where the Component has no purpose head, read its function from its README and its
code, and state that reading for the owner to contest.

**A change keeps the contract** when no other Component and no intended consumer has to adapt, and
none gains a new kind of thing to rely on. Ask of each one: after the change, can it no longer do
something it did, or must it decide something? If neither, it does not adapt.

- It **adapts** when the change takes away something it could do, or leaves it a choice to make: how
  to handle a new kind of thing it must act on, such as an event kind its exhaustive `match` must
  handle, or what to do instead of what it can no longer do.
- It makes a **mechanical migration**, and does not adapt, when every edit it must make follows from
  the change alone and leaves it no choice, even where the change breaks its build: a function, a
  file, a skill or a section moved or renamed; a signature reordered with the same meaning; an enum
  variant that a wildcard arm absorbs or that falls into an existing path.
- It meets **a change of surface**, and does not adapt, when every capability stays and it has
  nothing to decide: a button moved or recoloured, a message reworded, an instruction it only
  installs again.
- A new member of a kind that the Component's README or design home already lists is no new kind: an
  option of an existing command, a supported platform, a displayed field.
