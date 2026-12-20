<!-- Supplier terms history; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for supplier terms history.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record immutable edition and applicable approval independently from human label

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Supplier terms history
   ↓
Authorized Procurement readers and qualification gate
~~~

# Scalability

Page matching scoped evidence against fixed authorized cut; report incomplete reads.

# Determinism

Pin exact source identity, scope, effective cut and policy revision.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or ReplayConflict as applicable.

# Serialization

Versioned scoped references, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** R2 changes ledger-free administrative terms; approval R1 stale
