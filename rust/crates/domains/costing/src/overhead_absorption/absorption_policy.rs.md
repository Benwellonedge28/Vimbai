<!-- Policy-pinned rate selection; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for policy-pinned rate selection.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

pin denominator class, effective period and exact currency before rate calculation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Policy-pinned rate selection
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** Zero observed hours cannot borrow historical rate to present applied cost
