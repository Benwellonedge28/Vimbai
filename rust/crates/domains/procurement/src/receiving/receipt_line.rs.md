<!-- Receipt line units and split; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt line units and split.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

positive exact count with separately stated accepted/held subset and original supplier line ID

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Receipt line units and split
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** Ten received split nine accepted one held; no duplicate count
