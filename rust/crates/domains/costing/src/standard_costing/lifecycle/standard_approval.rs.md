<!-- Approval version fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for approval version fence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

approval must bind exact submitted material basis and scope; version change requires new authority

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Approval version fence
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

**Proposed; NotRun.** Future approved standard still cannot restate prior-period14
