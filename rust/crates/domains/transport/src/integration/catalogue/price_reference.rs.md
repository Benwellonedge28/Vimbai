<!-- Carry qualified exact price/charge evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry qualified exact price/charge evidence reference.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

An adjustment proposal doesn't alter accepted fare

# Integration

~~~text
Approved catalogue price edition
   ↓
Carry qualified exact price/charge evidence reference
   ↓
Fare comparison
~~~

# Scalability

Index scoped price reference references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing price reference evidence

# Resource safety

Validate scope and current access before exposing any price reference metadata; Safe Rust only

# Errors

Missing, stale or mismatched price reference proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped price reference reference plus exact evidence cut

# Testing

**Proposed; NotRun.** USD30 remains30 until USD5 adjustment qualified
