<!-- Instrument-purpose match; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for instrument-purpose match.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

software checks recorded competent evidence, purpose and date without legal inference

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Instrument-purpose match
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

**Proposed; NotRun.** Same amount wrong purpose or after deadline refuses
