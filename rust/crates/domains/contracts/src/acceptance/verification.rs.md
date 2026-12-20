<!-- Verification before billing cap; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for verification before billing cap.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bound downstream candidate by same-scope accepted proof, never observed delivered or paid label

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Verification before billing cap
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

**Proposed; NotRun.** Billing eligibility only up to7 received and accepted units, not9
