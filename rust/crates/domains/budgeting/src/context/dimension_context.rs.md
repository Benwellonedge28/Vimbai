<!-- Dimension-qualified budget context; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for dimension-qualified budget context.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bind each line to authorized Book and independent account/department members; preserve explicit zero

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Dimension-qualified budget context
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

**Proposed; NotRun.** Two department lines share an account and both survive approved revision
