<!-- Correction original-operation fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for correction original-operation fence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

must resolve prior durable acceptance outcome before applying genuine correction

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Correction original-operation fence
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

**Proposed; NotRun.** Commit then worker loss recovers original effect not another acceptance
