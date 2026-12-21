<!-- Milestone commitment dates; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for milestone commitment dates.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

schedule does not create spent or advance availability; owner confirmed application updates amounts at actual cut

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Milestone commitment dates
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

**Proposed; NotRun.** 30 scheduled leaves hold70 until applied; then hold40,spent30
