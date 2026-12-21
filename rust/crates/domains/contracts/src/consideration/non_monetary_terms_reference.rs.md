<!-- Non-monetary fulfillment basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for non-monetary fulfillment basis.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

capture exact agreed units and evidence-qualified acceptance separately from any monetary equivalence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Non-monetary fulfillment basis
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

**Proposed; NotRun.** 10 committed, 9 delivered, 7 accepted =>3 units outstanding
