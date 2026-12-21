<!-- Multi-year edition separation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for multi-year edition separation.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

keep each year's approved/released value and exact as-of basis distinct, no forward conflation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Multi-year edition separation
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

**Proposed; NotRun.** Later change20 does not modify prior 100 enacted/60 released evidence
