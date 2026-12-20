<!-- Availability decision proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for availability decision proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

verified availability, authorized request and resulting state independently referenced; no movement here

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Availability decision proof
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

**Proposed; NotRun.** After apply30, avail30; request40 denied without clipping
