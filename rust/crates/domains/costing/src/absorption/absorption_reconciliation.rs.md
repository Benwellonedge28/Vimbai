<!-- Measured-versus-pool parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for measured-versus-pool parity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compare verified measured applied amount to approved pool and don't treat undefined rate as exact zero

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Measured-versus-pool parity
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

**Proposed; NotRun.** 84000 applied at full measured capacity; zero denominator unqualified
