<!-- Reconstruction parity witness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reconstruction parity witness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

proof requires correct Book and original source references at exact cut, no recreate effects

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reconstruction parity witness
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

**Proposed; NotRun.** Equal totals mapped to foreign Book reject candidate while prior reader survives
