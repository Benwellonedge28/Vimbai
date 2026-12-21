<!-- Exact error and unavailable status; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact error and unavailable status.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

separate exact signed and absolute amounts from optional normalized percentages

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact error and unavailable status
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

**Proposed; NotRun.** Explicit zero denominator leaves percentage undefined, value15 preserved
