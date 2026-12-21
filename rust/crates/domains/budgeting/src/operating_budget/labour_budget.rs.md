<!-- Labour edition pin; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for labour edition pin.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approval applies to exact labor budget edition and does not authorize payroll or amended R2

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Labour edition pin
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

**Proposed; NotRun.** R1 approval versus new R2 leaves original statement unchanged
