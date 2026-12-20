<!-- Horizon pinned for paged queries; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for horizon pinned for paged queries.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

in-flight periods bound to selected cut. Subsequent horizons create new IDs

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Horizon pinned for paged queries
   ↓
Authorized Budgeting administrative readers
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

**Proposed; NotRun.** 501 matching lines across two pages stable through refresh
