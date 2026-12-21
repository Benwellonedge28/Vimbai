<!-- Monetary term amount; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for monetary term amount.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain exact native currency and denomination with governing edition; an observation has separate status

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Monetary term amount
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

**Proposed; NotRun.** USD100 term neither converted from nor offset by unqualified EUR100
