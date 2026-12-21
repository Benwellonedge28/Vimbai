<!-- Certified unit identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for certified unit identity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

match certificate scope and exact owner accepted units; reject duplicate effects

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Certified unit identity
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

**Proposed; NotRun.** Replay proof of accepted7 leaves outstanding3
