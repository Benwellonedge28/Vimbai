<!-- Planning rate orientation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for planning rate orientation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

require correct approved rate pair and exact direction; leave originals and projection separate

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Planning rate orientation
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

**Proposed; NotRun.** USD100+EUR100 remains basket; USD1.20/EUR gives projected USD220
