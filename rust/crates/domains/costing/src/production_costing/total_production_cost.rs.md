<!-- Exact component aggregation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact component aggregation.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

one original component cannot increase twice; correction uses successor under original lineage

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact component aggregation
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

**Proposed; NotRun.** 20 replay followed by22 correction produces22, not42
