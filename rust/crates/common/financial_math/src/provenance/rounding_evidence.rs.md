<!-- Allocation rounding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns recording an allocation’s exact total, per-target adjustments and tie-break policy.

# Does not own

This file does not own authority to pick a rounding policy or account for the result.

# Invariants

The sum of final rounded amounts must match the approved target total; each adjustment names a stable target and can be replayed.

# Integration

~~~text
Exact allocation and applied policy
   ↓
Allocation rounding evidence
   ↓
Allocation reconciliation
~~~

# Scalability

Use stable sorted streams or spillable ordering for large allocation sets.

# Determinism

Stable identity breaks ties after exact remainder comparison.

# Resource safety

No in-place loss of pre-round values; suppress publication if required evidence is missing.

# Errors

UnbalancedRounding and MissingDriverCoverage are distinct.

# Serialization

Carry weights, original target total, final amounts, remainders and policy edition.

# Testing

**Proposed; NotRun.** Allocate USD100.00 A/B/C by equal weights; A gets USD33.34, B/C each USD33.33 regardless of input order.
