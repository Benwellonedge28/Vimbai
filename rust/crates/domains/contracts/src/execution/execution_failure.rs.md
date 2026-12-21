<!-- One winner and typed conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for one winner and typed conflict.

# Does not own

This file does not own payment execution, accounting recognition, ledger posting or owner authority.

# Invariants

record failed competing decision distinct from durable winning effect; retry by original ID

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
One winner and typed conflict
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

**Proposed; NotRun.** Two concurrent commands result in one effective edition
