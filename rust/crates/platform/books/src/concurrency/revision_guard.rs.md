<!-- Write fence after restore; planned design only, no implementation claimed. -->

# Ownership

This file owns checking expected Book revision and current writer activation evidence.

# Does not own

This file does not own granting authority or posting.

# Invariants

Restored revision or former role cannot override current Book mutation epoch.

# Integration

~~~text
Restore and scoped writer evidence
   ↓
Write fence after restore
   ↓
Book mutation admission
~~~

# Scalability

Use per-Book atomic check rather than global lock.

# Determinism

Pin expected revision and current activation epoch.

# Resource safety

Do not hold write lock across remote renewal.

# Errors

StaleRevision and AccessRevoked differ.

# Serialization

Record Book, expected revision and writer epoch.

# Testing

**Proposed; NotRun.** After revocation, restored old archive cannot accept a write.

## As built, 2027-01-02

Built in `revision_guard.rs`. Tested by `an_older_epoch_cannot_override`.
