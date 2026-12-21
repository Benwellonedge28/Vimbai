<!-- Qualified loss quantity and cost proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified loss quantity and cost proof.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

physical loss separate from valuation and any recovered scrap, no inventory mutation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified loss quantity and cost proof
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

**Proposed; NotRun.** One independent loss among total10 not equivalent WIP or automatic stock write
