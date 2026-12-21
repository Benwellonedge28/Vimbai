<!-- Nested allocation conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for nested allocation conservation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

distribute only within opted-in parent pool; hold residual when no qualified subordinate driver

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Nested allocation conservation
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** Zero driver leaves USD100.01 at authorized parent unassigned
