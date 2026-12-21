<!-- Original conditional outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original conditional outcome.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

decision stores status and original operation receipt with exact requested terms, no duplicate on replay

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Original conditional outcome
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

**Proposed; NotRun.** Lost reply after accepted60 returns same receipt and capacity use
