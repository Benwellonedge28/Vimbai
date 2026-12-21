<!-- Strategic native-currency basket; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for strategic native-currency basket.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

retain original incompatible currency legs and separately label converted view per approved rate cut

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Strategic native-currency basket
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

**Proposed; NotRun.** USD100 and EUR100 remain basket; 1.20 rate gives USD220 advisory
