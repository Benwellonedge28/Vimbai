<!-- Original scoped operation record; planned design only, no implementation claimed. -->

# Ownership

This file owns persist exact intent digest and result reference.

# Does not own

This file does not own processing external effects.

# Invariants

Event outcome and revision share admitted operation transaction; replay returns same receipt.

# Integration

~~~text
Qualified command and expected revision
   ↓
Original scoped operation record
   ↓
Project recovery query
~~~

# Scalability

Index stable scoped ID.

# Determinism

Commit state, receipt and outbox together.

# Resource safety

No second mutation after partial or unknown readback.

# Errors

IntentConflict, OutcomeUnknown.

# Serialization

Carry original ID, digest and outcome.

# Testing

**Proposed; NotRun.** After lost reply one stored operation and outbox record.
