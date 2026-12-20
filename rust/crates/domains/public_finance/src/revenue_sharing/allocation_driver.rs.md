<!-- Qualified restricted programme basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified restricted programme basis.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

eligible programme IDs and restricted grant terms required before attributing amounts; residual remains unassigned

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified restricted programme basis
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

**Proposed; NotRun.** 100 restricted60+30 defined, leftover10 persists
