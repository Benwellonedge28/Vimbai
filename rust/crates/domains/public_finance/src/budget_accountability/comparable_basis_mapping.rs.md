<!-- Scope and loan-party comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scope and loan-party comparison.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

reconcile exact original loan counterparty and enterprise scope regardless of equal totals

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scope and loan-party comparison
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

**Proposed; NotRun.** Wrong loan counterparty blocks consolidation item
