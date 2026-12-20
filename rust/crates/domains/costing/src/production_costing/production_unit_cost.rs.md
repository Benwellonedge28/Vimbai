<!-- Unit cost basis classification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for unit cost basis classification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

denominator declared physical or equivalent; no conversion mutating stock

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Unit cost basis classification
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

**Proposed; NotRun.** 2 WIP physical at50% equals1 equivalent for valuation only
