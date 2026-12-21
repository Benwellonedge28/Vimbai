<!-- Frozen appropriation read cut; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for frozen appropriation read cut.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

versions and source coverage fixed over pages despite newer approved editions

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Frozen appropriation read cut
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

**Proposed; NotRun.** 501 matching rows over two pages stop incomplete on cancellation
