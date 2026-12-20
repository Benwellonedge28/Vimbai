<!-- Amendment owner reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for amendment owner reference.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

new approval must bind exact supplier and terms revision; preserve original order and receipts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Amendment owner reference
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

**Proposed; NotRun.** Stale V1 evidence refused for V2 price or supplier
