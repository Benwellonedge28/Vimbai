<!-- Observed supplier identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for observed supplier identity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

unverified observed name never authoritative issuer or grant across Books

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Observed supplier identity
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

**Proposed; NotRun.** Market Supply in two Books remains distinct
