<!-- Deduplicated source prime cost; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for deduplicated source prime cost.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

original component and qualified correcting revision keyed uniquely across retries

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Deduplicated source prime cost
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

**Proposed; NotRun.** USD20 capture replay then approved22 results22
