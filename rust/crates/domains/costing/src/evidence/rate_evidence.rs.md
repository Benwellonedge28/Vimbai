<!-- Typed rate and measured denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for typed rate and measured denominator.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

rate proof distinguishes approved basis and actual activity; zero denominator held undefined

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Typed rate and measured denominator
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

**Proposed; NotRun.** 84000 with28000h reports exact3/hr, zero undefined
