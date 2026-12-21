<!-- Ledger-independent capacity comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for ledger-independent capacity comparison.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

compare enacted and actual released proof scopes; differences explicit without recreating owner postings

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Ledger-independent capacity comparison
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

**Proposed; NotRun.** 100 enacted/60 released remains distinct in reconciliation
