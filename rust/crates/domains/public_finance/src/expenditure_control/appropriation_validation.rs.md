<!-- Appropriation headroom and release; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for appropriation headroom and release.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

validate same edition, currency, release proof, and availability independently of approved ceiling

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Appropriation headroom and release
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** 70 proposed under100 ceiling and only60 released refuses
