---
kind: defect
---
# An issue with a misspelled kind is absent from a search by kind

`klarch list issue --kind defect` leaves out an issue whose kind is missing or misspelled, such as `defct`, and
does not say so. Its file could be read, so nothing refuses. `klarch list issue` shows it, under the kind as
written or under "missing kind", and `check` reports it.

Someone looking for the open defects before a release would miss it only while `check` fails, so the loss is
short. The search could mention on stderr how many entries have no kind it knows, as lookups do for
citations that name nothing. See `design@query@reverse-lookup`.
