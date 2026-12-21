<!-- Attendance version predecessor; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify linked correction preserving immutable observation.

# Does not own

This file does not own rewriting approved pay period.

# Invariants

Lost reply recovers original correction, stale queued change preserves draft only.

# Integration

~~~text
Original scoped revision and correction receipt
   ↓
Attendance version predecessor
   ↓
Attendance history
~~~

# Scalability

Index original revision joins.

# Determinism

Bind expected predecessor and digest.

# Resource safety

No overwrite on conflicting change.

# Errors

RevisionConflict, OutcomeUnknown.

# Serialization

Store prior and successor versions plus receipt.

# Testing

**Proposed; NotRun.** Lose reply; old retained and one correction admitted.
