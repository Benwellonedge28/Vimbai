<!-- Original correction outcome by identity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify one correction on exact scope and preserved original record.

# Does not own

This file does not own retrying effect with a fresh identity.

# Invariants

Lost reply recovers original receipt once; changed request conflicts and revocation denies new effects.

# Integration

~~~text
Original record, scoped correction and owner readback
   ↓
Original correction outcome by identity
   ↓
HR record recovery
~~~

# Scalability

Index original ID and digest.

# Determinism

Fence expected revision and live authority.

# Resource safety

Do not overwrite original facts.

# Errors

IntentConflict, OutcomeUnknown.

# Serialization

Keep original and separate linked correction.

# Testing

**Proposed; NotRun.** Retry after commit loses reply; one correction only.
