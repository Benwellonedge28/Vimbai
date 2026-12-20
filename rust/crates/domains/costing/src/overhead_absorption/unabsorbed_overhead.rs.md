<!-- Unabsorbed cost status; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for unabsorbed cost status.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

distinguish exact zero after fully qualified application from unknown because denominator absent

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Unabsorbed cost status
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

**Proposed; NotRun.** 84000 applied of84000 leaves exact0; zero-hour missing rate stays undefined
