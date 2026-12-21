<!-- Actual capacity measurement; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual capacity measurement.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

distinguish observed machine-hours from scheduled usage before applying rate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Actual capacity measurement
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** Qualified observed28000h at3/hour supports84000
