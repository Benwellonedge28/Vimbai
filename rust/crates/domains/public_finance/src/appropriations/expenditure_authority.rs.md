<!-- Legal evidence versus bookkeeping execution; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for legal evidence versus bookkeeping execution.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record authority scope independently of durable posting and do not infer complete trail

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Legal evidence versus bookkeeping execution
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

**Proposed; NotRun.** Appropriation approved but missing posting receipt => unverified effect
