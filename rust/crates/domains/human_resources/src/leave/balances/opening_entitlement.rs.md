<!-- Original leave capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact opening quantity before any requests consume.

# Does not own

This file does not own approving requests or grants.

# Invariants

2.50 opening same unit retains full capacity before accepted 0.75 debit.

# Integration

~~~text
Qualified plan entitlement proof
   ↓
Original leave capacity
   ↓
Leave projection
~~~

# Scalability

Read original balances by plan/worker/date.

# Determinism

Pin issue revision and time unit.

# Resource safety

No requested amount as accepted deduction.

# Errors

OpeningBalanceUnknown.

# Serialization

Store exact opening and owner reference separately.

# Testing

**Proposed; NotRun.** Pending 0.75 doesn't change opening; accepted movement separately yields 1.75.
