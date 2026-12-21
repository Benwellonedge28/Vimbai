<!-- Verified evidence under new edition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for verified evidence under new edition.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

check live scope and version at protection decision, not only durable signature readability

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Verified evidence under new edition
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

**Proposed; NotRun.** Unresolved Security decision keeps changed B blocked
