<!-- Exact overhead allocation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact overhead allocation reference.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require qualified complete drivers, stable IDs and explicit unallocated residual

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact overhead allocation reference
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

**Proposed; NotRun.** 100.01 split33.34/33.34/33.33, zero basis unassigned
