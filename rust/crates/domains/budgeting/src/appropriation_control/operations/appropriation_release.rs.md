<!-- Independent release versus reclassification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for independent release versus reclassification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

authority release uses original reservation evidence; a spend application does not release aggregate headroom

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Independent release versus reclassification
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 30 applied from70 hold leaves availability30, not60
