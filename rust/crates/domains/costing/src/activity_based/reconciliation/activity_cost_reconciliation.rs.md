<!-- Route method exclusivity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for route method exclusivity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

ensure approved activity and eligible cost portion consumed at most once across allocations

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Route method exclusivity
   ↓
Authorized Costing administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** 120 at3/1 yields90/30, no other method can reuse
