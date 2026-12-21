<!-- Read-only projection reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns rebuild qualified historical view without replay.

# Does not own

This file does not own unfencing writes or posting.

# Invariants

Wrong active edition leaves restored projections unqualified as current; coordinate separately verified repair.

# Integration

~~~text
Restore archive and authoritative pointer
   ↓
Read-only projection reconstruction
   ↓
History read model
~~~

# Scalability

Rebuild by covered scoped partitions.

# Determinism

Pin original snapshot and activation edition.

# Resource safety

No write or silently current status.

# Errors

ProjectionUnverified.

# Serialization

Retain rebuilt cut and qualification flag.

# Testing

**Proposed; NotRun.** Restore wrong edition and verify no published current claim.
