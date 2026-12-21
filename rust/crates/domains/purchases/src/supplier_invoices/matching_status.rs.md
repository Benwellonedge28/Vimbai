<!-- Matching versus posting projection; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for matching versus posting projection.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

separately state billed, qualified, unresolved and durable posting state

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Matching versus posting projection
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

**Proposed; NotRun.** 100 billed/75 qualified/25 unresolved, posting unknown
