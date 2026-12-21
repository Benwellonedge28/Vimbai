<!-- Binding constraint feasibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for binding constraint feasibility.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

preserve requested target and evidence-supported capacity independently with unserved gap

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Binding constraint feasibility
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

**Proposed; NotRun.** 12 planned vs 10 machine-hour capacity outputs gap2
