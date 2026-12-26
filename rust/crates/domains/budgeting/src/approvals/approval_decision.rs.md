<!-- Replay-stable approval outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for replay-stable approval outcome.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

resolve lost original acknowledgement by identity, no duplication or second allocation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Replay-stable approval outcome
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

**Proposed; NotRun.** Commit one 60 hold then lost reply; same original receipt, not another hold
