<!-- Debt linkage integrity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for debt linkage integrity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

bind scoped debt fund and actual original borrower references before reconciliation

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Debt linkage integrity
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

**Proposed; NotRun.** Wrong counterparty gives mismatch despite equal totals
