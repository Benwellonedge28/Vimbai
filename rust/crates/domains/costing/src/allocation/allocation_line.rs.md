<!-- Allocation line exactness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation line exactness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

stable destination identity, native currency and exact Money per line with lineage

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Allocation line exactness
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

**Proposed; NotRun.** 33.34,33.34,33.33 retained against respective stable recipient IDs
