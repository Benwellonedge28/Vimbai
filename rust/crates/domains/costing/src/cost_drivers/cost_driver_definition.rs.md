<!-- Driver requirements and zero basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for driver requirements and zero basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

define typed weights and explicit zero-input handling; never assume equal weights

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Driver requirements and zero basis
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

**Proposed; NotRun.** Zero total unassigned USD100.01; valid equal weights preserve exact split
