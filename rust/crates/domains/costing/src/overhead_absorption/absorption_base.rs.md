<!-- Denominator unit provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for denominator unit provenance.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

verify measured machine hours, source and cut separately from estimated basis

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Denominator unit provenance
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

**Proposed; NotRun.** Expected capacity cannot substitute for observed hours
