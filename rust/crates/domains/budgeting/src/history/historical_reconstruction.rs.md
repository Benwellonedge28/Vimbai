<!-- Recovery scope and lineage parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for recovery scope and lineage parity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

check each mapped record's authority and Book before adopting a reconstructed snapshot

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Recovery scope and lineage parity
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

**Proposed; NotRun.** Equal totals on wrong Book leave old reader safe, restored target blocked
