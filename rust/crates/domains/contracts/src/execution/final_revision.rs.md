<!-- Operative pointer fence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for operative pointer fence.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

verify expected current event then update effect pointer atomically with receipt and logical occurrence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Operative pointer fence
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

**Proposed; NotRun.** Competing switch to same revision cannot emit twice
