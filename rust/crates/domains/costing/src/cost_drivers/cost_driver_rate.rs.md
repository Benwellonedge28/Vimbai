<!-- Exact rate numerator/denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact rate numerator/denominator.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

return typed currency per compatible measured driver unit, undefined on zero

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact rate numerator/denominator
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

**Proposed; NotRun.** 84000/28000 machine-hours=3; zero denies rate
