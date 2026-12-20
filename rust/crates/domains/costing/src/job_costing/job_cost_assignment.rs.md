<!-- Assignment capacity uniqueness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for assignment capacity uniqueness.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

match exact source scope and portion hold; don't reuse across competing methods

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Assignment capacity uniqueness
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

**Proposed; NotRun.** 120 weighted3/1=>90/30, competing method refuses
