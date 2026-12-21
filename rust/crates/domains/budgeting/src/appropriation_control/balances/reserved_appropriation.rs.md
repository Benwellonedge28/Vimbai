<!-- Reservation uniqueness view; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reservation uniqueness view.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

only original committed reservation receipt establishes held amount; don't count provisional requests or lost acknowledgements again

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Reservation uniqueness view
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

**Proposed; NotRun.** Two simultaneous60 requests against100: at most one hold; retry returns original
