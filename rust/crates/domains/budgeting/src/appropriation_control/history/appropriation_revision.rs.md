<!-- Linked historical authority revision; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for linked historical authority revision.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

preserve parent and edition-specific approvals with exact version lineage

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Linked historical authority revision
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

**Proposed; NotRun.** Changed R2 doesn't inherit R1 approval; prior Accounting statement untouched
