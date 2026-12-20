<!-- Represent exact qualified intersection of service and eligibility refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact qualified intersection of service and eligibility refs.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Cannot select union or use larger count

# Integration

~~~text
Qualified service and eligibility receipts
   ↓
Represent exact qualified intersection of service and eligibility refs
   ↓
Billing review
~~~

# Scalability

Index scoped billing input references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing billing input evidence

# Resource safety

Validate scope and current access before exposing any billing input metadata; Safe Rust only

# Errors

Missing, stale or mismatched billing input proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped billing input reference plus exact evidence cut

# Testing

**Proposed; NotRun.** 4 overlapping eligible, not 5 or 7
