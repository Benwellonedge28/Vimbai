<!-- Actual-to-historical standard mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual-to-historical standard mapping.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

keep qualified actual cohort and edition-specific cost standard fixed for prior period

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Actual-to-historical standard mapping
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

**Proposed; NotRun.** Seven at actual12 vs10 locked standard remains14 adverse
