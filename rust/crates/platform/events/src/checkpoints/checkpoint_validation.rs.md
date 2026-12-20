<!-- Recovery checkpoint qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns check referenced checkpoint against event archive scope.

# Does not own

This file does not own replaying live events.

# Invariants

Valid encoded event without promised checkpoint cannot qualify full restore.

# Integration

~~~text
Verified archive metadata and scoped checkpoint ref
   ↓
Recovery checkpoint qualification
   ↓
Restore qualification
~~~

# Scalability

Page validated references under original cut.

# Determinism

Match event epoch and checkpoint basis.

# Resource safety

Do not restore writer state from archive counts.

# Errors

CheckpointMissing, ScopeMismatch.

# Serialization

Retain owner references and explicit incomplete status.

# Testing

**Proposed; NotRun.** Remove checkpoint from otherwise encoded-valid archive; restore incomplete.
