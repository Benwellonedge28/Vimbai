<!-- Material variation authority checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for material variation authority checkpoint.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

vary supplier or price only against new approved revision; prior lineage unchanged

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Material variation authority checkpoint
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

**Proposed; NotRun.** V1 12×2.50 approval can't admit altered V2
