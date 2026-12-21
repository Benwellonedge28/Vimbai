<!-- Settlement arithmetic not payment evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement arithmetic not payment evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

refer advisory amount and verified approved terms separately from cash and posted evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Settlement arithmetic not payment evidence
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Agreed30 and unrelated30 receipt don't close residual
