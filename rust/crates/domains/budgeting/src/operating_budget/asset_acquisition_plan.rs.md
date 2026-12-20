<!-- Acquisition plan evidence class; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for acquisition plan evidence class.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

asset plan and observed invoice events don't certify qualified Accounting spend

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Acquisition plan evidence class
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

**Proposed; NotRun.** Plan100/actual70/unverified20 does not imply90 actual
