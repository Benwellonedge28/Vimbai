<!-- Account identity without exclusivity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for account identity without exclusivity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

account dimension never implies budget line identity on its own

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Account identity without exclusivity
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

**Proposed; NotRun.** Both same-account department rows remain retrievable
