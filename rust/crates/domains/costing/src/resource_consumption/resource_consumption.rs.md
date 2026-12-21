<!-- Measured demand capacity comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for measured demand capacity comparison.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

retain exact scope and unit amount and distinguish planned demand from actual consumption

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Measured demand capacity comparison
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

**Proposed; NotRun.** 12 units at1h with capacity10h returns gap2 without truncating request
