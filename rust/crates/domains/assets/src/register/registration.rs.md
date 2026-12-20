<!-- Admit scoped asset registration; planned design only, no implementation claimed. -->

# Ownership

This file owns single admission based on accepted asset occurrence.

# Does not own

This file does not own payables and cash effects.

# Invariants

Insert exactly once for the same qualified acceptance operation, independent of posting

# Integration

~~~text
Acquisition evidence owner
   ↓
Admit scoped asset registration
   ↓
Asset register
~~~

# Scalability

Uniqueness scoped to Book and operation identity

# Determinism

Compare normalized source fact digest before mutation

# Resource safety

Store record and outcome in same owner transaction

# Errors

IdentityConflict on differing source replay

# Serialization

Book, acceptance record, OperationId, exact basis

# Testing

**Proposed; NotRun.** Replay accepted item after missed receipt returns original asset, not a second entry.
