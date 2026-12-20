<!-- Claim and agreed amount; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for claim and agreed amount.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

preserve original claim, independently agreed amount and disputed residual without netting unrelated cash

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Claim and agreed amount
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

**Proposed; NotRun.** USD100 claim and USD30 agreement leave USD70 unresolved
