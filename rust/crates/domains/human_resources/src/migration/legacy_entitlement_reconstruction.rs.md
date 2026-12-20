<!-- Reconstruct exact historic entitlement; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original unit-aware history.

# Does not own

This file does not own backfilling inferred leave changes or promoting cutover.

# Invariants

Missing unit cannot be reconstructed from equal digits; leave state remains legacy readable.

# Integration

~~~text
Original legacy evidence and qualified conversion proof
   ↓
Reconstruct exact historic entitlement
   ↓
Migration comparison
~~~

# Scalability

Stream entitled movements with precise unit basis.

# Determinism

Use original cutoff and exact values.

# Resource safety

No default zero or assumed day unit.

# Errors

LegacyBasisMissing.

# Serialization

Keep original role/units intact with provisional view.

# Testing

**Proposed; NotRun.** 1.75 case without unit is not a qualified target record.
