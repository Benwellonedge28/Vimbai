<!-- Commitment versus fulfillment; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for commitment versus fulfillment.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

publish origin amount and separately accepted receipts, no quantity-derived posting

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Commitment versus fulfillment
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

**Proposed; NotRun.** 10 committed minus7 accepted yields3, replay doesn't duplicate
