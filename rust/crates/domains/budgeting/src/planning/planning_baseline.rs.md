<!-- Immutable baseline reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for immutable baseline reference.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

approved baseline is frozen; scenario edit creates independent candidate and cannot reuse baseline approval

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Immutable baseline reference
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

**Proposed; NotRun.** Change R2 amount and retain R1 comparison unchanged
