<!-- Exact allocated authority view; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact allocated authority view.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

scope eligible drivers and exact residual, assigned capacity distinct from actual expense

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact allocated authority view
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

**Proposed; NotRun.** 100.01 apportions33.34/33.34/33.33 or wholly unassigned on zero driver
