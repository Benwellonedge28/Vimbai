<!-- Capital plan vs durable actual; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capital plan vs durable actual.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

display planned and evidenced actual capital uses with pending observations distinct, no postings

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Capital plan vs durable actual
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

**Proposed; NotRun.** 100 plan actual70 pending20 yields actual70
