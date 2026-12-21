<!-- Verified floor area basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for verified floor area basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

areas need exact compatible unit and measured scope; absent evidence not zero eligibility

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Verified floor area basis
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

**Proposed; NotRun.** Hypothetical equal areas split100.01; explicit zero sum leaves all unassigned
