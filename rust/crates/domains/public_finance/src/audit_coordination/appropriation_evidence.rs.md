<!-- Authority evidence custody; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for authority evidence custody.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

provide original approval reference separately from spend journal and coverage evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Authority evidence custody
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

**Proposed; NotRun.** Approval and attachment exist, posting missing; complete trail cannot certify
