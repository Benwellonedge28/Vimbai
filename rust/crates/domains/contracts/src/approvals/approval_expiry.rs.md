<!-- Current authority validity interval; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for current authority validity interval.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

future approval application denied on expiry without modifying earlier evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Current authority validity interval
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

**Proposed; NotRun.** Expired policy denies even actor remains valid
