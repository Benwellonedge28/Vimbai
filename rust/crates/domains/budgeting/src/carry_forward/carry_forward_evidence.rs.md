<!-- Carry-forward provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for carry-forward provenance.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

prior budget eligibility not automatic current approval; preserve exact source expiry and successor evidence

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Carry-forward provenance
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

**Proposed; NotRun.** R1 record unchanged, edited R2 needs approval
