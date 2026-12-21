<!-- Decision versus dissent; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for decision versus dissent.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

store the accepted term's resolved version and preserve unrelated disagreements

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Decision versus dissent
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

**Proposed; NotRun.** Stale earlier review cannot qualify new resolved version
