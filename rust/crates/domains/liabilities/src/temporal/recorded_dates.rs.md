<!-- Preserve durable recorded sequence across retry; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve durable recorded sequence across retry for OriginalOpId and committed outcome cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Delayed notification does not shift recorded date

# Integration

~~~text
Scoped OriginalOpId and committed outcome cut
   ↓
Preserve durable recorded sequence across retry
   ↓
Authorized recorded dates review
~~~

# Scalability

Page scoped recorded dates under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous recorded dates unchanged.

# Serialization

Versioned scope, OriginalOpId and committed outcome cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Repeated op returns prior effect without date changes.
