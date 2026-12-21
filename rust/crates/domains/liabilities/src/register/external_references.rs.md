<!-- Preserve supplier lineage on migration; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped external ID mapping records.

# Does not own

This file does not own supplier identity verification or import activation.

# Invariants

Map source system, entity and exact original identifier to verified supplier/historical owner, not name or total

# Integration

~~~text
Authorized source imports
   ↓
Preserve supplier lineage on migration
   ↓
Migration reconciler
~~~

# Scalability

Batch mapping with deterministic checkpoints

# Determinism

Replay source revision returns same verified mapping

# Resource safety

Refuse mismatched source-to-owner link before committing import

# Errors

ExternalReferenceConflict

# Serialization

Source table/row key, Book, supplier and mapping revision

# Testing

**Proposed; NotRun.** Swapping two supplier IDs with equal totals refuses activation.
