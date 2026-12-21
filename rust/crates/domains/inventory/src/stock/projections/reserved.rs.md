<!-- Reserved stock view; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified reservation quantity at named cut.

# Does not own

This file does not own supplier ordering.

# Invariants

Reservations count once and never add physical inventory.

# Integration

~~~text
Inventory reservation receipts
   ↓
Reserved stock view
   ↓
Stock allocation reader
~~~

# Scalability

Index active reservations by scope and expiry cut.

# Determinism

Tie-break presentation by stable reservation ID.

# Resource safety

Reject duplicate allocation joins.

# Errors

MixedCut, DuplicateReservationRef.

# Serialization

Store reserved quantity, owner and expiry separately.

# Testing

**Proposed; NotRun.** Concurrent requests six plus six at ten capacity never appear as twelve reserved.
