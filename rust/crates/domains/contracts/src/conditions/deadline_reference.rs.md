<!-- Calendar exception evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for calendar exception evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind approved calendar revision and deadline while keeping send/receipt proof distinct

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Calendar exception evidence
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Notice sent with no receipt remains delivery unknown despite allowed exception
