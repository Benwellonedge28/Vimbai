<!-- Reduction scope and outstanding holds; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reduction scope and outstanding holds.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

don't reduce approved amount relative to active debts silently; changed capacity requires independent approval and full held/spent evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reduction scope and outstanding holds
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

**Proposed; NotRun.** Qualified 70 approved usage remains40 committed plus30 spent after independent application
