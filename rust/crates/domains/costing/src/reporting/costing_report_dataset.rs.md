<!-- Independently qualified dataset coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for independently qualified dataset coverage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

complete dataset requires coverage and exact source identities, page truncation never qualifies

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Independently qualified dataset coverage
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

**Proposed; NotRun.** Second page gains no rows from newer snapshot
