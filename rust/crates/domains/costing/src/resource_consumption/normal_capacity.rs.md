<!-- Normal capacity rate reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for normal capacity rate reference.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

basis and measurement units pinned, required positive capacity for exact rate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Normal capacity rate reference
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

**Proposed; NotRun.** 84000/28000h yields3/h, zero undefined rather than default
