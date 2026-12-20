<!-- Reconciliation of termination effects; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reconciliation of termination effects.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

check affected segment and effective time against prior operative history, survivors separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reconciliation of termination effects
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

**Proposed; NotRun.** Tomorrow termination keeps surviving warranty and dispute
