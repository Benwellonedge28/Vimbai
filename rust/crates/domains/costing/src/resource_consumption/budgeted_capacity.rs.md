<!-- Budgeted activity distinct from measured; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budgeted activity distinct from measured.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

budgeted horizon cannot satisfy measured binding constraint alone

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Budgeted activity distinct from measured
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

**Proposed; NotRun.** 12 planned, 10 verified; show shortage2 without changing model request
