<!-- Qualified capacity status; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified capacity status.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

distinguish approved, reserved, liquidated and unresolved effects; never infer full spend from hold

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified capacity status
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 100/70 hold and30 applied produce remaining40,spent30,available30
