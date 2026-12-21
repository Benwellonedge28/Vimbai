<!-- Reciprocal party identity check; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reciprocal party identity check.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

both owner-scoped relationship references must match original stable parties, not magnitude

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reciprocal party identity check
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

**Proposed; NotRun.** Equal loan amounts with one wrong party remain unmatched
