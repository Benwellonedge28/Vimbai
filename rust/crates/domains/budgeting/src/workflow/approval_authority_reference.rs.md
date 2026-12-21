<!-- Authority evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for authority evidence reference.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

carry approval issuer, exact edition, action and scope independently from result

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Authority evidence reference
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

**Proposed; NotRun.** Valid R1 authority evidence not authority for R2
