<!-- Payroll provenance not inferred; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for payroll provenance not inferred.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

same amounts do not establish employer/job or owner receipt proof; Costing read only

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Payroll provenance not inferred
   ↓
Authorized Costing administrative readers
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

**Proposed; NotRun.** Wrong-job equal value and missing posting receipt fail
