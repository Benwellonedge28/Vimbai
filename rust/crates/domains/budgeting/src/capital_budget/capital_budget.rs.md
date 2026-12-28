<!-- Capital budget edition isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capital budget edition isolation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

distinct approved and draft editions; no ordering/capitalization from approval projection

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capital budget edition isolation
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

**Proposed; NotRun.** Approved R1 does not admit edited R2
