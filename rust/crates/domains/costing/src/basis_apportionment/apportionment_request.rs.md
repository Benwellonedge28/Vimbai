<!-- Original allocation request proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original allocation request proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope original operation ID and fingerprint to exact approved basis revision; no second effect on retries

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Original allocation request proof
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

**Proposed; NotRun.** Lost reply returns original receipt; altered payload conflicts
