<!-- Refresh creates new input cut; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for refresh creates new input cut.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

refresh snapshots do not swap active data beneath a cursor; no implicit replacement

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Refresh creates new input cut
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

**Proposed; NotRun.** Existing run still sees its original 501 lines across two pages
