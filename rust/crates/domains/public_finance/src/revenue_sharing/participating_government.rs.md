<!-- Participating institution references; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for participating institution references.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

governed party ID, period and reciprocal origin must match rather than monetary headline

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Participating institution references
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

**Proposed; NotRun.** Same totals but wrong loan party prevents reconciliation
