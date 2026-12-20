<!-- Sales budget comparison classes; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for sales budget comparison classes.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

target, qualified actual and pending observation separately typed; no revenue recognition

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Sales budget comparison classes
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

**Proposed; NotRun.** USD100 plan,70 actual,20 pending does not establish90 sales
