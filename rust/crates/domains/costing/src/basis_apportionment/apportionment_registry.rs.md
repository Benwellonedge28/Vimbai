<!-- Method scope and portion provenance index; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for method scope and portion provenance index.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

track eligible portion and compatible prior attribution per original source, no repeated use across methods

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Method scope and portion provenance index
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

**Proposed; NotRun.** 120 apportioned90/30; second method cannot reuse
