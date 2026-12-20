<!-- Approved scope basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for approved scope basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

eligible driver weights and owner lineage required before using pool portion, never double–allocate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Approved scope basis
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

**Proposed; NotRun.** USD120 with3/1 yields90/30; competing method denied same source
