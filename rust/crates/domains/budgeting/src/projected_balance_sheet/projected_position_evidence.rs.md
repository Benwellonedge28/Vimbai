<!-- Projected position denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for projected position denomination.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope native money legs and exact approved translation rate; output explicitly projected no posting

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Projected position denomination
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

**Proposed; NotRun.** USD100 and EUR100 remain native with optional USD220 projected view
