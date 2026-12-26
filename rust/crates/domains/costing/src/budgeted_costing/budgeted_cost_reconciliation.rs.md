<!-- Budget-versus-actual basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budget-versus-actual basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

exact prior standard revision, units and measured quantity required; current forecast can't rewrite past

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Budget-versus-actual basis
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

**Proposed; NotRun.** 7 units at12 vs10 yields14 adverse
