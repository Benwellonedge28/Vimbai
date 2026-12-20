<!-- Measured volume basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for measured volume basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualify exact unit conversion or reject incompatible volumes, preserve qualified zero total

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Measured volume basis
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

**Proposed; NotRun.** Three equal volume weights split100.01, not fallback on zero
