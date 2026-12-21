<!-- Separated unit output; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for separated unit output.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

return physical and equivalent quantities with separately typed scales and owner evidence classes

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Separated unit output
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

**Proposed; NotRun.** 10 input conserved separately from 1 WIP equivalent
