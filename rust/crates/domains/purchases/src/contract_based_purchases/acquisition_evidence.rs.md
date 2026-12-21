<!-- Acquisition receipt versus posting; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for acquisition receipt versus posting.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualified acceptance and owner invoice evidence do not turn into unverified posting or payment

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Acquisition receipt versus posting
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

**Proposed; NotRun.** Approved accepted bill and unknown owner result remains not confirmed posted
