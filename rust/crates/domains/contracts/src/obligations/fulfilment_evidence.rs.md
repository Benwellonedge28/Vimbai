<!-- Acceptance evidence cap; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for acceptance evidence cap.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

deduplicate owner receipt IDs and quantity while preserving quarantined lines

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Acceptance evidence cap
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

**Proposed; NotRun.** 10 committed/9 delivered/7 accepted leaves3
