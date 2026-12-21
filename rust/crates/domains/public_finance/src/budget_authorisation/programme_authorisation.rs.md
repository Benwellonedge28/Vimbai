<!-- Programme-specific authority evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for programme-specific authority evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope eligibility to named programme and approved revision; unconfirmed receipts flagged

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Programme-specific authority evidence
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

**Proposed; NotRun.** 60/30 eligible out of100 leaves10, outgoing60 not received
