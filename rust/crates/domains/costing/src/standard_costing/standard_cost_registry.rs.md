<!-- As-of standard lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for as-of standard lookup.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

select approved effective version by Book, item and cut, never latest as default

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
As-of standard lookup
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

**Proposed; NotRun.** Next standard does not replace prior10 basis
