<!-- Conservation limit check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for conservation limit check.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

sum exact candidate line amounts and tracked residual without exceeding original scoped approval

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Conservation limit check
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

**Proposed; NotRun.** 33.34+33.34+33.33 exactly100.01; adding cent refuses
