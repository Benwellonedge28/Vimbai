<!-- Backtest point comparison limits; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for backtest point comparison limits.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require relevant historical outcomes for evaluation and preserve unsupported interval as unavailable

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Backtest point comparison limits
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

**Proposed; NotRun.** Point100 with no coverage evidence cannot certify confidence
