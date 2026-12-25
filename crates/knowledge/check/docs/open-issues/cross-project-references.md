---
kind: opportunity
---
# A project cannot reference an entry of another project

A citation names an entry of the project that holds it. A project that uses this checker, or builds an extension on it, cannot cite one of
the checker's own designs. It writes the pointer as prose, beside a citation of an issue of its own that records the gap, per
`design@methodology@plain-text-exceptions`. Nothing checks the pointer.

A form for it would have to resolve against something the checker can read, such as documents shipped in a published crate, or a pinned copy of the
other project's designs. It would extend `design@model@an-entity-belongs-to-its-anchor`, under which every citation names an anchor of its own project.

The owner reported doubting that there is a real need. A project that relies on the checker can say that it relies on it working as intended. Thaum was the
first to meet the question. Its documents held references into the checker's designs on 113 lines in 35 files. It has since moved to the published checker, and in December 2026
we found no citation of our entries in it outside the material of its plans. Whether something was lost on the way has not been examined.

Come back to this if the owner takes it up, or if a project meets a reference it cannot express in prose without losing what the pointer carried.
