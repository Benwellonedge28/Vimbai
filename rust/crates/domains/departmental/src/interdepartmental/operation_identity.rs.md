<!-- Exact original internal operation; planned design only, no implementation claimed. -->

# Ownership

This file owns identify locally committed vs downstream unresolved.

# Does not own

This file does not own creating another effect on timeout.

# Invariants

Lost reply with same ID/digest recovers one result; changed intent conflicts.

# Integration

~~~text
Original scoped intent and owner readback
   ↓
Exact original internal operation
   ↓
Internal workflow restart
~~~

# Scalability

Index by authorized original exact command.

# Determinism

Canonical digest now and original basis.

# Resource safety

Unknown never licenses fresh request.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Store original identity and separate observed receipts.

# Testing

**Proposed; NotRun.** Restart same intent returns same ID no duplicate.
