<!-- Link asset evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind precise asset owner ID to maintenance record.

# Does not own

This file does not own Asset capitalization or valuation.

# Invariants

Equally numbered asset mismatch never qualifies migration

# Integration

~~~text
Assets source and scoped migration evidence
   ↓
Link asset evidence
   ↓
Maintenance mapping
~~~

# Scalability

Reconcile by exact mapped keys incrementally

# Determinism

Pin immutable mapping revision

# Resource safety

Block silent relinking on import

# Errors

Unresolved mapping blocks qualification

# Serialization

Asset ref, source issuer and revision

# Testing

**Proposed; NotRun.** Equal number but mismatched asset refuses cutover
