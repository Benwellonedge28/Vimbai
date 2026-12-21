<!-- Original authorized amount preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original authorized amount preservation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

stored original approval immutable after revised plan, evidence reference independently addressable

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Original authorized amount preservation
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

**Proposed; NotRun.** R1 remains exact when R2 amount changes
