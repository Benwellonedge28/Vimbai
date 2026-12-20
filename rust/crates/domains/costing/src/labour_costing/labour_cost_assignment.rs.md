<!-- Labor amount attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for labor amount attribution.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record eligible slice and guard capacity reuse across methods; no wage or funds execution

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Labor amount attribution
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

**Proposed; NotRun.** Approved 120 weights3/1 yields90/30 once
