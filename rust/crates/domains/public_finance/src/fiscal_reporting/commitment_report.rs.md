<!-- Committed versus spent reporting; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for committed versus spent reporting.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

held and applied amounts separated, no second count following original receipt replay

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Committed versus spent reporting
   ↓
Authorized Public Finance administrative readers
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

**Proposed; NotRun.** 70 held with apply30 =>40 open,30 spent; available30 remains
