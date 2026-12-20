<!-- Qualified job-to-source join; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for qualified job-to-source join.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

original job and source owner receipt required before recognizing cost history as posted

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Qualified job-to-source join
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

**Proposed; NotRun.** Equal money for two distinct jobs cannot reconcile
