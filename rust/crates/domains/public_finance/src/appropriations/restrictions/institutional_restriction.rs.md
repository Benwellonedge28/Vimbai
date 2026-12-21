<!-- Institution-restricted authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for institution-restricted authority.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

limit eligible decision to approved institution and year; identical role elsewhere cannot qualify

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Institution-restricted authority
   ↓
Authorized Public_Finance administrative readers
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

**Proposed; NotRun.** A/F1 allows; B/F1 fails
