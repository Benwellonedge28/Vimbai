<!-- Revision difference evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for revision difference evidence.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

semantic/source revision comparison reports evidence shift without applying old approval to new bytes

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Revision difference evidence
   ↓
Authorized Contracts administrative readers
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

**Proposed; NotRun.** A approval doesn't carry after B update
