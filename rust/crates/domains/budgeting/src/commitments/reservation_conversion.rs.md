<!-- Reservation conversion idempotency; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reservation conversion idempotency.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

original committed reservation consumed only once by qualifying conversion, timeout is unknown

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reservation conversion idempotency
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

**Proposed; NotRun.** Lost receipt after 60 approval resolves original request
