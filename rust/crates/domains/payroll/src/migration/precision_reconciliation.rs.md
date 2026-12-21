<!-- Native unit and Money migration proof; planned design only, no implementation claimed. -->

# Ownership

This file owns compare new and legacy numeric values with exact semantic bases.

# Does not own

This file does not own declaring cutover from printed totals.

# Invariants

Equal digits don't prove equal quantities when units differ/absent.

# Integration

~~~text
Legacy native values and explicit qualified setup mapping
   ↓
Native unit and Money migration proof
   ↓
Payroll migration verifier
~~~

# Scalability

Stream dimensional comparisons per worker/period.

# Determinism

Bind exact unit/currency and conversion revision.

# Resource safety

No assumption that ambiguous time/leave equals stored numeric.

# Errors

UnitUnknown, BasisIncomparable.

# Serialization

Retain original encodings and typed mismatch.

# Testing

**Proposed; NotRun.** 1.75 day vs unknown unit blocks cutover.
