<!-- Competing owned-stock holds; planned design only, no implementation claimed. -->

# Ownership

This file owns serialize eligible stock reservations.

# Does not own

This file does not own changing consigned ownership.

# Invariants

Two six-unit requests against ten owned units cannot both win; three consigned units do not satisfy owned-stock intent.

# Integration

~~~text
Owner stock cut and reservation requests
   ↓
Competing owned-stock holds
   ↓
Reservation authority
~~~

# Scalability

Partition locks by exact scoped stock key.

# Determinism

Check eligibility and expected revision atomically.

# Resource safety

Avoid partial held slices on rejection.

# Errors

StaleRevision and InsufficientOwnedStock differ.

# Serialization

Preserve immutable attempt and admitted owner receipt.

# Testing

**Proposed; NotRun.** Race both; assert at most one and exclude consigned quantity.
