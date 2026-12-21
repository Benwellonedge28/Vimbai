<!-- Account-versus-department qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for account-versus-department qualification.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

check each dimension's authorized member independently, including lines of zero

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Account-versus-department qualification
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

**Proposed; NotRun.** Two lines share account and differ by dept; same account no uniqueness conflict
