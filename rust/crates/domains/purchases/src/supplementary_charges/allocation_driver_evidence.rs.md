<!-- Exact charge driver coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact charge driver coverage.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualified driver set and documented allocated portion conserve amount once; avoid double unit-price charges

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact charge driver coverage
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

**Proposed; NotRun.** USD.03 splits .01 and .02 under approved basis
