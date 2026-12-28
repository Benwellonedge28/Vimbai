<!-- Actual versus cash projection evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual versus cash projection evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

qualify independent posted actuals separately from advisory plan and unverified receipt

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Actual versus cash projection evidence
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

**Proposed; NotRun.** 100 planned,70 actual,20 observed stays70 verified
