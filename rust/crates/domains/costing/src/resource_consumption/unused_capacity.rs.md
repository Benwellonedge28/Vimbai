<!-- Demand gap versus unused capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for demand gap versus unused capacity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

when demand exceeds qualified capacity, report unmet gap, not inferred unused hours

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Demand gap versus unused capacity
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

**Proposed; NotRun.** 12 requested/10 available means demand gap2 rather than unused2
