<!-- Execution receipt recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for execution receipt recovery.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

lookup durable effect and owner journal through original operation only

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Execution receipt recovery
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Worker terminated after commit returns prior result with no second execution
