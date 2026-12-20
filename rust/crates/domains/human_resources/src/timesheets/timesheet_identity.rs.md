<!-- Original timesheet action identity; planned design only, no implementation claimed. -->

# Ownership

This file owns deduplicate same scoped timesheet mutation and digest.

# Does not own

This file does not own committing compensation or pay effects.

# Invariants

Lost reply resolves original ID; changed payload conflicts and revocation blocks draft replay.

# Integration

~~~text
Original request and admitted receipt lookup
   ↓
Original timesheet action identity
   ↓
Time recovery
~~~

# Scalability

Index operation by Book/worker.

# Determinism

Freeze semantic digest across attempts.

# Resource safety

No new effect under unknown.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Keep original result and separate transport attempts.

# Testing

**Proposed; NotRun.** After crash repeat original, one accepted correction.
