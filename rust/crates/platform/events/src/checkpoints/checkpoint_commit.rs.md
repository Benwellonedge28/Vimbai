<!-- Contiguous qualified checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns advance verified consumer coverage only with actual prerequisite receipts.

# Does not own

This file does not own applying events or skipping gaps.

# Invariants

Event9 before8 does not close gap; effect receipt for 7 advances at most once.

# Integration

~~~text
Expected checkpoint and owner receipts for contiguous range
   ↓
Contiguous qualified checkpoint
   ↓
Consumer coverage state
~~~

# Scalability

Advance scoped partition with bounded batches.

# Determinism

Version expected offset and pin stream epoch.

# Resource safety

No out-of-order vacancy fill or shared cross-scope offset.

# Errors

PredecessorMissing, OffsetConflict.

# Serialization

Persist exact covered offset and witness IDs.

# Testing

**Proposed; NotRun.** With 9 before8 watermark cannot cover9.
