<!-- Direct sourcing authority boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for direct sourcing authority boundary.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

method eligibility is not order authority; no creation without independent approved purchase revision

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Direct sourcing authority boundary
   ↓
Authorized Procurement administrative readers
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

**Proposed; NotRun.** Approved demand12 and compatible method still no order
