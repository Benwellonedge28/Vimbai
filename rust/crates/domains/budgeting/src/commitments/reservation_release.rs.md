<!-- Release evidence gate; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for release evidence gate.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

actual release requires separately qualified owner outcome; refunded amount isn't implied

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Release evidence gate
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

**Proposed; NotRun.** 30 spent converts hold70→40 without releasing additional headroom
