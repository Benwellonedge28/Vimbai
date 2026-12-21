<!-- Search coverage evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for search coverage evidence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

report visible search coverage separate from size of current page; results pinned to authorized cut

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Search coverage evidence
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

**Proposed; NotRun.** Two-page 501-line search canceled after 500 has incomplete coverage
