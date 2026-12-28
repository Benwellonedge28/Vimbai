<!-- Budgeted attribution distinct from actual; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budgeted attribution distinct from actual.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

approved allocation and eligible original capacity binding necessary; assignment doesn't establish actual posting

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Budgeted attribution distinct from actual
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** 120 weighted3/1 gives90/30, second method cannot reuse
