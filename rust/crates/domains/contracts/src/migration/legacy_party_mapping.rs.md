<!-- Historical party crosswalk qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for historical party crosswalk qualification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

map by verified legacy identity and source role rather than name or amount; mismatch blocks cutover

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Historical party crosswalk qualification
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

**Proposed; NotRun.** One wrong party role fails despite equal amounts and counts
