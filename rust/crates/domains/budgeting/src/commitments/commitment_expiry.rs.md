<!-- Historical commitment expiry status; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for historical commitment expiry status.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

expire current eligibility at approved boundary but retain earlier commitments and reports

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Historical commitment expiry status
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

**Proposed; NotRun.** Changing R2 terms cannot amend R1 commitments or statement
