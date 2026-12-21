<!-- Expenditure authority distinct from actual; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for expenditure authority distinct from actual.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require independently qualified actual owner outcome before verified outturn; authorization itself record-only

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Expenditure authority distinct from actual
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

**Proposed; NotRun.** 70 qualified actual and20 pending remain separate
