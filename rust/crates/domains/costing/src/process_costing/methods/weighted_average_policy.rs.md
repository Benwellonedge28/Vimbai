<!-- Weighted process basis evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for weighted process basis evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain policy-specific valuation basis explicitly; do not merge opening/closing evidence IDs

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Weighted process basis evidence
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

**Proposed; NotRun.** Physical totals still10 and WIP still2 even when averaged valuation chosen
