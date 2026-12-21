<!-- Order, acceptance and invoice parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order, acceptance and invoice parity.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

require scope and exact accepted units at approved price; lineage verified before tolerance

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Order, acceptance and invoice parity
   ↓
Authorized Purchases administrative readers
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

**Proposed; NotRun.** USD25 bill against9 accepted at2.50 yields2.50 discrepancy
