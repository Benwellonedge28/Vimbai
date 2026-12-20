<!-- Planning target versus actual; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for planning target versus actual.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain approved target separately from verified actual and outstanding observations

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Planning target versus actual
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

**Proposed; NotRun.** 100 target,70 actual,20 pending gives70 verified
