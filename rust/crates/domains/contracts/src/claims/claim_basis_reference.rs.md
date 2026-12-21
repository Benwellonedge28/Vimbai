<!-- Claim scope and parties; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for claim scope and parties.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind agreement to named claim, party and source edition before interpreting amounts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Claim scope and parties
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

**Proposed; NotRun.** Unrelated USD30 receipt cannot establish payment of agreed USD30
