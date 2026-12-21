<!-- Draft line basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for draft line basis.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

keep separately keyed lines and preserve deliberate zero through approved successor

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Draft line basis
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

**Proposed; NotRun.** Two equal account IDs have distinct department lines, one zero
