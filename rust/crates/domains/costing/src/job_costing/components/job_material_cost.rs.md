<!-- Accepted material job cost; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for accepted material job cost.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

only independently accepted quantities under job and lot match drive eligible cost

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Accepted material job cost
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

**Proposed; NotRun.** 10 dispatched,7 accepted at2 =>14 eligible,3 unresolved
