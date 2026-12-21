<!-- Plan and actual comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for plan and actual comparison.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

show approved plan plus evidence-qualified actual and pending amount, never repurpose as execution

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Plan and actual comparison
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

**Proposed; NotRun.** 100 planned vs70 verified +20 unresolved
