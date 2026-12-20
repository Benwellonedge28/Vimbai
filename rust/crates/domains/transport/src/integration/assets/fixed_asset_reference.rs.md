<!-- Relate scoped fixed asset and qualified vehicle identities; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate scoped fixed asset and qualified vehicle identities.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Asset register link does not prove readiness

# Integration

~~~text
Assets owner and verified resource IDs
   ↓
Relate scoped fixed asset and qualified vehicle identities
   ↓
Fleet administrative overview
~~~

# Scalability

Index scoped fixed asset reference references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing fixed asset reference evidence

# Resource safety

Validate scope and current access before exposing any fixed asset reference metadata; Safe Rust only

# Errors

Missing, stale or mismatched fixed asset reference proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped fixed asset reference reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Same display number but different ID never replaced
