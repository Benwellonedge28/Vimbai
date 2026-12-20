<!-- Forecast basis owner proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for forecast basis owner proof.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

advisory revenue estimates don't count as collections or receivable reductions, exact scope and class pinned

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Forecast basis owner proof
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

**Proposed; NotRun.** Assessment100, verified30 collection cannot create automatic application
