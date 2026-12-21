<!-- Separate reserved quantity from consumption; planned design only, no implementation claimed. -->

# Ownership

This file owns present authorized reservations independently of accepted usage.

# Does not own

This file does not own debiting approved absence automatically.

# Invariants

Request alone no consumption; approved 0.75 consumes once; any reserved figure must be qualified separately.

# Integration

~~~text
Reservation and accepted leave owner proofs
   ↓
Separate reserved quantity from consumption
   ↓
Leave read model
~~~

# Scalability

Read by exact scoped claim IDs.

# Determinism

Pin reservation and acceptance cuts.

# Resource safety

Do not silently treat pending request as reserve.

# Errors

ReservationUnknown.

# Serialization

Keep requested, reserved and consumed totals separate.

# Testing

**Proposed; NotRun.** Repeat original receipt and observe no further debit.
