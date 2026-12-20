<!-- Multi-currency source identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for multi-currency source identity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

do not net nominally equal amounts by different currency or cross-Book references without qualified mapping

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Multi-currency source identity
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

**Proposed; NotRun.** Same amount in different currency and Book doesn't reconcile
