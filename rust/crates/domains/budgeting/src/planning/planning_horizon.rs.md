<!-- Forecast interval versus horizon; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for forecast interval versus horizon.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

distinguish valid model horizon from statistical coverage; missing model support not zero uncertainty

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Forecast interval versus horizon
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

**Proposed; NotRun.** USD100 fixed point within valid horizon has no qualified confidence interval
