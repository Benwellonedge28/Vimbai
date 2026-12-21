<!-- Zero basis exact residual; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for zero basis exact residual.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

return entire exact pool unassigned instead of creating arbitrary recipients; no owner effect

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Zero basis exact residual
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

**Proposed; NotRun.** USD100.01 fully unassigned at denominator zero
