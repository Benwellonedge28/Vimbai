<!-- Party-level signing state; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for party-level signing state.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

each required signer has separate exact edition evidence; wrong signer cannot complete package

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Party-level signing state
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

**Proposed; NotRun.** Signature for B doesn't satisfy approval A or missing party signature
