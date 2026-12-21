<!-- Carry-forward mandate check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for carry-forward mandate check.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

require new-year scope and independently approved carry authority; prior mandate remains historical

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Carry-forward mandate check
   ↓
Authorized Public_Finance administrative readers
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

**Proposed; NotRun.** A/F1 mandate not automatically accepted after expiry
