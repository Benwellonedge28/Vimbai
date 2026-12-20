<!-- Event identity before materialization; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for event identity before materialization.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

consumer effect bound to authoritative occurrence plus qualified scope; transport duplicate is not a new event

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Event identity before materialization
   ↓
Authorized Contracts administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Publish then checkpoint interruption replays same occurrence
