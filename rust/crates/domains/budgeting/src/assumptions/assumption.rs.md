<!-- Assumption proof class; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assumption proof class.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

tag observed, approved projection or unverified value independently; no invented confidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assumption proof class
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

**Proposed; NotRun.** USD100 fixed point shows interval unavailable without evidence
