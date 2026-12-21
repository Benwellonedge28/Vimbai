<!-- Assessment and observed collection evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assessment and observed collection evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

compare recorded scope and authority receipts before representing actual collected/applied money

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assessment and observed collection evidence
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

**Proposed; NotRun.** Assessment100, collection30 without application no authoritative receivable decrease
