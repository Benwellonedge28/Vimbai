<!-- Horizon and confidence distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for horizon and confidence distinction.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

determine eligible time range independently of coverage and confidence; period request alone not evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Horizon and confidence distinction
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

**Proposed; NotRun.** USD100 within valid forecast dates does not make ±10% qualified
