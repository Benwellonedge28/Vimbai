<!-- Publication scope gate; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for publication scope gate.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

pin Book lineage and original model evidence before certifying read publication; equality insufficient

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Publication scope gate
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

**Proposed; NotRun.** Two equal projections and one wrong Book => no qualified cutover
