<!-- Presentation profile versus owned evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for presentation profile versus owned evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

format profile changes not underlying centre identity, approved input or amounts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Presentation profile versus owned evidence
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

**Proposed; NotRun.** Two profiles retain original USD20 even if presentation differs
