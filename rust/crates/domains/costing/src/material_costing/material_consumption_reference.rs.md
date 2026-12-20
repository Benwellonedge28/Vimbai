<!-- Accepted material evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for accepted material evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

source material costing may use only qualified accepted quantity, not dispatch

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Accepted material evidence
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 10 dispatched,7 accepted at2 eligible14; three unresolved
