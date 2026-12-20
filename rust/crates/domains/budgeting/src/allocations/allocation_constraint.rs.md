<!-- Allocation no-basis constraint; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation no-basis constraint.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

do not reweight by guess if valid input coverage or total driver absent

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Allocation no-basis constraint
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

**Proposed; NotRun.** Whole pool100.01 stays available for later allocation when zero driver
