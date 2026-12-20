<!-- Recovered operative evidence verification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for recovered operative evidence verification.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

rebuild projection read-only; missing independent authority blocks reopening writes

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Recovered operative evidence verification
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

**Proposed; NotRun.** Unverified rebuilt operative pointer fails release gate
