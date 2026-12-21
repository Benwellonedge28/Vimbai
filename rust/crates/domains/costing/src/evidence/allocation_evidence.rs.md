<!-- Exact allocation result witness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact allocation result witness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

record cost source, driver set, approved order and residual as independently evidenced items

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Exact allocation result witness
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

**Proposed; NotRun.** 100.01 splits canonical equally; zero driver unassigned
