<!-- Accepted subcontract evidence cap; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for accepted subcontract evidence cap.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualified cost based on approved unit price and independently accepted service quantity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Accepted subcontract evidence cap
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

**Proposed; NotRun.** Seven accepted of10 at2 yields14, no unqualified residual
