<!-- Time-bounded remuneration terms; planned design only, no implementation claimed. -->

# Ownership

This file owns determine rate effective at original and correction cuts.

# Does not own

This file does not own applying pay or editing closed run.

# Invariants

24 hours at USD10 originals preserve USD240; +2 hours qualifies USD20 candidate at qualified basis only.

# Integration

~~~text
Rate history and authorized period references
   ↓
Time-bounded remuneration terms
   ↓
Payroll input resolver
~~~

# Scalability

Page scoped effective rate ranges.

# Determinism

Require exact Money, unit and dated policy.

# Resource safety

Don't silently use current rate for historical work.

# Errors

RateUnverified, DateBasisConflict.

# Serialization

Store effective date and policy revision per role.

# Testing

**Proposed; NotRun.** Change later rate; original 240 remains unchanged.
