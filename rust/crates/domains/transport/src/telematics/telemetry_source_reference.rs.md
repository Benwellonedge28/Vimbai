<!-- Installation-scoped source identity; planned design only, no implementation claimed. -->

# Ownership

This file owns validate attribution of received observation references.

# Does not own

This file does not own registering devices or controlling routing.

# Invariants

Same device sequence valid only in matching epoch; changed content under identical scope conflicts.

# Integration

~~~text
Installation epoch, sequence and digest
   ↓
Installation-scoped source identity
   ↓
Observation ingest owner
~~~

# Scalability

Index scoped epoch and source key.

# Determinism

Exact key and digest comparison.

# Resource safety

Do not leak unrelated Book data in collisions.

# Errors

SourceIdentityConflict and EpochMismatch.

# Serialization

Preserve versioned source, epoch and sequence.

# Testing

**Proposed; NotRun.** Repeat same digest once; different digest remains rejected.
