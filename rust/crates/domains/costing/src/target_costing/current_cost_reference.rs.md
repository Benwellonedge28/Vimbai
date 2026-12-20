<!-- Exact current cost reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact current cost reference.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

tag calculation owner and exact precision; don't use float-only legacy values as certified basis

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact current cost reference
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

**Proposed; NotRun.** Owner/adapter equal exact values supported; float-only display unqualified
