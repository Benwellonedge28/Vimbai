<!-- Machine-hour typed rate; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for machine-hour typed rate.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

canonical unit machine-hour required; cross-unit magnitude does not qualify

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Machine-hour typed rate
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

**Proposed; NotRun.** 28000h produces3/hour, no fallback to labor hours
