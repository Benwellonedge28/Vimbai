<!-- Forecast basis envelope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for forecast basis envelope.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

store frozen advisory input, point, scenario lineage and independently eligible interval; do not imply posting

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Forecast basis envelope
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

**Proposed; NotRun.** USD100 point with no qualified interval remains point only
