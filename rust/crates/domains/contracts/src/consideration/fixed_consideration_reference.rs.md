<!-- Fixed obligation amount pin; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for fixed obligation amount pin.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

fixed amount stays part of original operative edition; current quote or cash observation cannot overwrite

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Fixed obligation amount pin
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** Fixed USD100 unchanged when linked observation is another currency
