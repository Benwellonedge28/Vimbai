<!-- Proposed expenditure intake; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for proposed expenditure intake.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

admin request retains exact source, requested amount and no effect before authority decision

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Proposed expenditure intake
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

**Proposed; NotRun.** Proposed40 against available30 refused, no trimming or effect
