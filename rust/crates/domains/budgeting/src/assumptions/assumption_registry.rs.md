<!-- Known assumption admission; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for known assumption admission.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

validate approved revisions and stable IDs before allowing graph evaluation; unknown evidence remains unknown

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Known assumption admission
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

**Proposed; NotRun.** Cycle blocked before node evaluation; USD100 point remains traceable
