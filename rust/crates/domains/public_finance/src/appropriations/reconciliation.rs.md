<!-- Appropriation control parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for appropriation control parity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

show approved, committed, spent and available at one original owner cut; retry not additive

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Appropriation control parity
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

**Proposed; NotRun.** After applying30 to hold70, committed40 spent30 available30
