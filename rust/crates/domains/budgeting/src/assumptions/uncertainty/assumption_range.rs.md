<!-- Qualified range state; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified range state.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

range is optional independently evidenced result, not derived from display rounding

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified range state
   ↓
Authorized Budgeting administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective time and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation, with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Known USD100 and no approved range returns IntervalUnavailable
