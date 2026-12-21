<!-- Count comparison snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns named inventory read cut for accepted quantities.

# Does not own

This file does not own count approval.

# Invariants

Count-time expected stock and approval-time stock remain separate.

# Integration

~~~text
Inventory movement watermark
   ↓
Count comparison snapshot
   ↓
Count variance reviewer
~~~

# Scalability

Materialize snapshot via checkpoint and indexed deltas.

# Determinism

Deterministic inclusion by movement position.

# Resource safety

Missing gap cannot silently become zero.

# Errors

SnapshotIncomplete, MixedCut.

# Serialization

State capture and approval cuts as separate refs.

# Testing

**Proposed; NotRun.** Expected10, physical8, later +3 yields adjustment -2 against live13 to final11.
