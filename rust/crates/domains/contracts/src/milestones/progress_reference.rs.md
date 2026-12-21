<!-- Progress versus billing eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for progress versus billing eligibility.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

progress does not admit billing above separately accepted quantity

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Progress versus billing eligibility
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

**Proposed; NotRun.** 9 arrivals cap nothing until seven accepted
