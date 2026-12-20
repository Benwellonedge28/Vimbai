<!-- Institutional mandate definition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for institutional mandate definition.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

bind applicable action interval and fiscal year to approved institutional scope, not display role

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Institutional mandate definition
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

**Proposed; NotRun.** Officer in A/F1 cannot act for B
