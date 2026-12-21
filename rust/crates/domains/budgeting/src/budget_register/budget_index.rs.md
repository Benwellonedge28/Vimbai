<!-- Composite line indexing; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for composite line indexing.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

index within Book and edition with separate department and account IDs so zero lines survive

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Composite line indexing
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

**Proposed; NotRun.** Two same-account department lines are both retrieved after revision
