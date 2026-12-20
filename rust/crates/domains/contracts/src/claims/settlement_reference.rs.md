<!-- Settlement source match; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement source match.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

original claim and scoped receipt (not amount) establish qualified settlement

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Settlement source match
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

**Proposed; NotRun.** Other Book USD30 fails; authorized settlement remains separate from posting
