<!-- Partial fulfillment uniqueness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for partial fulfillment uniqueness.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

same qualified event replay returns original partial quantity and receipt

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Partial fulfillment uniqueness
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

**Proposed; NotRun.** Replay 7-of-10 doesn't create another7
