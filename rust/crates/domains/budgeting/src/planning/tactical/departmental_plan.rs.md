<!-- Department dimension identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for department dimension identity.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

scope plan lines to same account plus independently identified department, retaining explicit zeros

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Department dimension identity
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

**Proposed; NotRun.** Two departments sharing account retrieve both; zero remains after revision
