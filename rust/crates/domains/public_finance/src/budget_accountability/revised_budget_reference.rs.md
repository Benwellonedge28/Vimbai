<!-- Comparative budget editions; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for comparative budget editions.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

later enacted approval bound to independently qualified revision; original enacted/released values preserved

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Comparative budget editions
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

**Proposed; NotRun.** USD20 successor not credited to old edition
