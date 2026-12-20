<!-- Carry versioned observed leased asset reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry versioned observed leased asset reference.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Lease alone doesn't authorize vehicle readiness or work

# Integration

~~~text
Qualified asset owner facts
   ↓
Carry versioned observed leased asset reference
   ↓
Fleet registry view
~~~

# Scalability

Index scoped leased asset reference references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing leased asset reference evidence

# Resource safety

Validate scope and current access before exposing any leased asset reference metadata; Safe Rust only

# Errors

Missing, stale or mismatched leased asset reference proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped leased asset reference reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Expired scope or foreign Book doesn't bind same identifier
