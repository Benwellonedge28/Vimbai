<!-- Evidence revision lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for evidence revision lineage.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

keep both allegation and remediation evidence immutable; no promotion without cure verification

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Evidence revision lineage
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

**Proposed; NotRun.** Mitigation evidence retained alongside disputed allegation
