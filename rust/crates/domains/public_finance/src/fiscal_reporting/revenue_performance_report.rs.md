<!-- Collected versus applied report; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for collected versus applied report.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

report assessment, independently observed collections and owner-confirmed applies separately

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Collected versus applied report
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

**Proposed; NotRun.** 100 assessed and30 collected unapplied; no receivable reduction
