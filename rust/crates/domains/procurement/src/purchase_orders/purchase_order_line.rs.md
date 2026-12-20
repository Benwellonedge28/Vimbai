<!-- Ordered quantity lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for ordered quantity lineage.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind source line revision, unit and supplier separate from received and accepted amounts

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Ordered quantity lineage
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

**Proposed; NotRun.** 12 ordered,10 received,9 accepted leaves3 unaccepted
