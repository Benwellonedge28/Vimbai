<!-- Distinguish contingent facility capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Contingent only projection.

# Does not own

This file does not own Drawing credit or approving funding.

# Invariants

Undrawn limits are not actual cash and eligibility can be unresolved.

# Integration

~~~text
Verified limit and draw records
   ↓
Distinguish contingent facility capacity
   ↓
Planning
~~~

# Scalability

Page by facility.

# Determinism

Pin conditions and dates.

# Resource safety

No provider write.

# Errors

EligibilityUnknown.

# Serialization

Approved limit and independent draws.

# Testing

**Proposed; NotRun.** 1000 limit 200 drawn; remaining not cash.
