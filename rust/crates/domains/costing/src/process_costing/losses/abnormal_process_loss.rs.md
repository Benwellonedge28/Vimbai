<!-- Abnormal loss classification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for abnormal loss classification.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

separate observed loss from classification baseline; mismatch remains unresolved not injected to balance

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Abnormal loss classification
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

**Proposed; NotRun.** One observed loss remains one even when classification unproven
