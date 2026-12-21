<!-- Physical loss proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical loss proof.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

reconcile physical counts and refuse using equivalent units as actual stock

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Physical loss proof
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

**Proposed; NotRun.** 7+2+1=10 physical and WIP value basis=1 equivalent
