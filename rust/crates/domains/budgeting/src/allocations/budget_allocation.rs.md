<!-- Allocation operation provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation operation provenance.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind allocation outcome to exact scoped source and ordered recipient IDs, never execute funds

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Allocation operation provenance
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

**Proposed; NotRun.** USD100.01 allocation yields three correct recipients and conserved total
