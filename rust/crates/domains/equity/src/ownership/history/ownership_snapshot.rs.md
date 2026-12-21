<!-- Freeze equity ownership snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns cut-bound retained holder and class state.

# Does not own

This file does not own reclassifying legal rights or inventing past changes.

# Invariants

Freeze holder positions, not only issued total; later changes produce distinct edition

# Integration

~~~text
Qualified register revision
   ↓
Freeze equity ownership snapshot
   ↓
Audit and read consumers
~~~

# Scalability

Stream pinned holders without complete in-memory materialization

# Determinism

Order stable keys and capture effective/recorded cuts

# Resource safety

No silent restatement by latest view

# Errors

SnapshotIncomplete when source page missing

# Serialization

SnapshotId, class cut, ordered position refs

# Testing

**Proposed; NotRun.** Same totals with wrong assignments never validate as reused snapshot.
