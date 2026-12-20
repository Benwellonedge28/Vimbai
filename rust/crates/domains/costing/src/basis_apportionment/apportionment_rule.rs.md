<!-- Residual allocation rule; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for residual allocation rule.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

pin precision and canonical recipient order, keep zero driver undefined without implicit default

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Residual allocation rule
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 100.01 equal weights =>33.34,33.34,33.33
