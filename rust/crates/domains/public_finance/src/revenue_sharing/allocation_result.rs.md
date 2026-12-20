<!-- Advisory allocation and receipt status; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for advisory allocation and receipt status.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

output assigned/unassigned exact money and independent receipt classification without dispatch

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Advisory allocation and receipt status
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

**Proposed; NotRun.** Allocated60 and30 out of100; 60 not received without independent proof
