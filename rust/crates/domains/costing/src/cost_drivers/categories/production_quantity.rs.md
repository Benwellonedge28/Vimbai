<!-- Production quantities separate from equivalents; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for production quantities separate from equivalents.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

physical input, completed units and WIP stay distinct from percentage-derived equivalents

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Production quantities separate from equivalents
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

**Proposed; NotRun.** 10 reconciles7 complete+2WIP+1 loss and WIP renders1 equivalent
