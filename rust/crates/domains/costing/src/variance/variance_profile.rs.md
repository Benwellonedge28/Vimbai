<!-- Presentation not cost authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for presentation not cost authority.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

permit view configuration without changing original cost lineage or exactness

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Presentation not cost authority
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

**Proposed; NotRun.** Two profiles render USD20 differently but source and amount unchanged
