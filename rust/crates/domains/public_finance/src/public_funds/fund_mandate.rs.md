<!-- Fund mandate applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for fund mandate applicability.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

current institution and fiscal-year scoped proof required, not similar role label

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Fund mandate applicability
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** A/F1 approval retained; B or expiry cannot use same role
