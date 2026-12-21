<!-- Exact approved order reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact approved order reference.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bind original scoped order/authority edition and expected supplier identity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact approved order reference
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** V1 12 units at2.50 cannot qualify different V2 terms
