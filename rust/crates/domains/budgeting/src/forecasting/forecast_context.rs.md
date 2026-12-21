<!-- Book forecast scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for book forecast scope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

read only from caller-authorized Book and native currency scope; same totals don't permit cross-Book reuse

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Book forecast scope
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** Same numeric projections under two Books cannot qualify a shared cut
