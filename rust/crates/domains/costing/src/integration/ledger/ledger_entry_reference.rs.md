<!-- Ledger receipt correlation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for ledger receipt correlation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require authoritative Book/job/origin match under one cut, exact amount alone not enough

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Ledger receipt correlation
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

**Proposed; NotRun.** Same amount from wrong job refuses and no receipt remains unposted
