<!-- Represent due and contingent separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Expected payment schedule.

# Does not own

This file does not own Executing vendor payments.

# Invariants

AP due date models future outflow and is not provider debit.

# Integration

~~~text
AP source snapshot
   ↓
Represent due and contingent separately
   ↓
Forecast
~~~

# Scalability

Page due dates.

# Determinism

Pin certainty and terms revisions.

# Resource safety

No transfer action.

# Errors

UnqualifiedObligation.

# Serialization

Due amount and expected cash date.

# Testing

**Proposed; NotRun.** Forecast obligations do not change qualified current cash.
